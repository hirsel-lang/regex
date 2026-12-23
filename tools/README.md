# Tools

The oracle and differential fuzzer keep the package honest. None of them is part of the
package: `hirsel.hdata` lists only the `.hirsel` sources.

## regex_oracle.rs: the conformance corpus

`regex_oracle.rs` writes all of `corpus.hirsel` from the Rust `regex` crate at
`fde4946d4a3cb367338a21493ec91ec7106a12b4`: the syntax verdicts, the searches over the
crate's own `testdata/*.toml` and the explicit rows, group names and log counts. Every
expected value is the crate's answer. Run it after changing the pin or the generator, and
use `--check` to confirm the committed corpus is current.

```sh
git clone https://github.com/rust-lang/regex /tmp/ref-rust-regex
git -C /tmp/ref-rust-regex checkout fde4946d4a3cb367338a21493ec91ec7106a12b4
mkdir -p /tmp/regex-oracle/src && cp tools/regex_oracle.rs /tmp/regex-oracle/src/main.rs
cat > /tmp/regex-oracle/Cargo.toml <<'TOML'
[package]
name = "regex_oracle"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
regex = { path = "/tmp/ref-rust-regex", default-features = false, features = ["std", "perf", "unicode-case", "unicode-perl", "unicode-gencat", "unicode-script", "unicode-bool"] }
regex-syntax = { path = "/tmp/ref-rust-regex/regex-syntax", default-features = false, features = ["std", "unicode-case", "unicode-perl", "unicode-gencat", "unicode-script", "unicode-bool"] }

[workspace]
TOML
cargo build --release --manifest-path /tmp/regex-oracle/Cargo.toml
# From the package root; HIRSEL is the hirsel executable that formats the output.
/tmp/regex-oracle/target/release/regex_oracle --check "$(command -v hirsel)" /tmp/ref-rust-regex
/tmp/regex-oracle/target/release/regex_oracle --write "$(command -v hirsel)" /tmp/ref-rust-regex
```

The tool reads the checkout's `testdata/*.toml` with Python 3.11 or later.

## The upstream test data block

`upstream_testdata.hirsel` holds every `[[test]]` row of the crate's `testdata/**/*.toml`
at the pin above, including `fowler/` and `expensive.toml`. The expected spans are the
TOML `matches`, so no crate build is involved. `upstream.hirsel` checks each searched row
with `cursor`, `next_captures` and `find` at cache budgets 1048576 and 0. Rows with
`utf8 = false`, whose haystacks may be bytes and whose empty matches may stand inside a
scalar, go through `find_bytes`, stepped as the crate's iterator steps. It also checks that
each refused row fails `new`, and that every row is searched, refused or skipped:
1207 rows, 923 searched as text, 91 searched as bytes, 50 refused and 143 skipped.

| Skip reason | Rows | Why the package cannot run the row |
|---|---|---|
| `SetPatterns` | 59 | A pattern set; the package has no set API. |
| `MatchKindAll` | 32 | `match-kind = "all"`; the package is leftmost-first only. |
| `EndBound` | 14 | The search window ends before the haystack; a cursor sets only the start. |
| `LineTerminator` | 11 | A custom line terminator; the package has `\n` and `(?R)` only. |
| `SearchEarliest` | 9 | Earliest search, which the package does not offer. |
| `RegexLiteSemantics` | 9 | `regex-lite.toml` states regex-lite's answers (ASCII Perl classes), which differ from the crate's. |
| `SearchOverlapping` | 7 | Overlapping search, which the package does not offer. |
| `StartInsideScalar` | 2 | The start bound falls inside a scalar; `cursor(at)` needs a scalar boundary. |

The law `upstream_replace` in `laws.hirsel` runs `tests/replace.rs` at the same pin: 26 rows,
13 run and 13 excluded. It then runs the 11 global rows of RE2's `Replace` test.

| Excluded rows | Rows | Why the package cannot run the row |
|---|---|---|
| `first`, `impl_string*`, `impl_cow_str_*` | 7 | `replace` stops at the first of several matches; the package replaces all of them. |
| `replacen_*` | 2 | A replacement count, which the package does not offer. |
| `no_expand*` | 2 | `NoExpand`; a template always expands `$`. |
| `closure_*` | 2 | A closure replacement, which the package does not offer. |

The 50 refusals are the 5 rows with `compiles = false`, 25 `utf8 = false` rows whose pattern
can match bytes that are not UTF-8, and 20 rows the crate accepts but RE-2 refuses: `Emoji`, `Extended_Pictographic`, `Regional_Indicator`, and the
`Grapheme_Cluster_Break`, `Word_Break` and `Sentence_Break` values, which the TOML expects
from the crate's `unicode-segment` feature. Anchored rows keep their pattern and take
successive matches only while each starts where the last ended, or one byte later after
an empty match.

```sh
TESTDATA=/tmp/ref-rust-regex/testdata
python3 -I - "$TESTDATA" > upstream_testdata.hirsel <<'PY'
import re, sys, tomllib
from pathlib import Path

root = Path(sys.argv[1])
CRATE_ONLY = ('emoji', 'extendedpictographic', 'regionalindicator')
SEGMENT_KEYS = ('gcb', 'graphemeclusterbreak', 'wb', 'wordbreak', 'sb', 'sentencebreak')

def unescape(text):
    tokens = re.split(rb'(\\x[0-9a-fA-F]{2}|\\[rnt\\])', text.encode())
    special = {b'\\r': b'\r', b'\\n': b'\n', b'\\t': b'\t', b'\\\\': b'\\'}
    return b''.join(special.get(t, t) if not t.startswith(b'\\x') or len(t) != 4
                    else bytes([int(t[2:], 16)]) for t in tokens)

def lit(text):
    out = ['"']
    for c in text:
        if c == '"': out.append('\\"')
        elif c == '\\': out.append('\\\\')
        elif c == '\n': out.append('\\n')
        elif c == '\r': out.append('\\r')
        elif c == '\t': out.append('\\t')
        elif ord(c) < 0x20 or 0x7f <= ord(c) < 0xa0: out.append('\\u{%x}' % ord(c))
        else: out.append(c)
    return ''.join(out) + '"'

def crate_only(p):
    for rest in p.split('{')[1:]:
        name = ''.join(c for c in rest.split('}')[0] if c not in ' _-').lower()
        if name in CRATE_ONLY or name.split('=')[0] in SEGMENT_KEYS: return True
    return False

def beyond_utf8(row):
    p = row['regex'].replace('(?su:.)', '')
    ascii_mode = not row.get('unicode', True) or '-u' in p
    return ascii_mode and re.search(r'\.|\[\^|\\x[89A-Fa-f]', p) is not None

def bytes_lit(t):
    return 'b"' + ''.join(chr(c) if 0x20 <= c < 0x7f and c not in b'"\\' else '\\x%02x' % c for c in t) + '"'

def show(m):
    if isinstance(m, dict): raise ValueError('set match')
    if len(m) == 2 and all(isinstance(x, int) for x in m):
        return 0, '%d,%d' % tuple(m)
    return len(m), '/'.join('-' if not g else '%d,%d' % tuple(g) for g in m)

def classify(stem, row):
    p = row['regex']
    if stem == 'regex-lite': return 'RegexLiteSemantics'
    if not isinstance(p, str): return 'SetPatterns'
    if row.get('compiles', True) is False: return 'refuse'
    if crate_only(p): return 'refuse_spec'
    if row.get('match-kind', 'leftmost-first') != 'leftmost-first': return 'MatchKindAll'
    sk = row.get('search-kind', 'leftmost')
    if sk == 'earliest': return 'SearchEarliest'
    if sk == 'overlapping': return 'SearchOverlapping'
    if row.get('line-terminator', '\n') != '\n': return 'LineTerminator'
    t = unescape(row['haystack']) if row.get('unescape', False) else row['haystack'].encode()
    b = row.get('bounds', [0, len(t)])
    start, end = (b['start'], b['end']) if isinstance(b, dict) else b
    if end != len(t): return 'EndBound'
    if not row.get('utf8', True): return 'refuse_bytes' if beyond_utf8(row) else 'bytes'
    t.decode()
    if start < len(t) and t[start] & 0xc0 == 0x80: return 'StartInsideScalar'
    return 'search'

files = sorted(root.rglob('*.toml'))
inventory, searches, byte_searches, refusals, skips = [], [], [], [], []
for path in files:
    stem = str(path.relative_to(root).with_suffix(''))
    rows = tomllib.loads(path.read_text()).get('test', [])
    tally = {'search': 0, 'bytes': 0, 'refuse': 0, 'skip': 0}
    for row in rows:
        kind = classify(stem, row)
        if kind in ('search', 'bytes'):
            p = row['regex']
            t = unescape(row['haystack']) if row.get('unescape', False) else row['haystack'].encode()
            b = row.get('bounds', [0, len(t)])
            start = b['start'] if isinstance(b, dict) else b[0]
            p = ('(?i)' if row.get('case-insensitive', False) else '') + ('(?-u)' if not row.get('unicode', True) else '') + p
            shown = [show(m) for m in row['matches']]
            groups = max([g for g, _ in shown], default=0)
            limit = row.get('match-limit', 0)
            anchored = row.get('anchored', False)
            if kind == 'search':
                searches.append((stem, row['name'], p, t.decode(), start, anchored, limit, groups, ''.join(s + ';' for _, s in shown)))
            else:
                byte_searches.append((stem, row['name'], p, t, start, anchored, limit, ''.join(s.split('/')[0] + ';' for _, s in shown)))
            tally[kind] += 1
        elif kind.startswith('refuse'):
            p = ('(?-u)' if not row.get('unicode', True) else '') + row['regex']
            refusals.append((stem, row['name'], p, kind != 'refuse'))
            tally['refuse'] += 1
        else:
            skips.append((stem, row['name'], kind))
            tally['skip'] += 1
    inventory.append((stem, len(rows), tally['search'], tally['bytes'], tally['refuse'], tally['skip']))

o = []
w = o.append
w('// Generated from the pinned rust-lang/regex testdata/**/*.toml by the block in tools/README.md.')
w('// Expected spans are the TOML `matches`; every upstream row is searched, refused or skipped by reason.')
w('type UpstreamRow {\n    file: String,\n    name: String,\n    pattern: String,\n    haystack: String,\n    at: u64,\n    anchored: bool,\n    limit: u64,\n    groups: u64,\n    expected: String\n}\n')
w('type UpstreamByteRow {\n    file: String,\n    name: String,\n    pattern: String,\n    haystack: Bytes,\n    at: u64,\n    anchored: bool,\n    limit: u64,\n    expected: String\n}\n')
w('type UpstreamRefusal {\n    file: String,\n    name: String,\n    pattern: String,\n    hirsel_only: bool\n}\n')
w('type UpstreamSkipReason: key =\n    SetPatterns\n    | MatchKindAll\n    | SearchEarliest\n    | SearchOverlapping\n    | LineTerminator\n    | EndBound\n    | StartInsideScalar\n    | RegexLiteSemantics\n')
w('type UpstreamSkip {\n    file: String,\n    name: String,\n    reason: UpstreamSkipReason\n}\n')
w('type UpstreamFile {\n    file: String,\n    rows: u64,\n    searched: u64,\n    searched_bytes: u64,\n    refused: u64,\n    skipped: u64\n}\n')
w('fn upstream_files() -> List[UpstreamFile] {\n    let mut out: List[UpstreamFile] = list.new()')
for f, n, s, b, r, k in inventory:
    w('    list.push(mut out, UpstreamFile(file: %s, rows: %d, searched: %d, searched_bytes: %d, refused: %d, skipped: %d))' % (lit(f), n, s, b, r, k))
w('    out\n}\n')
CH = 48
chunks = [searches[i:i + CH] for i in range(0, len(searches), CH)]
for i, chunk in enumerate(chunks):
    w('fn upstream_rows_%d(mut out: List[UpstreamRow]) {' % i)
    for f, n, p, t, a, an, l, g, e in chunk:
        w('    list.push(mut out, UpstreamRow(file: %s, name: %s, pattern: %s, haystack: %s, at: %d, anchored: %s, limit: %d, groups: %d, expected: %s))' % (lit(f), lit(n), lit(p), lit(t), a, 'true' if an else 'false', l, g, lit(e)))
    w('}\n')
w('fn upstream_rows() -> List[UpstreamRow] {\n    let mut out: List[UpstreamRow] = list.new()')
for i in range(len(chunks)):
    w('    upstream_rows_%d(mut out)' % i)
w('    out\n}\n')
w('fn upstream_byte_rows() -> List[UpstreamByteRow] {\n    let mut out: List[UpstreamByteRow] = list.new()')
for f, n, p, t, a, an, l, e in byte_searches:
    w('    list.push(mut out, UpstreamByteRow(file: %s, name: %s, pattern: %s, haystack: %s, at: %d, anchored: %s, limit: %d, expected: %s))' % (lit(f), lit(n), lit(p), bytes_lit(t), a, 'true' if an else 'false', l, lit(e)))
w('    out\n}\n')
w('fn upstream_refusals() -> List[UpstreamRefusal] {\n    let mut out: List[UpstreamRefusal] = list.new()')
for f, n, p, h in refusals:
    w('    list.push(mut out, UpstreamRefusal(file: %s, name: %s, pattern: %s, hirsel_only: %s))' % (lit(f), lit(n), lit(p), 'true' if h else 'false'))
w('    out\n}\n')
w('fn upstream_skips() -> List[UpstreamSkip] {\n    let mut out: List[UpstreamSkip] = list.new()')
for f, n, r in skips:
    w('    list.push(mut out, UpstreamSkip(file: %s, name: %s, reason: %s))' % (lit(f), lit(n), r))
w('    out\n}')
sys.stdout.write('\n'.join(o) + '\n')
sys.stderr.write('files %d searched %d bytes %d refused %d skipped %d\n' % (len(inventory), len(searches), len(byte_searches), len(refusals), len(skips)))
for f in inventory: sys.stderr.write('%s\n' % (f,))
PY
hirsel fmt upstream_testdata.hirsel
```

## diff_fuzz.rs: differential fuzzing

`diff_fuzz.rs` generates random patterns (literals, classes, `\d`, `\s`, `\w`, `\p{..}`,
flags, assertions, repetitions, groups and alternations) and mixed ASCII and UTF-8
haystacks, answers each with the same crate build, and writes a copy of the package whose
tests hold those answers. Each case runs with `cache(re)` and with the smallest cache, and
compares whether the pattern compiles (and where it fails), `is_match`, `find`,
`captures`, both iterators, `count`, `replace` and `split`. Build it like the oracle, with
`diff_fuzz` for the name and `tools/diff_fuzz.rs` for `main.rs`, then from the package
root:

```sh
/tmp/diff-fuzz/target/release/diff_fuzz "$(command -v hirsel)" /dev/shm/regex-fuzz 10000 1
```

The arguments are the hirsel executable, a new directory for the generated package, how
many generated patterns must compile (refused ones are checked too, by error offset) and
the seed. It prints every case the package answers differently and
exits 0 only when all agree.

`diff_fuzz bytes CASES SEED` prints instead what `regex::bytes` finds from every offset of
haystacks with stray, truncated and overlong bytes, four for each pattern. Where a pattern has a Unicode word assertion, no stray continuation
byte follows a whole scalar, because the crate's answer there is the exception in SPEC.md
(RE-3). `tools/posix`
reads that log and compares `find_bytes` at both cache sizes. CI builds the tool with
`diff_fuzz.toml`, where `CRATE` stands for the checkout of the crate, and compares 20,000
patterns.

## RE2's logs

RE2 writes the answers of its own test suite to two logs, and Go keeps both in
`src/regexp/testdata` (golang/go `203c30e5a71d9c7be4c271af79364a1120c6c541`).
`re2_log.hirsel` reads the format and compares `captures`, `find` and `is_match` with all
four columns. `re2_search.hirsel` holds `re2-search.txt` for the package
tests. `tools/re2` reads the 64 MB exhaustive log, which CI downloads:

```sh
(cd tools/stage && hirsel run . --frozen -- .stage)
cd .stage && hirsel lock . --package-store ../vendor
hirsel build re2 --frozen --release --package-store ../vendor --set build.root_limit=1073741824 --grant Stdout --grant Stderr --grant LaunchReadOnlyDir=logs -o re2-check
./re2-check --hirsel-dir=logs /tmp/re2-logs -- re2-exhaustive.txt
```

| Difference | What the comparison does |
|---|---|
| `\C`, one byte | The package must refuse the pattern. |
| Octal escapes such as `\141` | The package must refuse the pattern. |
| RE2's `\d`, `\s`, `\w`, `\b` are ASCII | Rewritten as ASCII classes and `(?-u:\b)`. |
| `\p{^X}` and `\P{^X}` | Rewritten as `\P{X}` and `\p{X}`. |
| RE2's `\B` holds inside a scalar | Rows whose text is not ASCII are skipped, as Go skips them. |
| `(a){0}` | RE2 reports an unset group; the package removes it, as the crate does. |

This block, given the path of `re2-search.txt`, prints the lines of `search_log`:

```python
import sys
for line in open(sys.argv[1], encoding="utf-8"):
    line = line.rstrip("\n").replace("\\", "\\\\").replace('"', '\\"')
    print(f'        "{line}",')
```

`go_testdata.hirsel` holds 85 of the 94 rows of Go's `findTests`. Six rows search text that
is not UTF-8, one asks for no matches, and two escape `<` and `>`, which are word-boundary
escapes here. The verdict tests take every UTF-8 pattern of RE2's `badtests`,
`only_posix` and `error_tests` and of Go's `badRe`; Go's `\pL` row repeats 1,000 times
rather than 27,000, which is still past the size limit.

## posix: the C library's answers

`posix/glibc.c` prints the answers of `regcomp` and `regexec` in the `C.UTF-8` locale, for
cases it reads or for random ones. `posix_log.hirsel` reads its rows and compares
`find_bytes`, and `find` and `is_match` where the text is UTF-8. `posix_cases.hirsel` holds
chosen rows for the package tests, and `tools/posix` reads a file of any length:

```sh
gcc -O2 -D_GNU_SOURCE -o glibc tools/posix/glibc.c
mkdir -p /tmp/posix-logs && ./glibc random 2 50000 > /tmp/posix-logs/random.txt
(cd tools/stage && hirsel run . --frozen -- .stage)
cd .stage && hirsel lock . --package-store ../vendor
hirsel build posix --frozen --release --package-store ../vendor --set build.root_limit=1073741824 --grant Stdout --grant Stderr --grant LaunchReadOnlyDir=logs -o posix-check
./posix-check --hirsel-dir=logs /tmp/posix-logs -- random.txt
```

The random patterns leave out what SPEC.md lists as different (RE-2). One difference is too
rare to leave out: `a*\B`, about once in 800,000 patterns.

Patterns with back-references go to the `backtrack` module, and all other rows to both
engines. The random patterns leave out references beside alternatives or repeated groups,
where glibc misses matches. `pcre longest` covers those.

`byte_cases` in the same file holds what `git grep` finds with patterns of bytes, one row for each
pattern, options and locale. A row for a text comes from the first line this prints:

```sh
LC_ALL=C git grep --no-index -a -h -n --column -o -i -e PATTERN -- TEXT
```

The locale is `C`, `C.UTF-8` or an `en_US.ISO-8859-1` made by `localedef`. The set of a `=` row comes
from a text with every byte but NUL and newline on a line of its own.

## pcre: PCRE2's answers

`tools/pcre` writes random patterns in the format of `pcre2test` and compares the output with
the `backtrack` module. `pcre_log.hirsel` reads the output. The answers come from running
PCRE2 10.46 with its JIT; nothing here is taken from its source or tests. An older PCRE2 has no
look-behind of varying length.

```sh
# In .stage, after `hirsel lock`:
hirsel build pcre --frozen --release --package-store ../vendor --set build.root_limit=1073741824 --grant Stdout --grant Stderr --grant LaunchReadOnlyDir=logs -o pcre-check
mkdir -p /tmp/pcre-logs
./pcre-check --hirsel-dir=logs /tmp/pcre-logs -- random 1 6000 > /tmp/pcre-logs/random.in
pcre2test -q /tmp/pcre-logs/random.in /tmp/pcre-logs/random.txt
./pcre-check --hirsel-dir=logs /tmp/pcre-logs -- check random.txt
```

`random SEED COUNT` covers `Pcre`. `longest SEED COUNT` asks `pcre2test` whether each part of
a text matches as a whole, which gives the longest match that `Extended` must find. The last
line counts the searches that were `limited` or `skipped`; `pcre_log.hirsel` says which those are.

`pcre_cases.hirsel` holds the output for `tools/pcre/cases.txt`. After changing the cases,
replace the lines of its table with:

```sh
pcre2test -q tools/pcre/cases.txt | sed 's/[\\"]/\\&/g; s/.*/        "&",/'
```
