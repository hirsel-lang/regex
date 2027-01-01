# hirsel.ai/regex

Regular expressions over strings and bytes for Hirsel, with the syntax and leftmost-first
semantics of Rust's `regex` crate, or with POSIX basic and extended syntax and
leftmost-longest matching. Its `backtrack` module adds look-around and back-references, for
patterns in PCRE2 or POSIX syntax. The package is `hirsel.ai/regex@2`: pure Hirsel,
with `authority: []`. It depends on `std@1` and `hirsel.ai/unicode@1`.
The Unicode 18.0.0 data supplies every general category, every script and the
core binary properties through `\p{..}` and `\P{..}`.

## Changes in 2.9.1

- A cursor discards cached literal hits when the text length or search cache
  changes. An extended text can contain a match beyond the old end.
- When recovering captures, the matcher skips a preferred branch if its minimum
  byte count exceeds the space left in the match.
- A literal search can compare both ends across a block of possible starts.
  If a three-byte literal gives a false hit, the next block checks all three
  bytes together.

## Changes in 2.9.0

- `dense(re, limit)` builds the whole automaton of a small pattern once, and
  `dense_is_match` searches with it without a `Cache`. It suits a program that
  keeps many patterns and asks each of them about short strings.

## Changes in 2.8.8

- Short alternatives of equal-width ASCII classes use Shift-And. Each byte
  advances the matching prefixes of all alternatives in one word.
- Word boundaries around an ASCII word class can be checked at the ends of
  maximal runs, including when a neighbouring character is non-ASCII.
- Capture recovery can skip an initial stretch that leaves the forward DFA
  at its unanchored start.

## Changes in 2.8.7

- Two adjacent greedy, nonempty runs of disjoint ASCII classes, such as
  `[a-z]+[0-9]{2,4}`, can match directly at the boundary between the runs.
- A search that works back from a literal can check both ends of the literal
  on its first probe. The forward DFA reuses the transition that stopped a block.
- Compilation handles plain ASCII ranges directly and stops collecting candidate
  literals once the alternatives are too frequent to help.

## Changes in 2.8.6

- A literal search can check the first and last byte at up to 64 positions at once.
  It verifies the whole literal at the first possible start. After a false hit it
  resumes the prepared search one byte later, keeping overlapping matches.

## Changes in 2.8.5

Patterns, answers and signatures are the same.

- A literal with `^` before it or `$` after it, such as `(?m)e$`, gives the span of its match
  without an automaton. So does `(?m)^$`.
- A pattern that starts with a byte, any one scalar and another literal, such as `x.y`, looks for
  both ends at once and needs no automaton either.

## Changes in 2.8.4

- A search goes straight to the next character outside ASCII for patterns that must start there, and
  past the rest of a line where only its end matters. `hgrep` takes 99%, 26% and 20% fewer
  instructions for `[^\x00-\x7F]`, `^[a-z_]+\(` and `^\s*$`.
- One to three single bytes (`a|b`), and two to eight literals told apart by their first three bytes
  (`foo|bar|quux`), take 44% and 68% fewer.
- Dense runs of Han and other short searches take up to 11% more, and most patterns the same.

## Changes in 2.8.3

- `find_end_bytes` answers from the literals and the line breaks alone for patterns such as `^$`,
  `^.*;$` and `if .*return`. `hgrep` takes 74%, 36% and 14% fewer instructions for these three.
- Alternations of two to eight literals of different lengths (`to|the`, `foo|bar|TODO`) are matched
  without an automaton, as longer ones were.

## Changes in 2.8.0

`find_end_bytes` answers where a match is without finding its start or full length. `is_match`
stops at the first proof of a match too. The rest of the package is unchanged.

## Changes in 2.7.0

- Both engines let you share a compiled `Regex` or `ByteRegex` across units. Wrap it in
  `shared.new` and give each worker a `shared.share` of it. Each worker makes its own
  `Cache` or, for `backtrack`, its own `Scratch`.

## Changes in 2.6.1

- `backtrack` compares up to eight characters in one step where ASCII letters among them may have
  either case (`(?i)return\s+val`), and a repeat before a class it shares no character with gives
  nothing back (`\s+[vV]`). Such patterns take fewer steps.

## Changes in 2.6.0

- `new_bytes(pattern, options, charset)` compiles a POSIX pattern of bytes for `Ascii` (`LC_ALL=C`),
  `Latin1` (ISO-8859-1) or `Utf8`, and `byte_find` searches with it. `backtrack.new_bytes` does the
  same for `Pcre`, `Basic` and `Extended`. See [Patterns of bytes](#patterns-of-bytes).
- With `ignore_case`, a POSIX range that begins between `A` and `Z` no longer holds every small letter:
  `[Z-~]` matches `z` and not `m`, as in the C library.

## Changes in 2.5.3

- `backtrack` searches look 128 bytes at a time for the two rarest of the first bytes a match can
  have, letters of either case and classes included, and for text that every match holds
  (`(foo|bar)_\w+`, `(?i)\blist\b`, `if .* else`).
- A repeat of an alternation of single characters (`(a|b)+c`) runs as a repeat of their class. It
  takes fewer steps and no memory for each of them.
- A look-around for a literal of up to eight bytes is one step.
- `\w` takes less time to compile.

## Changes in 2.5.2

- `backtrack` searches take less time for a pattern that is a literal with word, line or look-behind
  conditions (`\bfoo\b`, `(?<=a)b`) and for one greedy run (`\w+`), in as many steps.
- A search for a repeated group (`(\w+) \1`, `(.)\1`) passes over places where the copy cannot
  begin as the group does. It takes fewer steps too.

## Changes in 2.5.1

- A `Pcre` search without references asks its linear-time pattern where to go on as
  soon as a start that failed took many steps, not only after four such starts.

## Changes in 2.5.0

- `backtrack.steps_left` says how many of its steps the last search did not take, so one budget can
  cover many searches.
- `backtrack` searches pass over places that cannot begin a match much faster, by a literal at a
  bounded distance from the start (`\w.st`, `(?<=a)b`), by the byte that must follow a leading run
  (`(\w+) \1`), or by line starts. They take fewer steps too.

## Changes in 2.4.3

- A `backtrack` search is a cancellation point every 65,536 steps or so, so cancelling its task stops
  it soon. Before, it went on until its steps ran out.
- Where a pattern without look-around and atomic groups ends in a literal, as `(.*)(.*)\2\1x` does, a
  greedy repeat stops at the last place that literal stands. Such searches take far fewer steps.

## Changes in 2.4.2

Two answers beside a byte that is not UTF-8 are now those of the engines they stand for:

- In POSIX syntax, `\b`, `\B`, `\<` and `\>` take the byte for the Latin-1 character with its value,
  as glibc does.
- In `Pcre` syntax, no match starts before a stray continuation byte (`\x80` to `\xbf`) unless the
  search starts there, and `\B` does not match between two stray bytes, as in PCRE2's JIT.

## Changes in 2.4.1

A `backtrack` search in `Pcre` syntax skips text where no match can begin, using the linear-time
engine, unless the pattern has a back-reference. The matches are the same, and some searches that
ended with `StepLimit` now find their answer.

## Changes in 2.4.0

`capture_search` and `resume_captures` run one capture search over bytes in pieces, so a caller
can stop between them. The rest of the package is unchanged.

## Changes in 2.3.0

The new module `backtrack` matches what a linear-time engine cannot: look-around,
back-references, atomic groups and possessive repeats. The rest of the package is unchanged.

## Changes in 2.2.0

`find_bytes` accepts a start inside a character, where it failed with `Bounds`, and answers
there as the crate's `regex::bytes` does. For the same reason `(?-u:\B)` can now match inside
a character, and `\B` no longer matches beside a byte that is not UTF-8.

## Changes from 1.x

2.0.0 changes these public names:

- `cache(re, budget)` is now `cache(re)`, which sizes the cache from the pattern, and
  `cache_with_budget(re, budget)` for a caller-chosen size.
- `cache_bytes(re, budget)` is now `cache_bytes(re)` and
  `cache_bytes_with_budget(re, budget)` in the same way.
- New constants: `SIZE_LIMIT` (10,485,760, the bound behind `TooBig`),
  `DEFAULT_CACHE_BUDGET` (262,144, the most `cache(re)` takes) and `MIN_DFA_STATES` (16,
  the fewest automaton states any cache holds).

The smallest cache now holds 16 states per direction (it held 8), so cache byte sizes
differ from 1.x for every budget. Patterns that 1.x refused with `UnicodePropertyNotFound`,
such as `\pL`, `\p{Greek}` and `\p{Alphabetic}`, now compile.

## Searching

```hirsel
let re = regex.new("(?<key>\\p{L}+)=(?<value>[0-9]+)")?
let mut cache = regex.cache(re)
let mut groups = regex.groups(re)
let mut cursor = regex.cursor(0)
while regex.next_captures(re, mut cache, text, mut cursor, mut groups) {
    if let Some(m) = regex.group(groups, 2) {
        let value = string.slice(text, m.start, m.end)
        // ...
    }
}
```

Compile a pattern with `new`. It returns `Error(Syntax(e))` with the byte offset and kind
of the first syntax error, or `Error(TooBig(10485760))` when the compiled program would
exceed the size limit. A compiled pattern never changes. It is `shareable + cross`, so tasks in
different units can search with one pattern.

Each search borrows a mutable `Cache` made for that regex by `cache(re)`, or by
`cache_with_budget(re, budget)` when the caller chooses its size. Use
`is_match` and `find` for one search from an offset, `captures` with a `Groups` for capture
spans, `cursor` with `next` or `next_captures` to iterate, and `count` for the number of
non-overlapping matches. Searches need no byte admission after the cache and groups are
made. Passing a cache or groups made for another regex fails with `Fail`.

`replace(re, mut cache, text, replacement)` replaces all matches in cursor order. Use `$0`
for the entire match, `$1` for a numbered capture, `$name` for a named capture, and `$$`
for a literal dollar sign. Unbraced references consume the longest run of ASCII letters,
digits and underscores; use braces to end a reference or to name a Unicode group. An
unknown or unmatched capture contributes an empty string. `split(re, mut cache, text)`
returns the owned pieces between matches, including empty pieces at the ends and between
adjacent matches. Both allocate their output under the current byte limit and can raise
`Capacity`.

Use `replace_into(re, mut cache, text, replacement, mut out)` to overwrite an existing
string and reuse its capacity. It applies the same match and capture rules as `replace`.

`resume_captures` does the work of `captures` a bounded number of units at a time. It reads
`Bytes`, and the budgets change neither the answer nor the total in `spent`:

```hirsel
let mut search = regex.capture_search(0)
let mut spent: u64 = 0
let mut more = true
while more {
    match regex.resume_captures(re, mut cache, data, mut search, mut groups, 2048, mut spent) {
        Found => {
            // Read groups here.
            more = false
        },
        NotFound => {
            more = false
        },
        Paused => {
            // Do other work, or give up.
        },
    }
}
```

Give a paused search its own cache: it fails with `Fail` when another search used the cache in
between, and so does a search resumed after its end. Read `groups` only after `Found`.

`unicode_property_message(pattern, error)` names an unsupported Unicode property in a
syntax error. Pass the pattern that produced the error.

## POSIX patterns and bytes

`new_with(pattern, options)` compiles the pattern languages of `grep` and `grep -E`:

```hirsel
let options = regex.Options(
    syntax: Extended,
    longest: true,
    ignore_case: false,
    newline: true,
)
let re = regex.new_with("^(feat|fix)[[:space:]]*:", options)?
let mut cache = regex.cache(re)
let hit = regex.find_bytes(re, mut cache, line, 0)
```

`Basic` is the other POSIX syntax and `Perl` the one `new` reads. `longest` picks the longest
of the leftmost matches, as POSIX asks. `newline` lets `^` and `$` match at every line. The
options work with every search. Back-references and collating elements of several characters
are refused by name; the `backtrack` module matches the first.

`find_bytes` searches bytes that need not be UTF-8, at the cost of `find`, with the answers
of the crate's `regex::bytes`. A byte that belongs to no scalar matches nothing. The start is
any offset up to the length, and an empty match may stand at any offset, inside a character
too: to step past one, search again from the next byte, or from the next character if your
caller must not split them.

`captures_bytes(re, mut cache, line, at, mut groups)` gives the groups of that same match.
The spans index the original bytes, even after a stray byte. A miss clears every group.

`find_end_bytes` is for a caller that wants the line of a match, as `grep` does. It stops as
soon as it knows of a match and returns where that one ends, on the line of the match that
`find_bytes` gives if the pattern matches no line feed.

### Patterns of bytes

Under `LC_ALL=C` or in an ISO-8859-1 locale, `grep` takes one byte for one character. `new_bytes`
compiles a pattern for such a text, or a pattern that is not UTF-8 itself:

```hirsel
let re = regex.new_bytes(b"caf[\xE8\xE9]", options, Latin1)?
let mut cache = regex.byte_cache(re)
let hit = regex.byte_find(re, mut cache, line, 0)
```

- **`Ascii`**: letters, digits and the other classes are those of ASCII, and only ASCII letters have
  two cases. `.`, `[^a]` and ranges take every byte.
- **`Latin1`**: as `Ascii`, with the letters, cases, punctuation and controls of ISO-8859-1.
- **`Utf8`**: a character is a scalar, as in `new_with`. A stray byte in the pattern matches that
  byte, inside a character too.

The result is a `ByteRegex`, which only the `byte_` functions take: its matches can end inside a
character, so none of them can cut a `String`. For patterns in the crate's syntax, use `new`.

## Look-around and back-references

`regex.backtrack` tries one way after another, as PCRE2 does, so a pattern can take
exponential time. Every search therefore has a step limit and a fixed amount of memory:

```hirsel
let options = regex.backtrack.Options(syntax: Pcre, ignore_case: false, newline: true)
let re = regex.backtrack.new("(?<!un)(\\w+) \\1(?=\\W)", options)?
let mut scratch = regex.backtrack.scratch(re, regex.backtrack.DEFAULT_BYTES)
match regex.backtrack.find(re, mut scratch, line, 0, regex.backtrack.DEFAULT_STEPS) {
    Found(m) => use(m, regex.backtrack.group(scratch, 1)),
    NotFound => {},
    StepLimit | MemoryLimit => give_up(),
}
```

- **`Pcre`** gives PCRE2's first match in UTF mode with Unicode properties. Recursion,
  conditionals and verbs are refused as `Unsupported`.
- **`Basic`** and **`Extended`** give the longest of the leftmost matches, with `\1` to `\9`.
- **Limits.** `StepLimit` and `MemoryLimit` mean that the answer is not known, never that there
  is no match. Start with `DEFAULT_STEPS` (10,000,000) and `DEFAULT_BYTES` (16 MiB). A search
  that used all those steps took 0.04 to 0.6 seconds for 14 catastrophic patterns, on one core
  of a busy EPYC 7401P from 2017. In that much memory `(a|b)*c` can cross about 150 KB of text.
- **`Scratch`** holds all the memory of a search. Make one for each task and reuse it.

For a POSIX pattern without back-references, prefer `new_with`: it gives the same matches,
faster, and always finishes. `new` reads the crate's syntax, which gives some PCRE2 patterns
another meaning: in `a++b` the repeat is not possessive there.
[SPEC.md](SPEC.md) has the full contract (RE-9).

## Limits to know

Outside `backtrack`, one search takes time linear in the text for any pattern, and so does a whole pass over it:
`count`, `replace`, `split`, or a cursor stepped by `next` to the end. That holds even when a
pattern keeps looking far past each match, as `a+z|a` does on a run of `a`, where the Rust
crate, RE2 and Go take quadratic time. The factor grows with the square of the pattern's
size, so limit steps or pattern length when the pattern comes from someone you do not trust.
Use one cursor for one regex and one text, and one cache for each cursor that is still walking.

[SPEC.md](SPEC.md) lists where POSIX patterns differ from the GNU C library's answers, and
which Perl constructs are refused or mean something else (RE-2).

## Charges and steps

`cache_bytes(re)` and `cache_bytes_with_budget(re, budget)` are the exact size of a
cache, so a caller can admit it ahead.
Compilation scratch is charged to the caller's limit and refuses with `Capacity`. Every
call and loop inside the package takes a step, and a warm cache saves steps. See
[SPEC.md](SPEC.md) for the full contract, rules RE-1 to RE-9.

## Example

[The log parser](examples/log_parser.hirsel) counts log matches for request categories
and flags sensitive query parameters without printing their values. From
the repository root:

```sh
hirsel build examples --frozen --package-store vendor --grant Stdout -o log-parser
./log-parser
```

## Laws

`corpus.hirsel` is generated by [`tools/regex_oracle.rs`](tools/README.md) from the
pinned Rust `regex` crate: syntax verdicts, searches over the crate's own test data and
explicit rows compared across `is_match`, `find`, `captures`, both iterators and `count`,
group names, and six log-scanning counts, one per prefilter kind. `laws.hirsel` checks the hand-derived cache
layouts, charges, refusals, step bounds, failure causes and size limits of SPEC.md, and
that the Unicode classes from `hirsel.ai/unicode` agree with `std.char` on every scalar.
[`tools/diff_fuzz.rs`](tools/README.md) compares the package with the crate on random
patterns and haystacks, and `find_bytes` with `regex::bytes` from every offset of random
bytes. `posix_cases.hirsel` holds the GNU C library's answers for POSIX
patterns and `git grep`'s for patterns of bytes, and [`tools/posix`](tools/README.md) compares random ones.
`pcre_cases.hirsel` holds `pcre2test`'s answers for `backtrack`, and [`tools/pcre`](tools/README.md)
compares random patterns with look-around, references and nested groups.
[`bench/`](bench/README.md) times eight workloads.

## License

MIT. The syntax, semantics and conformance corpus follow Rust's `regex` crate (MIT), and
`hirsel.ai/unicode` supplies the Unicode Character Database tables. See
[NOTICES.md](NOTICES.md).
