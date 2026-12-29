# Third-party notices

The original Hirsel source in `hirsel.ai/regex` is licensed under the MIT license.
The package files `syntax.hirsel`, `hir.hirsel`, and `regex.hirsel` port and change algorithms and tables from
[`rust-lang/regex`](https://github.com/rust-lang/regex) (`fde4946d4a3cb367338a21493ec91ec7106a12b4`, MIT).
All other rows below cover test-only fixtures outside the published package.

| Component | Use | Where | Source | License |
|---|---|---|---|---|
| Rust `regex` and `regex-syntax` crates | Pattern syntax, matching semantics, property-name resolution order, literal prefilter ranking and the conformance oracle | `syntax.hirsel`, `hir.hirsel`, `regex.hirsel`, `corpus.hirsel`, `tools/regex_oracle.rs`, `tools/diff_fuzz.rs` | rust-lang/regex `fde4946d4a3cb367338a21493ec91ec7106a12b4` | MIT (Rust regex) |
| Rust `regex` test data | Pattern and haystack inputs of the search corpus (expected spans come from running the crate) | `corpus.hirsel` | rust-lang/regex `fde4946d4a3cb367338a21493ec91ec7106a12b4` `testdata/` | MIT (Rust regex) |
| Rust `regex` test data | Every test row with its expected `matches`, searches and refusals | `upstream_testdata.hirsel`, `tools/README.md` | rust-lang/regex `fde4946d4a3cb367338a21493ec91ec7106a12b4` `testdata/` | MIT (Rust regex) |
| Rust `regex` tests | The rows of `tests/replace.rs` with their expected strings | `laws.hirsel` (`upstream_replace`) | rust-lang/regex `fde4946d4a3cb367338a21493ec91ec7106a12b4` `tests/` | MIT (Rust regex) |
| Test262 | The 200-deep nested group pattern and its expected groups from `S15.10.2.8_A3_T15` and `_T16` | `laws.hirsel` (`test262_two_hundred_nested_groups`) | tc39/test262 `3bdf15a6e251c469fea90cc613486b84272785a7` | BSD (Test262) |
| RE2 | The search log that RE2 generates, the exhaustive log run in CI, the global rows of its `Replace` test and the patterns its parser refuses | `re2_search.hirsel`, `go_testdata.hirsel`, `laws.hirsel` (`upstream_replace`), `tools/re2` | google/re2 `f8d59480c652c6ced3de7de5a54f43769c6feb1a` `re2/testing/`; logs from golang/go `203c30e5a71d9c7be4c271af79364a1120c6c541` `src/regexp/testdata/` | BSD-3-Clause (RE2) |
| Go `regexp` tests | The find-all table and refused patterns | `go_testdata.hirsel` | golang/go `203c30e5a71d9c7be4c271af79364a1120c6c541` `src/regexp/` | BSD-3-Clause (Go) |
| GNU C library, PCRE2 and Git | Answers recorded by running them (glibc 2.39, PCRE2 10.46, `git grep` 2.53.0) on patterns written for this package. No source or test text is copied. Tests only | `posix_cases.hirsel`, `pcre_cases.hirsel`, `tools/pcre/cases.txt` | [`tools/README.md`](tools/README.md) | None needed |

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

## BSD (Test262)

```text
Test262: ECMAScript Test Suite ("Software") is protected by copyright and is being 
made available under the  "BSD License", included below. This Software may be subject to third party rights (rights 
from parties other than Ecma International), including patent rights, and no licenses under such third party rights 
are granted under this license even if the third party concerned is a member of Ecma International.  SEE THE ECMA 
CODE OF CONDUCT IN PATENT MATTERS AVAILABLE AT https://www.ecma-international.org/ipr FOR 
INFORMATION REGARDING THE LICENSING OF PATENT CLAIMS THAT ARE REQUIRED TO IMPLEMENT ECMA INTERNATIONAL STANDARDS*.

Copyright (C) 2012 Ecma International
All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the 
following conditions are met:
1.   Redistributions of source code must retain the above copyright notice, this list of conditions and the following 
     disclaimer.
2.   Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the 
     following disclaimer in the documentation and/or other materials provided with the distribution.
3.   Neither the name of the authors nor Ecma International may be used to endorse or promote products derived from 
     this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE ECMA INTERNATIONAL "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT 
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT 
SHALL ECMA INTERNATIONAL BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES 
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS 
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING 
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH 
DAMAGE.

* Ecma International Standards hereafter means Ecma International Standards as well as Ecma Technical Reports
```

## BSD-3-Clause (Go)

```text
Copyright 2009 The Go Authors.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google LLC nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## BSD-3-Clause (RE2)

```text
Copyright (c) 2009 The RE2 Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```
