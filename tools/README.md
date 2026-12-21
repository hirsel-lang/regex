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
