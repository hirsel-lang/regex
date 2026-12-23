//! Differential fuzzing of hirsel.ai/regex against Rust regex, pinned to
//! fde4946d4a3cb367338a21493ec91ec7106a12b4 with the oracle's features (see README.md).
//!
//! diff_fuzz HIRSEL OUT [CASES [SEED]]
//! diff_fuzz bytes [CASES [SEED]]
//!
//! Generates random patterns and mixed ASCII and UTF-8 haystacks from SEED until CASES of
//! the patterns compile (defaults 10000 and 1), and answers each one with the crate:
//! where a refused pattern fails, or for one that compiles
//! is_match, find, captures, find_iter, captures_iter, count, replace_all and split. It
//! writes OUT as a copy of the package whose tests are those answers, runs
//! `HIRSEL test OUT`, and prints every case the package answers differently. It exits 0
//! only when every case agrees. Run it from the package root.
//!
//! With `bytes` it prints the answers of `regex::bytes` in the format posix_log.hirsel reads:
//! each pattern on four haystacks that need not be UTF-8, with find_at from every offset.

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, ExitCode};

const CHUNK: usize = 50;

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

const ATOMS: &[&str] = &[
    "a", "b", "x", "é", "ß", "k", "σ", "字", "🐑", " ", ".", r"\d", r"\s", r"\w", r"\D", r"\W",
    r"\S", r"\p{Lu}", r"\p{Ll}", r"\p{Han}", r"\p{Greek}", r"\p{White_Space}", r"\p{L}",
    r"\P{L}", r"\p{Cyrillic}", r"\pN", "[a-c]", "[^a-c]", "[é-ü]", r"[\w&&[^\d]]",
    r"[\p{Greek}a]", "[[:alpha:]]", r"\x{3C3}", r"\.", "(?:)",
];
const ASSERTS: &[&str] = &[
    "^", "$", r"\A", r"\z", r"\b", r"\B", r"\b{start}", r"\b{end}", r"(?-u:\b)", r"\<", r"\>",
    r"(?-u:\B)", r"\b{start-half}", r"\b{end-half}", r"(?-u:\b{start-half})", r"(?-u:\b{end-half})",
];
const REPEATS: &[&str] = &[
    "*", "+", "?", "*?", "+?", "??", "{2}", "{1,3}", "{0,2}", "{2,}", "{1,2}?",
];
const FLAGS: &[&str] = &["(?i)", "(?m)", "(?s)", "(?U)", "(?i-u)", "(?im)", "(?x)"];
const SCALARS: &[&str] = &[
    "a", "b", "c", "x", "A", "B", "Z", "0", "7", " ", "\n", "\r", "_", "-", ".", "é", "É", "ß",
    "\u{212A}", "k", "K", "Σ", "σ", "ς", "α", "Ж", "ж", "字", "漢", "か", "🐑", "\u{a0}", "١",
];
const REPLACEMENTS: &[&str] = &["[$0]", "<$1>", "${1}x$$", "-", "$2$1", "${name}", ""];

fn atom(r: &mut Rng, depth: u32) -> String {
    match r.below(if depth >= 3 { 3 } else { 7 }) {
        0 | 1 => r.pick(ATOMS).to_owned(),
        2 => r.pick(ASSERTS).to_owned(),
        3 => format!("({})", alternation(r, depth + 1)),
        4 => format!("(?:{})", alternation(r, depth + 1)),
        5 => {
            // The first named group is `name`, which REPLACEMENTS refers to; the rest are
            // numbered so no two collide.
            let n = NAMED.with(|c| c.replace(c.get() + 1));
            let name = if n == 0 { "name".to_owned() } else { format!("n{n}") };
            format!("(?<{name}>{})", alternation(r, depth + 1))
        }
        _ => format!("{}{})", r.pick(FLAGS).replace(')', ":"), alternation(r, depth + 1)),
    }
}

fn sequence(r: &mut Rng, depth: u32) -> String {
    let mut out = String::new();
    for _ in 0..1 + r.below(4) {
        out.push_str(&atom(r, depth));
        if r.below(3) == 0 {
            out.push_str(r.pick(REPEATS));
        }
    }
    out
}

fn alternation(r: &mut Rng, depth: u32) -> String {
    let mut out = sequence(r, depth);
    while r.below(4) == 0 {
        out.push('|');
        out.push_str(&sequence(r, depth));
    }
    out
}

thread_local! {
    static NAMED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn pattern(r: &mut Rng) -> String {
    NAMED.with(|c| c.set(0));
    let flags = if r.below(4) == 0 { r.pick(FLAGS) } else { "" };
    format!("{flags}{}", alternation(r, 0))
}

fn haystack(r: &mut Rng) -> String {
    (0..r.below(25)).map(|_| r.pick(SCALARS)).collect()
}

// Lone continuation bytes, bytes that start no scalar, truncated scalars, an overlong form and
// a surrogate.
const BROKEN: &[&[u8]] = &[
    b"\x80", b"\xA9", b"\xBF", b"\xFF", b"\xC3", b"\xE5\xAD", b"\xF0\x9F\x90", b"\xC0\x80", b"\xED\xA0\x80",
];

fn raw_haystack(r: &mut Rng) -> Vec<u8> {
    let mut out = Vec::new();
    for _ in 0..r.below(12) {
        if r.below(3) == 0 {
            out.extend_from_slice(BROKEN[r.below(BROKEN.len())]);
        } else {
            out.extend_from_slice(r.pick(SCALARS).as_bytes());
        }
    }
    out
}

fn escaped(text: &[u8]) -> String {
    let mut out = String::new();
    for &b in text {
        if b.is_ascii_graphic() && b != b'%' {
            out.push(b as char);
        } else {
            write!(out, "%{b:02x}").unwrap();
        }
    }
    out
}

// Whether p has a word assertion outside (?-u:..).
fn unicode_word(p: &str) -> bool {
    let mut rest = p.to_owned();
    for ascii in ASSERTS.iter().filter(|a| a.starts_with("(?-u:")) {
        rest = rest.replace(ascii, "");
    }
    [r"\b", r"\B", r"\<", r"\>"].iter().any(|a| rest.contains(a))
}

// Whether a stray continuation byte follows a whole scalar. The crate's word assertions then
// read that scalar as the one that ends after the stray byte; the package reads no scalar.
fn trails(text: &[u8]) -> bool {
    text.utf8_chunks().any(|chunk| {
        !chunk.valid().is_empty() && chunk.invalid().first().is_some_and(|b| b & 0xC0 == 0x80)
    })
}

// Prints cases patterns that both of the crate's types accept.
fn byte_answers(cases: usize, mut rng: Rng) {
    let mut left = cases;
    while left > 0 {
        let p = pattern(&mut rng);
        if regex::Regex::new(&p).is_err() {
            continue;
        }
        let re = regex::bytes::Regex::new(&p).unwrap();
        let mut row = format!("P\t{}", escaped(p.as_bytes()));
        let word = unicode_word(&p);
        for _ in 0..4 {
            let mut text = raw_haystack(&mut rng);
            while word && trails(&text) {
                text = raw_haystack(&mut rng);
            }
            let spans: Vec<String> = (0..=text.len())
                .map(|at| match re.find_at(&text, at) {
                    Some(m) => format!("{}-{}", m.start(), m.end()),
                    None => "-".to_owned(),
                })
                .collect();
            write!(row, "\t{}\t{}", escaped(&text), spans.join(" ")).unwrap();
        }
        println!("{row}");
        left -= 1;
    }
}

fn literal(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => write!(out, "\\u{{{:x}}}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn span(found: Option<regex::Match<'_>>, out: &mut String) {
    match found {
        Some(m) => write!(out, "{},{};", m.start(), m.end()).unwrap(),
        None => out.push_str("-;"),
    }
}

fn groups(re: &regex::Regex, found: Option<&regex::Captures<'_>>, out: &mut String) {
    for i in 0..re.captures_len() {
        span(found.and_then(|m| m.get(i)), out);
    }
}

// The crate's answers in the order observe() in the generated laws writes them.
fn answers(re: &regex::Regex, text: &str, at: usize, replacement: &str) -> String {
    let mut out = String::from(if re.is_match_at(text, at) { "y" } else { "n" });
    span(re.find_at(text, at), &mut out);
    groups(re, re.captures_at(text, at).as_ref(), &mut out);
    out.push('|');
    for m in re.find_iter(text) {
        span(Some(m), &mut out);
    }
    out.push('|');
    for g in re.captures_iter(text) {
        groups(re, Some(&g), &mut out);
    }
    write!(out, "|{}|", re.find_iter(text).count()).unwrap();
    out.push_str(&re.replace_all(text, replacement));
    out.push('|');
    for piece in re.split(text) {
        write!(out, "{}:{piece};", piece.len()).unwrap();
    }
    out
}

const OBSERVE: &str = r#"
fn push_u64(mut out: String, n: u64) {
    string.push(mut out, "\(n)")
}
fn show_span(mut out: String, found: Option[Match]) -> Result[(), Capacity] {
    match found {
        Some(m) => {
            push_u64(mut out, m.start)
            string.push(mut out, ",")
            push_u64(mut out, m.end)
            string.push(mut out, ";")
        },
        None => { string.push(mut out, "-;") },
    }
    Ok(())
}

fn show_groups(mut out: String, g: Groups, n: u64) -> Result[(), Capacity] {
    for i in 0u64 .. n {
        show_span(mut out, group(g, i))?
    }
    Ok(())
}

fn observe(re: Regex, mut c: Cache, s: String, at: u64, replacement: String, mut out: String) -> Result[(), Capacity] {
    let mut g = groups(re)
    string.push(mut out, if is_match(re, mut c, s, at) { "y" } else { "n" })
    let m = find(re, mut c, s, at)
    show_span(mut out, m)?
    captures(re, mut c, s, at, mut g)
    show_groups(mut out, g, group_len(re))?
    string.push(mut out, "|")
    let mut k = cursor(0)
    loop {
        match next(re, mut c, s, mut k) {
            Some(found) => { show_span(mut out, Some(found))? },
            None => { break },
        }
    }
    string.push(mut out, "|")
    k = cursor(0)
    while next_captures(re, mut c, s, mut k, mut g) {
        show_groups(mut out, g, group_len(re))?
    }
    string.push(mut out, "|")
    push_u64(mut out, count(re, mut c, s))
    string.push(mut out, "|")
    string.push(mut out, replace(re, mut c, s, replacement))
    string.push(mut out, "|")
    for piece in split(re, mut c, s) {
        push_u64(mut out, string.byte_len(piece))
        string.push(mut out, ":")
        string.push(mut out, piece)
        string.push(mut out, ";")
    }
    Ok(())
}

// Answers one case with the default cache and with the smallest one, and returns what
// differs from the crate's answer, or an empty string.
fn differs(p: String, s: String, at: u64, replacement: String, expected: String) -> Result[String, Capacity] {
    let mut report = string.new()
    match new(p) {
        Ok(re) => {
            let mut small = cache_with_budget(re, 0)
            let mut sized = cache(re)
            let mut a = string.new()
            observe(re, mut sized, s, at, replacement, mut a)?
            let mut b = string.new()
            observe(re, mut small, s, at, replacement, mut b)?
            if a != expected || b != expected {
                string.push(mut report, "\npattern ")
                string.push(mut report, p)
                string.push(mut report, "\n  haystack ")
                string.push(mut report, s)
                string.push(mut report, "\n  at ")
                push_u64(mut report, at)
                string.push(mut report, "\n  crate    ")
                string.push(mut report, expected)
                string.push(mut report, "\n  cache    ")
                string.push(mut report, a)
                string.push(mut report, "\n  minimum  ")
                string.push(mut report, b)
            }
        },
        Error(Syntax(e)) => {
            let mut seen = string.from("E")
            push_u64(mut seen, e.at)
            if seen != expected {
                string.push(mut report, "\npattern ")
                string.push(mut report, p)
                string.push(mut report, "\n  crate    ")
                string.push(mut report, expected)
                string.push(mut report, "\n  package  ")
                string.push(mut report, seen)
            }
        },
        Error(TooBig(_)) => {
            string.push(mut report, "\npattern ")
            string.push(mut report, p)
            string.push(mut report, "\n  package  TooBig")
        },
    }
    Ok(report)
}

fn check(mut report: String, p: String, s: String, at: u64, replacement: String, expected: String) {
    match differs(p, s, at, replacement, expected) {
        Ok(found) => { string.push(mut report, found) },
        Error(_) => {
            string.push(mut report, "\nCapacity on ")
            string.push(mut report, p)
        },
    }
}

fn finish(take report: String) -> Result[(), String] {
    if string.byte_len(report) == 0 { Ok(()) } else { Error(report) }
}
"#;

fn syntax_error_at(pattern: &str) -> Option<usize> {
    use regex_syntax::{ast, hir};
    let parsed = match ast::parse::Parser::new().parse(pattern) {
        Ok(parsed) => parsed,
        Err(err) => return Some(err.span().start.offset),
    };
    hir::translate::Translator::new()
        .translate(pattern, &parsed)
        .err()
        .map(|err| err.span().start.offset)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "bytes") {
        let number = |i: usize, or: u64| args.get(i).map_or(or, |n| n.parse().unwrap());
        byte_answers(number(1, 10000) as usize, Rng(number(2, 1)));
        return ExitCode::SUCCESS;
    }
    let (hirsel, out) = match args.as_slice() {
        [hirsel, out, ..] => (Path::new(hirsel), Path::new(out)),
        _ => {
            eprintln!("usage: diff_fuzz HIRSEL OUT [CASES [SEED]]");
            return ExitCode::FAILURE;
        }
    };
    let cases: usize = args.get(2).map_or(10000, |n| n.parse().unwrap());
    let mut rng = Rng(args.get(3).map_or(1, |n| n.parse().unwrap()));

    let mut rows = Vec::new();
    let mut refused = 0;
    while rows.len() - refused < cases {
        let p = pattern(&mut rng);
        let s = haystack(&mut rng);
        let mut points: Vec<_> = s.char_indices().map(|(i, _)| i).collect();
        points.push(s.len());
        let at = if rng.below(3) == 0 { points[rng.below(points.len())] } else { 0 };
        let replacement = rng.pick(REPLACEMENTS);
        let expected = match syntax_error_at(&p) {
            Some(at) => {
                refused += 1;
                format!("E{at}")
            }
            None => match regex::Regex::new(&p) {
                Ok(re) => answers(&re, &s, at, replacement),
                Err(_) => continue,
            },
        };
        rows.push(format!(
            "({}, {}, {at}, {}, {})",
            literal(&p),
            literal(&s),
            literal(replacement),
            literal(&expected)
        ));
    }

    let manifest = std::fs::read_to_string("hirsel.hdata").unwrap();
    let sources_at = manifest.find("    sources:").unwrap();
    let dependencies_at = manifest.find("    dependencies:").unwrap();
    let tests_at = manifest.find("    tests:").unwrap();
    let sources = &manifest[sources_at..dependencies_at];
    let dependencies = &manifest[dependencies_at..tests_at];
    std::fs::create_dir_all(out).unwrap();
    for line in sources.split('"').skip(1).step_by(4) {
        std::fs::copy(line, out.join(line)).unwrap();
    }
    std::fs::write(
        out.join("hirsel.hdata"),
        format!(
            "pkg_v1.Package(\n    name: \"local/fuzz\",\n    version: \"0.0.0\",\n    min_hirsel: \"0.5.0\",\n    charge: ChargeV1,\n{sources}{dependencies}    tests: Some(Tests(sources: [(\"fuzz.hirsel\", \"regex\")], root_limit: Some(67108864), grants: [], runs: [])),\n)\n"
        ),
    )
    .unwrap();
    let mut laws = String::from("// Generated by tools/diff_fuzz.rs.\n");
    laws.push_str(OBSERVE);
    for (i, chunk) in rows.chunks(CHUNK).enumerate() {
        write!(
            laws,
            "\n@test\nfn fuzz_{i}() -> Result[(), String] {{\n    let cases: Inline[(String, String, u64, String, String), {}] = [\n",
            chunk.len()
        )
        .unwrap();
        for row in chunk {
            writeln!(laws, "        {row},").unwrap();
        }
        laws.push_str("    ]\n    let mut report = string.new()\n");
        laws.push_str("    for (p, s, at, replacement, expected) in cases {\n");
        laws.push_str("        check(mut report, p, s, at, replacement, expected)\n    }\n");
        laws.push_str("    finish(take report)\n}\n");
    }
    std::fs::write(out.join("fuzz.hirsel"), laws).unwrap();

    let store = std::env::current_dir().unwrap().join("vendor");
    let locked = Command::new(hirsel)
        .current_dir(out)
        .args(["lock", "."])
        .arg("--package-store")
        .arg(&store)
        .status()
        .unwrap();
    assert!(locked.success(), "hirsel lock failed for the fuzz package");
    let status = Command::new(hirsel)
        .current_dir(out)
        .args(["test", ".", "--all", "--frozen", "--rerun", "--test-timeout", "600", "-j", "4"])
        .arg("--package-store")
        .arg(&store)
        .status()
        .unwrap();
    println!(
        "{cases} compiled cases and {refused} the crate refuses, in {} tests: {}",
        rows.len().div_ceil(CHUNK),
        if status.success() { "all agree" } else { "MISMATCHES above" }
    );
    if status.success() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
