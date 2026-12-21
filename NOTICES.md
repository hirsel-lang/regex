# Third-party notices

| Component | Use | Where | Source | License |
|---|---|---|---|---|
| Rust `regex` and `regex-syntax` crates | Pattern syntax, matching semantics, property-name resolution order, literal prefilter ranking and the conformance oracle | `syntax.hirsel`, `hir.hirsel`, `regex.hirsel`, `corpus.hirsel`, `tools/regex_oracle.rs`, `tools/diff_fuzz.rs` | rust-lang/regex `fde4946d4a3cb367338a21493ec91ec7106a12b4` | MIT (Rust regex) |
| Rust `regex` test data | Pattern and haystack inputs of the search corpus (expected spans come from running the crate) | `corpus.hirsel` | rust-lang/regex `fde4946d4a3cb367338a21493ec91ec7106a12b4` `testdata/` | MIT (Rust regex) |
| Rust `regex` test data | Every test row with its expected `matches`, searches and refusals | `upstream_testdata.hirsel`, `tools/README.md` | rust-lang/regex `fde4946d4a3cb367338a21493ec91ec7106a12b4` `testdata/` | MIT (Rust regex) |

The Rust `regex` crates are dual-licensed MIT or Apache-2.0; this package uses them under MIT.

## MIT (Rust regex)

Copyright (c) 2014 The Rust Project Developers

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.

The Unicode Character Database tables are supplied by the `hirsel.ai/unicode` dependency.

The code in `examples/log_parser.hirsel` includes portions copyright (c) 2026
Konstantin Makarchev, distributed under the [MIT license](LICENSE).
