# Regex

This chapter specifies `hirsel.ai/regex`: regular expressions over `String` and `Bytes`. The API uses a lazy DFA with literal prefilters and falls back to the PikeVM.

**Reference.** The pattern language and its meaning are those of the Rust `regex` crate at commit `fde4946`, built with default features off and the features `std`, `perf`, `unicode-case`, `unicode-perl`, `unicode-gencat`, `unicode-script` and `unicode-bool`: its `regex::Regex` type, with the `*_at` semantics of `find_at`, `is_match_at` and `captures_at`. Where this chapter says "the crate", it means that build. A conformance corpus generated from it (`tools/regex_oracle.rs`) is the oracle for every answer below, and `tools/diff_fuzz.rs` compares the two on random patterns and haystacks. For POSIX syntax (RE-2) the reference is `regcomp` and `regexec` of the GNU C library 2.39 in the `C.UTF-8` locale, observed as programs; `tools/posix` compares the two on random patterns and texts. [UNI-1](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/unicode.md#uni-1-one-pinned-unicode-version) owns the Unicode data version. [RE-3](#re-3-matching) defines the start-offset condition. [RE-8](#re-8-size-limits) defines the compiled size refusal.

**Naming.** A dependent that does not alias the package writes `regex.new`, `regex.Regex` and so on. Variants are written bare (`Syntax(e)`, `TooBig(n)`).

**Rule numbers.** RE-n are the package's rules.

### RE-1: Values

Regular expression searches take a regex, a cache and a haystack. A folded literal can search a haystack without a cache.

```hirsel
pub opaque type Regex: shareable + cross
pub opaque type Cache: send
pub opaque type Groups: send
pub opaque type Cursor: key
pub type Match: key { start: u64, end: u64 }
pub type SyntaxError: key { at: u64, kind: SyntaxKind }
pub type Error = Syntax(SyntaxError) | TooBig(u64)
pub type Syntax: key = Perl | Basic | Extended
pub type Options: key { syntax: Syntax, longest: bool, ignore_case: bool, newline: bool }
```

- A **`Regex`** is a compiled pattern. Nothing changes it after `new` or `new_with`. Both `Regex` and `ByteRegex` are `shareable + cross`. Tasks in different units can read the same compiled pattern through `Shared`, each with its own `Cache`.
- A **`Cache`** holds the mutable search state of one regex: the lazily built automaton states and the scratch of the fallback engine. It is one block, admitted whole when it is made (RE-6). Searching writes into it and never grows it.
- A **`Dense`** holds every state of one regex's forward automaton. Nothing changes it after `dense`, and it is `shareable + cross`, so any number of searches can read it at once with no `Cache`.
- A **`Groups`** holds one span or none for each group of one regex.
- A **`Cursor`** holds the state of an iteration: where the next search starts, whether a match ended there, and whether the iteration is finished (RE-4).
- A **`CaptureSearch`** holds the state of one search that runs in pieces (RE-5).
- A **`Match`** is a byte range `[start, end)` of the haystack. In a `String`, `start` and `end` are always scalar boundaries.

Each `Regex` holds an identity from `unique.new()` ([MEM-18](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/memory.md#mem-18-pools-are-library-code)), made by `new`. `cache(re)`, `cache_with_budget(re, ..)` and `groups(re)` record it, and `clone` of a regex, cache or groups keeps it. Two regexes compiled separately from equal patterns have different identities. **Passing a `Cache` or `Groups` made for another regex is a failure** with primary cause `Fail` (RE-7).

```hirsel
pub fn new(pattern: String) -> Result[Regex, Error]
pub fn new_with(pattern: String, options: Options) -> Result[Regex, Error]
pub fn size(re: Regex) -> u64
pub fn cache(re: Regex) -> Cache
pub fn cache_with_budget(re: Regex, budget: u64) -> Cache
pub fn cache_bytes(re: Regex) -> u64
pub fn cache_bytes_with_budget(re: Regex, budget: u64) -> u64
pub const DEFAULT_CACHE_BUDGET: u64 = 262144
pub const MIN_DFA_STATES: u64 = 16
pub const SIZE_LIMIT: u64 = 10485760
pub fn groups(re: Regex) -> Groups
pub fn group_len(re: Regex) -> u64
pub fn group_index(re: Regex, name: String) -> Option[u64]
pub fn is_match(re: Regex, mut c: Cache, s: String, at: u64) -> bool
pub fn dense(re: Regex, limit: u64) -> Option[Dense]
pub fn dense_is_match(d: Dense, s: String) -> bool
pub fn find(re: Regex, mut c: Cache, s: String, at: u64) -> Option[Match]
pub fn find_bytes(re: Regex, mut c: Cache, data: Bytes, at: u64) -> Option[Match]
pub fn find_end_bytes(re: Regex, mut c: Cache, data: Bytes, at: u64) -> Option[u64]
pub fn captures(re: Regex, mut c: Cache, s: String, at: u64, mut g: Groups) -> bool
pub fn captures_bytes(re: Regex, mut c: Cache, data: Bytes, at: u64, mut g: Groups) -> bool
pub type Progress: key = Found | NotFound | Paused
pub fn capture_search(at: u64) -> CaptureSearch
pub fn resume_captures(re: Regex, mut c: Cache, data: Bytes, mut s: CaptureSearch,
    mut g: Groups, budget: u64, mut spent: u64) -> Progress
pub fn group(g: Groups, i: u64) -> Option[Match]
pub fn cursor(at: u64) -> Cursor
pub fn next(re: Regex, mut c: Cache, s: String, mut k: Cursor) -> Option[Match]
pub fn next_captures(re: Regex, mut c: Cache, s: String, mut k: Cursor, mut g: Groups) -> bool
pub fn count(re: Regex, mut c: Cache, s: String) -> u64
pub fn replace(re: Regex, mut c: Cache, s: String, replacement: String) -> String
pub fn replace_into(re: Regex, mut c: Cache, s: String, replacement: String, mut out: String)
pub fn split(re: Regex, mut c: Cache, s: String) -> List[String]
pub fn unicode_property_message(pattern: String, error: SyntaxError) -> Option[String]
```

A pattern of bytes has a type of its own:

```hirsel
pub opaque type ByteRegex: shareable + cross
pub type Charset: key = Utf8 | Ascii | Latin1
pub fn new_bytes(pattern: Bytes, options: Options, charset: Charset) -> Result[ByteRegex, Error]
pub fn byte_cache(re: ByteRegex) -> Cache
pub fn byte_cache_size(re: ByteRegex) -> u64
pub fn byte_find(re: ByteRegex, mut c: Cache, data: Bytes, at: u64) -> Option[Match]
```

It has the size limits, bounds and charges of a `Regex`, and `byte_cache` and `byte_cache_size` are `cache` and `cache_bytes` for it. RE-2 says what it matches.

A literal can be searched without parsing a pattern or allocating a cache.

```hirsel
pub opaque type FoldedLiteral: shareable + cross
pub fn folded_literal(text: Bytes, charset: Charset) -> Option[FoldedLiteral]
pub fn find_folded(literal: FoldedLiteral, data: Bytes, at: u64) -> Option[Match] noalloc
```

`folded_literal` takes every byte literally and ignores case as in RE-2. With `Ascii` or `Latin1` it accepts any bytes. With `Utf8` it returns `None` if the literal contains a byte above 127. The haystack may still contain any bytes, and long s and the Kelvin sign match `s` and `k` in that mode. `find_folded` gives the first span at or after `at` or `None` if there is none. An empty literal matches at every byte offset through the end. An offset past the end returns `None`.

`new(p)` is `new_with(p, Options(syntax: Perl, longest: false, ignore_case: false, newline: false))`. The options:

- `syntax` is the pattern language (RE-2): `Perl` is the crate's, `Basic` and `Extended` are the two of POSIX.
- `longest` asks for the leftmost-longest match, the POSIX rule, in place of the leftmost-first one (RE-3). It is separate from `syntax`, so any pair of the two is allowed.
- `ignore_case` is the crate's `i` flag, on for the whole pattern.
- `newline` lets `^` and `$` hold at every line, as the crate's `m` flag does. In POSIX syntax, `.` and a negated bracket then never match a newline, as under `REG_NEWLINE`.

`replace_into` checks the cache, clears the destination and retains its capacity for the result. It writes the same text that `replace` returns. A failed operation can leave partial output.

`replace(re, mut c, s, replacement)` replaces every match in cursor order (RE-4). In the replacement, `$0` is the entire match, `$1` a numbered capture, `$name` a named capture and `$$` a literal dollar sign. An unbraced reference takes the longest run of ASCII letters, digits and underscores; braces end a reference explicitly or name a Unicode group. An unknown or unmatched capture contributes an empty string. `split(re, mut c, s)` returns the owned pieces between matches, including empty pieces at the ends and between adjacent matches. Both allocate their output under the current limit, and a refused push raises `Capacity` ([MEM-21](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/budgets.md#mem-21-admission)). `unicode_property_message(pattern, error)` names the unsupported Unicode property behind a `Syntax` error of `pattern`, or returns `None` when `error` is not one.

### RE-2: Syntax

`new(p)` accepts exactly the patterns the crate accepts, less the Unicode properties listed below, and refuses every other pattern with the crate's error.
Use `unicode_property_message(p, e)` for an unsupported property's name and the supported properties.

- **Constructs:**
  - literals and escapes;
  - `.` and classes, with ranges, negation, nesting, ASCII classes and the set operations `&&`, `--` and `~~`;
  - the Perl classes `\d`, `\s` and `\w`;
  - repetition (`*`, `+`, `?`, `{n}`, `{n,}`, `{n,m}`) and its lazy forms;
  - capturing, non-capturing and named groups;
  - the flags `i m s U u R x`, set inline or scoped;
  - the assertions `^ $ \A \z \b \B \< \>`, `\b{start}`, `\b{end}`, `\b{start-half}` and `\b{end-half}`.
- **Unicode.** Under the `u` flag, which is on by default, `\d` is Decimal_Number, `\s` is White_Space and `\w` is the word class below, and `i` uses Unicode simple case folding (CaseFolding.txt statuses C and S).
  The Unicode word class is the UTS #18 simple word class: Alphabetic, marks (M), decimal digits (Nd), connector punctuation (Pc) and Join_Control. It includes U+0301 COMBINING ACUTE ACCENT and U+2167 ROMAN NUMERAL EIGHT, an alphabetic letter number. `[^\W_]` uses the same class with ASCII underscore removed. So `(?i)k` matches the Kelvin sign, `(?i)[^k]` does not, and `(?i)ss` does not match `ß`. The tables are package constants ([LANG-20](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/language.md#lang-20-constants)) and are never charged.
- **Unicode properties.** `\p{..}`, `\P{..}` and the one-letter forms are looked up as the crate looks them up. The name is normalized (UAX44-LM3: case, spaces, `_`, `-` and a leading `is` are ignored), then resolved in the crate's order: a bare name is a binary property (unless it is `cf`, `sc` or `lc`), then a General_Category value, then a Script value; `K=V`, `K:V` and `K!=V` take a General_Category or Script value. The data is the Unicode 18.0.0 Character Database itself ([UNI-1](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/unicode.md#uni-1-one-pinned-unicode-version)).
  - Accepted: every General_Category value with `Any`, `Assigned` and `ASCII` (`\pL`, `\p{Lu}`, `\p{gc=Nd}`, `\p{gc!=Nd}`, `\p{cf}`, `\p{lc}`, `\p{sc}`), every Script value (`\p{Greek}`, `\p{sc=Grek}`, `\p{sc=Unknown}`), and the binary properties `White_Space`, `Alphabetic`, `Lowercase`, `Uppercase`, `ID_Start`, `ID_Continue`, `XID_Start`, `XID_Continue`, `Default_Ignorable_Code_Point`, `Math`, `ASCII_Hex_Digit`, `Hex_Digit`, `Join_Control`, `Dash`, `Diacritic`, `Extender`, `Ideographic`, `Unified_Ideograph`, `Quotation_Mark`, `Soft_Dotted`, `Terminal_Punctuation`, `Pattern_Syntax`, `Pattern_White_Space`, `Variation_Selector`, `Noncharacter_Code_Point` and the `Other_*` contributory properties.
  - The crate also accepts the binary properties outside this list (such as `Emoji` and `Bidi_Control`) and `Script_Extensions` (`\p{scx=Greek}`). The package refuses them with `UnicodePropertyNotFound`. These and the brackets below are the only patterns the crate accepts and the package refuses. The other way round, the package accepts `\p{sc=Unknown}` (`Zzzz`, every scalar `Scripts.txt` leaves out), which the crate refuses with `UnicodePropertyValueNotFound`. The corpus leaves out the crate's rows for these patterns.
  - Every other query is refused with the crate's error: `UnicodePropertyValueNotFound` when the crate cannot resolve a value (`\p{gc=Nope}`, `\p{sc=Nope}`, `\p{wspace=y}`), and `UnicodePropertyNotFound` otherwise (`\p{Nope}`, `\p{age=3.0}`, `\p{wb=ALetter}`).
- **Collating elements.** `[.` and `[=` inside a class, closed by `.]` and `=]`, are refused with `UnsupportedCollation`. The crate reads `[[.a.]]` as a nested class of `.` and `a`, which is not what a pattern written for a POSIX tool means. Write `[.a]` for that class.
- **Always refused**, as the crate refuses them:
  - backreferences and look-around: `UnsupportedBackreference` and `UnsupportedLookAround`;
  - a pattern that could match bytes that are not UTF-8, such as `(?-u:\xFF)` or `(?-u:\W)`: `InvalidUtf8`;
  - a pattern whose syntax tree is nested more than 250 deep, counted as the crate counts it: `NestLimitExceeded`.
- **Which error.** When a pattern has several errors, the error is the crate's. Parse errors come first, in the order the parser meets them. Then the nest limit is checked over the parsed tree. Then translation errors come, in translation order.

A refused pattern returns `Error(Syntax(SyntaxError(at, kind)))`. `at` is the byte offset in `p` where the crate's error span starts, and `kind` is the crate's error kind of the same name. `unicode_property_message(pattern, e)` formats either unsupported-property error with
the query from the original pattern and the supported property families: General_Category values, Unicode 18.0.0 Script values and the core binary properties above. It returns
`None` for other syntax kinds or when the pattern has no property at that offset.
It parses the supplied pattern with the usual parser scratch admission.
The kinds are the crate's syntax and translation error kinds, less three this build cannot raise (`UnicodePerlClassNotFound`, `UnicodeCaseUnavailable` and `InvalidLineTerminator`), and two of the package's own: `UnsupportedCollation`, and `ClassNameInvalid` for an unknown `[:name:]` in POSIX syntax:

```hirsel
pub type SyntaxKind: key = CaptureLimitExceeded | ClassEscapeInvalid | ClassRangeInvalid
  | ClassRangeLiteral | ClassUnclosed | DecimalEmpty | DecimalInvalid | EscapeHexEmpty
  | EscapeHexInvalid | EscapeHexInvalidDigit | EscapeUnexpectedEof | EscapeUnrecognized
  | FlagDanglingNegation | FlagDuplicate | FlagRepeatedNegation | FlagUnexpectedEof
  | FlagUnrecognized | GroupNameDuplicate | GroupNameEmpty | GroupNameInvalid
  | GroupNameUnexpectedEof | GroupUnclosed | GroupUnopened | NestLimitExceeded
  | RepetitionCountInvalid | RepetitionCountDecimalEmpty | RepetitionCountUnclosed
  | RepetitionMissing | SpecialWordBoundaryUnclosed | SpecialWordBoundaryUnrecognized
  | SpecialWordOrRepetitionUnexpectedEof | UnicodeClassInvalid | UnsupportedBackreference
  | UnsupportedLookAround | UnicodeNotAllowed | InvalidUtf8 | UnicodePropertyNotFound
  | UnicodePropertyValueNotFound | ClassNameInvalid | UnsupportedCollation
```

```hirsel
fn compile() -> Result[regex.Regex, regex.Error] {
  regex.new("[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}")   // Ok
}
fn backreference() -> Result[regex.Regex, regex.Error] {
  regex.new("(a)\\1")                                           // Error(Syntax(SyntaxError(at: 3, kind: UnsupportedBackreference)))
}
fn property() -> Result[regex.Regex, regex.Error] {
  regex.new("\\p{Nope}")                                        // Error(Syntax(SyntaxError(at: 0, kind: UnicodePropertyNotFound)))
}
```

**POSIX syntax.** `Basic` and `Extended` are the two POSIX grammars with the additions of the GNU tools. `new_with` accepts what `regcomp` accepts and refuses what it refuses, apart from the differences below.

- **Both:** `.`, `*`, brackets, `^`, `$`, `\w \W \s \S`, and the assertions `\b \B \< \>`, `` \` `` (start of text) and `\'` (end of text). A backslash before any other character makes it literal. A lone `\` at the end is `EscapeUnexpectedEof`.
- **`Basic`:** `\(..\)`, `\{n,m\}`, `\|`, `\+` and `\?` are operators, and the same characters without the backslash are literal. `^` is an assertion only where a branch or group starts, and `$` only where one ends. A `*` with nothing before it is a literal.
- **`Extended`:** `(..)`, `{n,m}`, `|`, `+` and `?` are operators. `^` and `$` are always assertions. An operator with nothing before it is `RepetitionMissing`, and a `)` that closes nothing is a literal.
- **Counts:** `{n}`, `{n,}`, `{,m}` and `{n,m}`, up to 32,767. A larger count is `DecimalInvalid`, and a `{` that does not hold a count is refused.
- **Brackets:** a `]` that comes first is a literal, a backslash is a literal, and `[:name:]` takes the twelve POSIX names. The classes are Unicode's, with the C library's choices: `[:digit:]` and `[:xdigit:]` are ASCII, other decimal digits are letters, and a no-break space is punctuation. With `ignore_case`, a range compares in upper case, so `[A-z]` holds letters alone, and `[Z-~]` holds `z` and no other small letter.
- **Refused by name:** back-references (`UnsupportedBackreference`), and `[.x.]` or `[=x=]` around more than one character or none (`UnsupportedCollation`). Around one character they mean that character: no locale's collation table is consulted.

These answers differ from the C library's on purpose:

| Pattern | Here | GNU C library 2.39 |
|---|---|---|
| An assertion in a repeated group, `(^a)+b` on `aab` | No match: `^` holds only at the start. GNU `grep` agrees. | Matches all of `aab`: the copies lose the assertion. |
| An anchor inside a pattern beside a newline, without `newline`: `a$.b` on `a\nb` | No match | Matches |
| `a*\B` on `ca` | The empty match at 1, the leftmost | The empty match at 2 |
| An escaped ordinary letter with `ignore_case`, `\x` on `x` | Matches | Never matches |
| A range with an end above U+007F, `[a-é]` | By scalar value | Refused in `C.UTF-8` |
| `ignore_case` for `ı`, `ß` and `ẞ`, `θ` and `ϴ`, and the like | Unicode simple case folding | The C library's upper and lower case tables |
| `\b`, `\<` or `\>` beside a byte that is not UTF-8 | The byte is not a word scalar | Not found |
| A pattern with several mistakes | The first one by position | Sometimes a later one |

**Patterns of bytes.** `new_bytes` reads the two POSIX grammars. `Perl` syntax is refused with `UnicodeNotAllowed`. Offsets in errors count bytes of the pattern.

- **`Ascii` and `Latin1`:** every byte is one character, in the pattern and in the text, so a match may start and end anywhere. `.`, negated brackets and ranges take bytes from `\x80` up. Under `Ascii` no class holds such a byte and it has no other case. Under `Latin1` the classes and the cases are those of ISO-8859-1: `[:alpha:]` and `\w` hold `\xaa`, `\xb5`, `\xba` and `\xc0` to `\xff` but `\xd7` and `\xf7`, `[:cntrl:]` holds `\x80` to `\x9f`, `[:punct:]` the rest, and `[:space:]` and `[:blank:]` hold none. `\xb5`, `\xdf` and `\xff` have one case.
- **`Utf8`:** a pattern that is UTF-8 means what it means to `new_with`. In any other pattern a byte that belongs to no scalar matches that byte wherever it stands, inside a scalar too, and `.` and brackets still take whole scalars. In a bracket such a byte matches nothing. As the end of a range it stands for the scalar with its value, and is refused with `UnsupportedCollation` when the other end is a scalar above U+007F.
- With `ignore_case`, `Utf8` refuses with `InvalidUtf8` a stray byte from `\x80` to `\xbf` outside a bracket and any as the end of a range. The C library gives those other answers than without `ignore_case`.

**Compared with Perl.** These Perl constructs have no counterpart in `Perl` syntax or mean something else there:

- **Perl, refused.** Look-around, back-references by number or name, atomic groups `(?>..)`, branch reset `(?|..)`, conditionals, `(?1)`, comments `(?#..)`, `(?'n'..)`, `(?^..)`, `(?n)`, `(?xx)`, `\Q..\E`, `\K`, `\G`, `\R`, `\X`, `\h`, `\H`, `\V`, `\N`, `\Z`, `\C`, `\cX`, `\e`, `\o{..}`, octal escapes, `\N{U+..}`, `\p{^X}`, `\p{L&}` and `\p{scx=..}`.
- **Perl, accepted with another meaning.** `a++`, `a*+` and `a?+` repeat a repeat and are not possessive. `(?R)` turns on CRLF mode and does not recurse. `\v` is the vertical tab alone. `\d`, `\w`, `\s` and `\b` are Unicode unless `(?-u:..)` surrounds them. `&&`, `--`, `~~` and `[` are operators inside a class.

### RE-3: Matching

A search of `s` from `at` gives the crate's `find_at(s, at)` answer: the **leftmost-first** match, which starts earliest at or after `at`, and is the one the pattern prefers among the matches that start there. Alternatives are preferred in order, greedy repetition prefers more and lazy repetition prefers fewer.

- **`at`.** The search starts at `at`, but assertions see the whole haystack: `^`, `\b` and the other look-behind assertions at `at` look at `s` before `at`, as in the crate.
- **Start-offset condition.** Over a `String`, `at` must be at most `string.byte_len(s)` and a scalar boundary, as for `string.slice`. Otherwise the operation fails with `Bounds` (RE-7). The crate accepts an `at` inside a scalar: the empty pattern on `"é"` from 1 gives `[2,2)` there and `Bounds` here.
- **Longest.** Under `longest`, the match is the leftmost-longest one: it starts earliest at or after `at`, and is the longest of those that start there. Lazy repetition then makes no difference to the span. The bounds of RE-7 are the same.
- **Positions** are byte offsets into `s`. In a `String`, no match, empty or not, starts or ends inside a scalar: a candidate empty match that would is skipped, as in the crate.
- `is_match(re, mut c, s, at)` is whether `find` would return a match.
- `find(re, mut c, s, at)` returns the match, or `None`.
- `find_bytes(re, mut c, data, at)` searches bytes that need not be UTF-8, and gives the `find_at(data, at)` answer of the crate's `regex::bytes::Regex`:
  - **`at`** is any offset from 0 to `list.len(data)`, inside a scalar or beside a stray byte too. Past the length the call fails with `Bounds`, where the crate panics.
  - **Bytes that belong to no scalar**, such as a lone continuation byte or a scalar cut short by the end of `data`, match nothing: not `.`, not a negated class, not `\W`. So a match that is not empty starts and ends at scalar boundaries, and from inside a scalar it starts after that scalar.
  - **Empty matches** may stand at any offset, inside a scalar too: `[a-z]*` on `"é"` from 1 gives `[1,1)`. Only there can the answer on valid UTF-8 differ from `find`'s, and from a scalar boundary only through an ASCII assertion such as `(?-u:\B)`.
  - **Assertions.** `^`, `$` and the ASCII word assertions look at single bytes. A Unicode word assertion takes a byte that belongs to no scalar for a non-word scalar, and `\B`, `\b{start-half}` and `\b{end-half}` fail beside one on a side they look at. So no Unicode word assertion holds inside a scalar. In a POSIX syntax such a byte counts, as in glibc, for the Latin-1 character with its value: `\xc3` is a word scalar there and `\xa9` is not, and `\B` may hold beside either. The crate differs in one place: behind stray continuation bytes that follow a whole scalar it still sees that scalar, so `\bbar` is missing from `foo\x80bar` there though found in `foo\xFFbar`. Here it is found in both.
- `find_end_bytes(re, mut c, data, at)` is `None` exactly when `find_bytes` is. Otherwise it gives the end of some match that starts no earlier than the match of `find_bytes`. When no match of the pattern holds a line feed, that end is on the line of the match of `find_bytes`. It reads no more of `data` than shows that there is a match, so a search for matching lines needs neither the start nor the full length.

```hirsel
fn leftmost_first(re: regex.Regex) -> Option[regex.Match] {   // re from new("ab|abc")
  let mut c = regex.cache(re)
  regex.find(re, mut c, "xabc", 0)                                 // Some(Match(start: 1, end: 3))
}
```

### RE-4: Iteration and counting

A `Cursor` walks the non-overlapping matches of `s` in order, as the crate's `find_iter` does when it is started at `at`.

- `cursor(at)` starts an iteration at `at`. It is not finished, and no match has ended at `at`.
- `next(re, mut c, s, mut k)` searches from the cursor. On a match `[i, j)` it moves the cursor to `j`, records that a match ended at `j`, and returns the match.
- **Empty matches.** A match that is empty and ends where the previous match ended is not returned: the search is repeated from the next scalar boundary, as in the crate's iterator. So `a*` over `"baaab"` returns `[0,0)`, `[1,4)` and `[5,5)`, and never `[4,4)`. When that duplicate is at `string.byte_len(s)`, there is no next boundary: the cursor is finished and `next` returns `None`.
- **The end.** On no match `next` returns `None` and marks the cursor finished. A finished cursor stays finished, and `next` and `next_captures` return `None` and `false` for it without searching.
- **What a cursor holds.** A cursor holds its position, its two marks and what its walk has cost (RE-7). It walks one haystack: pass the same `s` and `re` to every call, and make a new cursor for a new haystack. A call with a haystack of another length, another regex or another cache is still answered in full, from the held position with the held marks, and fails with `Bounds` when the position is not a valid `at` for it (RE-3). A call with a different haystack of the same length may miss matches, because a walk remembers which threads failed in the text it has read.
- `count(re, mut c, s)` is the number of matches `next` returns from `cursor(0)`. It is the crate's `find_iter(s).count()`.

```hirsel
fn errors(re: regex.Regex, log: String) -> u64 {   // re from new(" [5][0-9]{2} | [4][0-9]{2} ")
  let mut c = regex.cache_with_budget(re, 1048576)
  regex.count(re, mut c, log)
}
```

### RE-5: Captures

A `Groups` holds one span or none for each group of its regex. `groups(re)` makes it with every group none.

- **Groups of a regex.** Groups are numbered as the crate numbers them: group 0 is the whole match, and the capturing groups are numbered from 1 in the order of their opening parentheses. A group that the crate's translation removes, because it lies inside a repetition `{0}` or `{0,0}`, keeps its number, but takes no part in any match and has no name.
  - `group_len(re)` is 1 plus the largest number of a group that is not removed. It is the crate's `captures_len()`. So `(a)|b(?<gone>c){0}` has 2 groups, and `(?<gone>a){0}(?<live>a)` has 3, with group 1 always none.
  - `group_index(re, name)` is the number of the group named `name`, or `None` when no group that is not removed has that name. It agrees with the crate's `capture_names()`.
- `captures(re, mut c, s, at, mut g)` searches as `find` does. On a match it writes every group's span into `g` and returns `true`; the spans are the crate's `captures_at(s, at)` spans in the original haystack, and a group that took no part is none. An empty span (`[i, i)`) that took part differs from none. On no match it returns `false` and sets every group of `g` to none.
- `captures_bytes(re, mut c, data, at, mut g)` fills or clears `g` as `captures` does, searching by the rules of `find_bytes` (RE-3). Group 0 is the answer of `find_bytes`. Every offset is into the original bytes. On valid UTF-8 from a scalar boundary the groups agree with `captures` unless the byte search takes an empty match inside a scalar.
- **Under `longest`** the span is the longest one, and the groups are those of the path the pattern prefers among the paths that match that span, as in RE2 and Go. POSIX instead makes each group from left to right as long as it can be, so `(a|ab)(bcd|cd)` on `abcd` has group 1 at `a` here and at `ab` there.
- `next_captures(re, mut c, s, mut k, mut g)` is to `captures` what `next` is to `find`. When it returns `false`, every group of `g` is none.
- `resume_captures(re, mut c, data, mut s, mut g, budget, mut spent)` goes on with the search that `capture_search(at)` began, for at most `budget` units, and adds the units it used to `spent`. A unit is one byte read by a scan or an automaton pass, or one thread stepped by the fallback engine.
  - **Answer.** On valid UTF-8, `Found` and the spans in `g`, or `NotFound`, are what `captures` gives. In other bytes, a byte that is no part of a scalar matches nothing, and no empty match stands before a continuation byte. Invalid bytes never stop the search, and it reads nothing outside `data`.
  - **Budgets.** For the same cache contents at the start, neither the answer nor the total of `spent` depends on the budgets. With a budget of 1 or more, a call that returns `Paused` has made progress. With 0 a call returns `Paused` and changes nothing.
  - **Groups.** `g` is to be read only after `Found`. After `Paused` and `NotFound` its contents are unspecified.
  - **Between calls.** Every call takes the same `re`, `c` and `data`. It fails with `Fail` when any other search has used `c` since the last call, when `data` has another length, and when the search has already returned `Found` or `NotFound`. A changed text of the same length is not detected.
- `group(g, i)` is group `i`'s span, or `None` when it is none or `i` is not below `group_len`.

```hirsel
fn names(re: regex.Regex, t: String) -> u64 {   // re from new("\\{\\{(.*?)\\}\\}")
  let mut c = regex.cache(re)
  let mut g = regex.groups(re)
  let mut k = regex.cursor(0)
  let mut total: u64 = 0
  while regex.next_captures(re, mut c, t, mut k, mut g) {
    match regex.group(g, 1) {
      Some(m) => { total += m.end - m.start },
      None => {}
    }
  }
  total
}
```

### RE-6: Charges

The package is ordinary Hirsel code: it has no bodiless function and adds no core function. Its charges are the [MEM-24](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/budgets.md#mem-24-logical-charges) charges of its own source. This rule fixes what a caller can rely on.

- **`new(p)`** admits exactly this sequence, with `L = string.byte_len(p)`, and nothing else:
  1. the parse arena, one list of `L + 1` 64-byte nodes, in one admission of `64 × (L + 1)` bytes;
  2. while parsing, the group-name list, a `List[u32]` of two words per named group, grown by `list.push`;
  3. after a successful parse, the translation arena, one list of `L + 1` 64-byte nodes, in one admission of `64 × (L + 1)` bytes;
  4. while translating, the class-range pool, a `List[u32]` of two words per scalar range, grown by `list.push`;
  5. after translation, the parse arena is refunded, and a counting pass sums the program's size. For each class with a scalar above U+007F it builds the class's UTF-8 byte automaton in a scratch pool: a node list, an edge list, a list of classes and a hash table, each grown by `list.push` or replaced by a larger list, and one 12,288-byte list of open edges made at the first such class. The pass admits nothing else. It stops as soon as its running total exceeds `SIZE_LIMIT`; then `new` refunds everything and returns `Error(TooBig(SIZE_LIMIT))` (RE-8);
  6. otherwise the program's lists, each in one admission at its exact size; their total is `size(re)`, a function of `p` alone. A pattern that RE-7 matches as a chain has a list of up to 16 steps of 80 bytes among them. A pattern that RE-7 searches line by line has the scanning table of its literals among them, and an outline (RE-7) has its literals and two line feeds in one list of up to 66 bytes. One more scratch list, four bytes for each node of the largest class automaton, is admitted with them. The capture table (RE-7) and its bounded scratch lists come after these. Then the translation arena, the range pool, the automaton pool, that list and the name list are refunded, and `new` returns `Ok(re)`.

  Growth is charged as [MEM-26](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/budgets.md#mem-26-growth-charges-the-current-limit) says. Steps 1 to 4 and the automaton pool of step 5 are ordinary admissions under the current limit and have no size limit of their own. When the current limit refuses any admission, the refusal raises `Capacity` ([MEM-21](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/budgets.md#mem-21-admission)) and the cleanup refunds everything `new` admitted. On `Syntax` everything is refunded too.
- **`cache_with_budget(re, budget)`** makes one `List[u32]` of exactly `W` words, every word written, and admits it in one admission: `cache_bytes_with_budget(re, budget)` = `round8(4 × W)` bytes. On refusal it raises `Capacity(requested: cache_bytes_with_budget(re, budget), available: a)`, where `a` is what the current limit had, and admits nothing. `W` is the layout for `S` automaton states per direction:
  - `W(S) = 2 × S × (C + 20) + F`, with `F = 32 + C + 3 × (Nf + Nr) + 13 × Nf + 8 × G × (Nf + 1)`;
  - `C` is the number of byte classes of `re` plus two (end-of-input and state-acceleration metadata) and, for Unicode word assertions on text in Perl syntax, two additional columns per non-ASCII class (word and non-word), `Nf` and `Nr` the states of its forward and reverse automata, and `G = group_len(re)`;
  - `S` is the largest whole number with `W(S) ≤ budget / 4` (rounded down), but never below `MIN_DFA_STATES` (16) and never above `(2^30 − 1) / C − 1` (the division rounded down).

  So `cache_bytes_with_budget(re, 0)` is the smallest cache, `W(16)`, and the cache also holds the full two-frontier scratch of the fallback engine, for every group, and the failed threads of a walk. `cache_bytes_with_budget` is a pure function, so `budget = 2^64 − 1` gives the largest layout, which a real limit refuses.
- **`cache(re)`** is `cache_with_budget(re, b)`, and `cache_bytes(re)` is `cache_bytes_with_budget(re, b)`, for the budget `b` the pattern asks for: `4 × W(S)` bytes with `S = 16 × Nf`, at least 64 and at most 512, or `DEFAULT_CACHE_BUDGET` (262,144) when that is less. The pattern `a` gets 96 states in 21,528 bytes.
- **`dense(re, limit)`** makes a table of two bytes for each transition, `C − 1` of them for each automaton state and one more row, with `C` as above, and a list of 256 bytes. It gives `None` when the table would have more than `limit` transitions, or 65,535 when that is less, and for a pattern with a Unicode word assertion or a word assertion of a byte pattern. It builds the states in a cache with room for `limit` transitions, which it drops at the end. `dense_is_match(d, s)` admits nothing and answers what `is_match(re, c, s, 0)` answers.
- **`groups(re)`** makes one `List[u64]` of `2 × group_len(re)` words and admits `round8(16 × group_len(re))` bytes in one admission, or raises `Capacity`.
- **Clones.** Every word of a cache's and a groups' list is written, so a list's length is its capacity, and `clone` admits exactly the cache's `cache_bytes_with_budget(re, budget)` or `round8(16 × group_len(re))` again ([MEM-17](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/memory.md#mem-17-clone)).
- **Searching admits nothing.** `is_match`, `find`, `find_bytes`, `find_end_bytes`, `captures`, `captures_bytes`, `next`, `next_captures` and `count` call no allocating operation, on any path: clearing, restarting and falling back included. They write only into the `Cache`, `Groups` and `Cursor` they are lent.

**Automaton states.** A state is named by its set of automaton states and the byte context beside it. A forward key lists the states in priority order. A reverse key has no order, so when its states outnumber the 32-bit words of one bit per reverse state, it is stored as those bits instead; the states of a class's reversed byte automaton that share a last byte make such keys. Either form is one entry of the same key arena.

**Answers do not depend on the cache.** When one direction's table is full, it is cleared and keeps the state the search is in. When a state cannot fit even in a cleared table, or clearing does not pay (RE-7), or a word assertion needs context outside the automaton (malformed UTF-8 or non-ASCII POSIX byte semantics), the search starts again from its own `at` on the fallback engine. On valid UTF-8, Unicode word assertions in Perl syntax use the word property of the scalar containing each non-ASCII byte. All bytes of that scalar share the property in both directions. ASCII word assertions still treat the same bytes as non-word. So a completed search returns the same answer whatever the cache's size and whatever it held before. Steps are not covered by this: RE-7 says how they depend on the cache.

```hirsel
fn exact(re: regex.Regex) -> Result[regex.Cache, Capacity] {
  bound bytes regex.cache_bytes(re) { regex.cache(re) }   // fits; with one byte less, cache raises Capacity
}
```

### RE-7: Steps and failures

The package is user code to [MEM-30](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/budgets.md#mem-30-step-bounds): every call and loop back edge inside it takes a step.

- **Steps depend on the cache.** The steps a search takes follow from the package's source, the pattern, the haystack, `at` and the cache's contents. A cache that already holds the states a search needs saves the steps of building them, and a cache size that makes a search clear or fall back adds steps. So one step bound can let a search through with one cache and stop it with another. This is ordinary deterministic state: a cache is a value that only the program's own calls make and change, so the same build, source and replay inputs give the same cache history, the same steps and the same stopping step on every run of that build and in its replay ([SEM-8](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/semantics.md#sem-8-determinism)); the cache history itself is the same on every build. No engine keeps a cache of its own, and no instruction-set level changes how many loop iterations a skip takes ([SEM-11](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/semantics.md#sem-11-vectors)).
- **One search.** Let `b` be the bytes a search inspects: forward from `at` until the match is decided (the automaton dies or `s` ends), backward over the match to find its start unless every match of the pattern has the same number of bytes, and one byte of look-behind. `N = Nf + Nr`, and `G` is `group_len(re)`.
  - Complete literal and delimiter matchers take O(b + 1) steps with no automaton state construction. For one to eight complete, assertion-free literals of the same byte width from two to eight, the scanner compares the complete packed literal at candidate positions or intersects both nibbles of every byte to keep one bit per possible literal. The first surviving position is the leftmost match. A single complete literal needs no verification after the substring search. A literal followed only by a greedy, bounded repetition of one ASCII range can be checked at each prefix hit when its maximum is at most 255. Rejected hits resume one byte after the start so candidates can overlap. For other leftmost-first literal alternations with a prefix scanner, the compiled table can also hold up to 250 full literals of at most 100 bytes each. A candidate is confirmed in source order among arms beginning with its first byte. The chains and their index are included in the program size. For ASCII delimiters enclosing zero or more or one or more scalars other than the closing byte, the first closer determines the end. An empty rejected pair allows a fresh search starting at its closer. A separate closing-byte alternative is eligible when the delimiters differ and the interior may be empty. Captures still use the same resolution rules.
  - A pattern is a *chain* when a literal that the scan looks for is followed by at most 16 steps that can each end at one place only: literals, assertions, alternations of literals of up to eight bytes where none begins another, and repeats of one class. A repeat is such a step when it has a fixed count, when what follows cannot begin with a character of its class, or when it is greedy, unbounded and followed only by literals of its class that end the pattern; then the match ends at the last place in the repeat where those literals stand. One repeat of a class may also stand before the literal, as in `[a-z]+@example\.com`. The search checks each place where the literal stands, 16 bytes of a repeat at a time, with no automaton state construction, in O(b + 1) steps. It hands the rest of the search to the automata in three cases: a repeat stops at a byte past U+007F and its class holds some of those scalars but not all, the literal stands in text that an earlier place has read more than 64 bytes into and failed, or at least 16 places failed and they stand less than 24 bytes apart on average. A search that goes back from an inner or final literal also leaves the rest to the automaton, after 16 failed places less than 64 bytes apart on average. So no text is read again from each place in it. The bytes read before that count as read past the match (below).
  - A pattern that cannot match a line break, and in which every match holds one of at most 32 literals that are rarer in text than what a match begins with, is searched line by line, as `e[a-z]+q` is for `q`. The search looks for the next of those literals from `at`, and runs only over the line that holds it, or over the rest of `s` where that line has no end within 512 bytes. A line without a match sends it on to the next literal after that line. After 16 such lines, if the literals passed over fewer than 64 bytes for each, the rest of the search runs without them. The lines do not overlap, so this adds O(b + 1) steps, where `b` also counts the bytes passed over.
    - Where every match passes one place that starts the literal, the reverse automaton first matches what the pattern has before that place, back from the literal and no further than the line. A literal it cannot reach is passed over with no search of its line. The search stops asking when more than half of the answers after 16 literals were yes, or once the answers have read 1,024 bytes more than four times those passed over, so this too adds O(b + 1) steps.
    - A literal up to about twice as common in text as what a match begins with is looked for in the same way, but has to pass over 1,024 bytes for each line. When it is more common than that and follows a repeat of any character, as `//` does in `return .*;.*//`, the search looks for the beginning first, and runs over the rest of a line only if that holds the literal. It stops asking when more than half of 16 lines did.
  - A pattern is an *outline* when it is a sequence of at most eight literals, 64 bytes together, with `.*` or nothing between, before and after them, and at most a multi-line `^` at its beginning and a multi-line `$` at its end, where `.` takes everything but a line feed. `find_end_bytes` looks for the rarest of the literals, with the line feed that `^` or `$` puts beside it, and looks for the others once on that line, with no automaton state construction, in O(b + 1) steps. A line that holds them all but is not ASCII is searched as `find_bytes` searches it, and no further than its end.
  - `dense_is_match` takes one step for each byte it inspects, and one for the end of `s`. It looks for no literal first, so on a long string that seldom matches, `is_match` with a `Cache` can be faster.
  - Through the automaton, a search takes O(b + 1) steps when every state it reaches is cached, plus O(N) for each state it builds. It builds at most one state per inspected byte.
  - On the fallback engine, it takes O((b + 1) × Nf × (h + 1)) steps. `h` is `G` when the fallback engine must resolve captures and 1 when it needs only the whole match. Each step of a thread copies its `2h` slots. A search restarted on the fallback engine pays its automaton steps before the restart as well.
  - To resolve captures in an automaton match, `captures`, `captures_bytes` and `next_captures` go over the match again. This takes O((m + 1) × Nf × (G + 1)) steps for a match of `m` bytes, and none on a miss. When no state of the program can go on in two ways for one byte, the bytes of a match fix its path, and a table that `new` built gives the path in O(m + G + 1) steps. Such a table has at most 4,096 entries. If a row for every state does not fit, the states inside a scalar have none: the walk goes over their edges, at most 64 for a byte. Otherwise a match that fits the cache is retraced: the preferred branch of each split first, and no state twice at one position. The walk can skip a preferred branch when a lower bound on its byte count exceeds the remaining match length. The bound counts only required bytes and treats a loop edge to a later state as zero. A branch that waits at consecutive bytes, as a loop over a class leaves behind, takes the room of two entries once the cache is full. A longer match runs the PikeVM. The following compile-time test permits fixed offsets instead.
    - The translated HIR must have exactly one participating capture group, numbered 1. The root must be a single sequence consisting of that capture with only literal nodes before and after it. Either literal sequence can be empty. The group is mandatory and has no enclosing alternation or repetition. Its body may contain alternation or repetition. The compiler records the UTF-8 byte widths of the literal prefix and suffix. Patterns with captures outside this shape use the PikeVM.
    - The whole-match search still decides the leftmost-first span `[start, end)`. Every successful path for that span consumes the same literal prefix before entering group 1 and the same literal suffix after leaving it. Thus the group always participates and its span is `[start + prefix, end - suffix)`, regardless of the winning path through the group.
    - Eligible searches pay the ordinary whole-match steps, with `h = 1` if the search falls back. Publishing groups pays its normal call step under MEM-30. Writing the two fixed offsets takes no calls or loop back edges and adds no steps. The evaluator, Cranelift, LLVM and replay charge the same calls and loop back edges.
  - So one search takes O((n + 1) × N × (G + 1)) steps at most, with `n = string.byte_len(s)`.
- **Clearing that does not pay.** A direction's table that fills is cleared, at most three times in a row. When it fills again with fewer than ten inspected bytes for each state built since the last clear, the table is emptied, the search restarts on the fallback engine, and that direction's next searches go straight to the fallback engine: one search the first time, twice as many each time this happens again, at most 32 (1, 2, 4, 8, 16, then 32 each time after). Those searches are counted per direction in the cache, so they are part of its deterministic state. A search that completes in the automaton without a clear, or with four inspected bytes for each state built since its last clear, ends the doubling. So a cache is never left unusable: after an input that defeats the automaton, ordinary inputs are served by it again.
- **One piece.** A call of `resume_captures` takes O((budget + 1) × N × (G + 1)) steps: a unit can build one automaton state or follow one thread's empty edges, and publishing the groups takes one pass over them.
- **Anchored patterns.** When every path through a pattern begins with `\A` or a `^` outside multi-line mode, a search from `at > 0` returns no match in O(1) steps, a search from 0 stops at the first byte no match can continue through, and a match's start is 0 without a backward pass.
- **A pass is linear.** A pass over `s` (`count`, `replace`, `split`, or a cursor stepped by `next` or `next_captures` from 0 to its end) takes O((n + 1) × N × (N + G + 1)) steps: linear in the text for a fixed pattern.
  - A search may have to read far past the match it returns. `a+z|a` on a run of `a` reads the whole run to learn that no `z` follows, and returns one `a`. Repeating that from every match is quadratic.
  - Searches count the bytes they read more than 64 past their match. Once a pass has read 16 of them for each byte of `s`, it *walks*: the rest of the pass runs on the fallback engine, which keeps in the cache the threads that were still running past the last match. None of them can reach a match, so the next search drops any thread that meets one of them, and no state reads the same byte past a match twice. Passes that never reach that count, which is every pass whose matches are decided a bounded distance past their end, stay on the automaton.
  - The matches are the same either way.
  - The cache keeps the failed threads of one walk. When cursors that walk take turns on one cache, each starts again without them at every turn, and the bound does not hold for them: give each cursor its own cache.
- **`new(p)`** takes O(L × 9,700 + size(re)) steps, where `L` is the pattern's byte length. A class escape materializes at most 821 ranges (`XID_Continue`), and Unicode case folding makes three passes over at most 450 runs per class. A class's byte automaton is built from its ranges cut into byte rectangles, at most seven for a range of one UTF-8 width, in a constant number of steps for each rectangle, and its reverse in three passes over its edges. A program with groups and at most 1,024 states is tried for a capture table, at most twice, which visits each state at most once for each of at most 1,024 rows.
- **Under `bound steps`.** A cache declared outside a `bound steps` scope cannot be lent `mut` into it (MEM-30, "Places outside"). To run a search under a bound, make the cache inside the body, or move a prepared cache in and return it with the result.
- **Failures.** The operations fail only with:
  - `Fail`, for a cache or groups of another regex (RE-1), and for a `CaptureSearch` resumed out of turn (RE-5);
  - `Bounds`, for an `at` or a cursor position past the end or inside a scalar (RE-3, RE-4);
  - `Capacity`, for a refused admission of `new`, `cache` or `groups` (RE-6), the only operations that admit;
  - `OutOfTime`, at a step under an exhausted bound.
- **Order of checks.** `replace` and `split` check the cache's identity before they allocate, so a cache of another regex is `Fail` under any byte limit. A replacement that names no group but the whole match (`$0`) takes no capture pass and allocates only its output. Every search operation checks, in order: the cache's identity, then the groups' identity, then whether the cursor is finished (which ends the call), then `at`. So a cache of another regex is `Fail` even with a bad `at` or a finished cursor.
- **Sites.** `Fail`, `Bounds` and `Capacity` are sited inside the package operation, at the check or the refused core call that raised them: [FAIL-2](https://github.com/hirsel-lang/hirsel/blob/main/docs/spec/failure.md#fail-2-causes) moves sites out of core functions only, and the package is not core. `OutOfTime` is sited where MEM-30 puts it. The step of the call into a std regex operation is the caller's call expression, so a bound exhausted there stops at the caller's call, and a bound exhausted inside stops at the call or loop inside std that took it.

```hirsel
fn bounded(re: regex.Regex, s: String) -> Result[u64, OutOfTime] {
  bound steps 1000000 {
    let mut fresh = regex.cache(re)
    regex.count(re, mut fresh, s)
  }
}
```

### RE-8: Size limits

`new` is bounded by one limit on the program it compiles, as the crate is.

- **`SIZE_LIMIT`** is 10,485,760 bytes, the crate's default NFA size limit. `new(p)` returns `Error(TooBig(SIZE_LIMIT))` when the compiled program's size, which `size(re)` would be, exceeds it. Like the crate's `CompiledTooBig(size_limit)`, the error carries the limit, not the size. The steps of a chain (RE-7) never make a pattern too big: where they would take the size past the limit, the program is compiled without them. The counting pass of RE-6 stops once its running total exceeds the limit, before any of the program's lists is admitted, so a `TooBig` pattern admits no program, and a pattern whose size does not fit in `u64`, such as `a{4294967295}{4294967295}`, is `TooBig(10485760)` like any other.
- The limit is on the program only. The parse and translation scratch of RE-6 is not counted toward it: it is admitted under the current limit, and its refusal is `Capacity`, never `TooBig`. So a 90,000-byte literal pattern is accepted, as the crate accepts it.
- The size counts the package's own charges, not the crate's memory, so a pattern near the limit may be refused here and accepted by the crate, or the other way round. The conformance corpus has no pattern within a factor of ten of either side's limit, and the package's own threshold is checked against hand-derived sizes.
- Searching has no size limit and raises no size error. The cache is bounded (RE-6), and RE-7 bounds a search's steps for every accepted pattern.

```hirsel
fn huge() -> Result[regex.Regex, regex.Error] {
  regex.new("a{1000}{1000}")   // Error(TooBig(10485760))
}
```

### RE-9: Look-around and back-references

The module `regex.backtrack` is a second engine with its own `Regex` and its own limits. RE-1 to RE-8 describe the rest of the package and do not apply to it, except where this rule says so.

- **Sharing.** The compiled `Regex` and `ByteRegex` are `shareable + cross`. Each task searching with the same pattern needs its own `Scratch`.
- **Options.** `ignore_case` and `newline` mean what they mean in `regex.Options`. `newline` lets `^` and `$` match at every line. In POSIX syntax `.` and a negated bracket then no longer match a newline. In `Pcre` syntax `.` does not depend on it: `.` matches a newline only under `(?s)`.
- **`Pcre` syntax** is PCRE2's, in UTF mode with Unicode properties: `\w`, `\d`, `\s`, `\b` and the POSIX classes cover all of Unicode, and case folding is simple Unicode folding. The match is the first in PCRE2's order. It has look-ahead, look-behind, numbered, relative and named references, atomic groups, possessive repeats, `\K`, `\G`, `\Q..\E`, comments and the inline flags `i m s x xx n U`.
  - A look-behind needs a greatest length, and one of varying length may reach back at most 255 characters. Otherwise the pattern is refused as `UnboundedLookBehind`. The longest reach is tried first.
  - `Unsupported` are recursion, subroutine calls, conditionals, `(?|`, callouts, verbs and options in `(*..)`, `(?[`, `\X`, `\C`, `[[:<:]]`, collating elements, the flags `J a r`, a bare script name in `\p` (write `sc:Greek`), and groups nested more than 250 deep.
- **`Basic` and `Extended` syntax** are read as `new_with` reads them, with `\1` to `\9` added. A reference in `Extended` is a GNU extension. It must name a group that has closed before it, and a group of an earlier alternative cannot be named in a later one; anything else is `UnknownGroup`. The match is the longest of the leftmost ones, whichever alternative comes first.
- **Patterns of bytes.** `new_bytes(pattern: Bytes, options: Options, charset: regex.Charset)` returns this module's `ByteRegex`, for `byte_scratch(re, budget)` and `byte_find(re, mut w, data, at, steps)`, which are `scratch` and `find` for it. In POSIX syntax it reads what `regex.new_bytes` reads (RE-2). In `Pcre` syntax:
  - `Ascii` and `Latin1` are PCRE2 without UTF mode: a character is a byte, and `\x{100}`, `\400` and `\N{U+41}` are refused. `Ascii` has PCRE2's built-in tables, and `Latin1` those PCRE2 makes in an ISO-8859-1 locale, for classes, `\w`, `\b` and cases. `git grep -P` uses the locale's tables only with `-i` and a byte from `\x80` up in the pattern.
  - Whatever the tables, `\h` holds `\xa0`, `\v` and `\R` hold `\x85`, and `\p{..}` has Unicode's answers for U+0000 to U+00FF.
  - `Utf8` refuses a pattern that is not UTF-8 with `InvalidUtf8`.
- **References.** A reference matches what its group matched last, scalar by scalar under `ignore_case`. A reference to a group that has not taken part never matches.
- **Repeats.** An iteration that matches nothing ends an unbounded repeat, so `(a*)*\1` finishes by itself. A counted repeat is a counter and takes no copies of its body. `new` returns `TooBig(10485760)` when the program would exceed `regex.SIZE_LIMIT`.
- **`find(re, mut w, data, at, steps)`** finds the first match that starts at or after `at`. `data` need not be UTF-8. `at` is any offset up to the length, and one past it fails with `Bounds`. A match starts at `at` itself or at an offset outside every character, and in `Pcre` syntax not before a byte that could continue a character (`\x80` to `\xbf`) even where it stands alone. Look-behind, `\b` and `^` see the text before `at`.
- **Steps.** One step is one instruction, one character of a run, or one byte or folded character compared by a reference. `steps` covers the whole call, over all the starts it tries. Looking for the next place that can begin a match, or for text that every match holds, takes no steps: after a few starts have failed, or fewer that took many steps, a `Pcre` search without references asks a linear-time pattern that accepts at least the same texts, at most 16 times in a call. When the steps run out, `find` returns `StepLimit`. `steps_left(w)` is the number of steps the last search with `w` did not take, and 0 after `StepLimit`; before any search it means nothing. A search looks whether its task is cancelled (`task.check_cancel`) after every 65,536 steps, or at the end of the run of one item that passes that number. Where the pattern ends in a literal and has no look-around and no atomic group, a greedy run of one item stops at the last place that literal stands, so the characters after it take no steps. The work of one step has a bound that depends on the pattern alone.
- **Memory.** `scratch(re, budget)` makes all the memory that searches with `re` use, in `budget` bytes, or in the least the pattern needs if that is more. That includes the cache of the linear-time pattern, where an eighth of the budget holds it; with less, a search tries every start. A search allocates nothing. When the scratch is full, `find` returns `MemoryLimit`.
- **`group(w, i)`** is group `i` of the last search with `w`. It is `None` when that search did not return `Found`, whatever an earlier one found, and when the group took no part in the match.
- **A scratch of another regex** fails with `Fail` before anything is searched, as a cache does (RE-1).

**Where `Pcre` differs from PCRE2.** The answers were compared with `pcre2test` 10.46 under `utf,ucp`, without its start, possessive and anchoring optimizations: with them it misses some matches, such as those of `(e?(b)?+)`. Its interpreter answers for texts that are UTF-8, and its JIT with `match_invalid_utf` for the others.

- As in the JIT, no match starts before a stray continuation byte (`\x80` to `\xbf`) unless the search starts there: `(?<=c)` does not match `c\xa9`, where the interpreter finds an empty match at 1. Before any other stray byte one may start, as in `c\xff`. Between two stray bytes neither `\b` nor `\B` holds.
- In a look-behind of varying length the JIT ends the text where the look-behind begins, so `(?<=b??$)` matches at 0 in `a`. Here, as in the interpreter, it matches only at 1.
- A look-behind of varying length reaches back as far as the stray byte before it. The JIT gives such a branch up, and the interpreter reads on past the byte and may crash. In `\xffa`, `(?<=.b?)` matches at 2 here, as `(?<=.b|.)` does in PCRE2.
- The JIT does not try the first passes of a possessive repeat of two or more another way when it repeats a group of several branches that captures: `(ab|a|b){2,}+` does not match `ab`. Here, as in the interpreter, it does.
- PCRE2 looks at the second branch of a group repeated `{0}` to tell whether a pattern is anchored, so `(|^){0}b` does not match `ab`. Here such a group is as if it were not there, as PCRE2 documents it.
- PCRE2 reads `\N{U+ }` as U+0000. Here the digits are missing and the pattern is refused.
- PCRE2 takes a newline before a stray byte for the end of the text, so `^` does not match after it. Here a line starts there.
- In a search from an offset, PCRE2's interpreter forgets the text before the reach of a look-behind unless it is told that the text is UTF-8, so `(?<=\b..)` matches at 4 in `abcdef`. Here, as in the JIT, it does not.
- Some look-behinds that PCRE2 calls unlimited have a bound and are accepted, such as `(?<=(?:a+){0}b)`.

**Where `Basic` and `Extended` differ from glibc.** glibc misses some matches when a reference names a group in a repeat, and lets a group that took no part match as empty. Here the first are found and the second never match.
