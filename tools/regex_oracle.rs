//! hirsel.ai/regex conformance oracle, pinned to Rust regex fde4946d4a3cb367338a21493ec91ec7106a12b4.
//! Build regex with std, perf, unicode-case, unicode-perl, unicode-gencat, unicode-script and
//! unicode-bool, and the same checkout's regex-syntax with those features less perf. Run from
//! the package root with --write HIRSEL CHECKOUT or --check HIRSEL CHECKOUT, where HIRSEL is
//! the hirsel executable and CHECKOUT the pinned regex checkout, whose testdata/*.toml rows
//! feed the search corpus. It writes all of corpus.hirsel. The Unicode tables come from the
//! UCD through tools/gen_ucd.py, never from this crate.

use regex_syntax::{ast, hir};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

fn ast_kind(kind: &ast::ErrorKind) -> String {
    match kind {
        ast::ErrorKind::FlagDuplicate { .. } => "FlagDuplicate".into(),
        ast::ErrorKind::FlagRepeatedNegation { .. } => "FlagRepeatedNegation".into(),
        ast::ErrorKind::GroupNameDuplicate { .. } => "GroupNameDuplicate".into(),
        ast::ErrorKind::NestLimitExceeded(_) => "NestLimitExceeded".into(),
        _ => format!("{kind:?}"),
    }
}

fn syntax(pattern: &str) -> Result<(), (usize, String)> {
    let parsed = ast::parse::Parser::new()
        .parse(pattern)
        .map_err(|err| (err.span().start.offset, ast_kind(err.kind())))?;
    hir::translate::Translator::new()
        .translate(pattern, &parsed)
        .map(|_| ())
        .map_err(|err| (err.span().start.offset, format!("{:?}", err.kind())))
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

fn corpus(checkout: &Path) -> String {
    let mut patterns = BTreeSet::new();
    for p in [
        "",
        "|",
        "a|",
        "|a",
        "a||b|",
        "ab|cd|ef",
        "a**",
        "a+?",
        "a{3}?",
        "a{0}",
        "a{2,}",
        "a{2,5}",
        "a{ 2 , 5 }",
        "a{5,2}",
        "a{,4}",
        "a{,}",
        "a{}",
        "a{",
        "a{3,",
        "a{4,5",
        "a{9x}",
        "a{4294967296}",
        "a{w",
        "{2}",
        "a{1x,",
        "(",
        ")",
        "((a|b)",
        "(?:a)",
        "(?i:K)",
        "(?R-m:^a$)",
        "(?-u)\\w",
        "(?i)(?-i)a",
        "(?im-s:a)",
        "(?x: # comment\n a b )",
        "(?x)[a-# see range\n]",
        "(?x)[a-# ] in comment\nb]",
        "(?x) [ a - z ]",
        "(?x) \\x { 7 F }",
        "(?x) \\x7 # comment\n F",
        "(?x) a{1 2}",
        "(?x) \\b{end- half}",
        "(?x) ( ?i:a)",
        "(?x)(? i:a)",
        "(?x)(?-x:a b)",
        "(?x) a* ?",
        "(?x) a{1} ?",
        "(?i-)",
        "(?ii:a)",
        "(?i-i:a)",
        "(?i-s-u:a)",
        "(?q:a)",
        "(?i",
        "(?",
        "(?)",
        "(?i)*",
        "(?=x)",
        "(?!x)",
        "(?<=x)",
        "(?<!x)",
        "(?P<x>a)(?<y>b)",
        "(?<é.2[3]>x)",
        "(?<1>x)",
        "(?<a!>x)",
        "(?<>)",
        "(?<",
        "(?<a",
        "(?<x>a)(?P<x>b)",
        "(a)\\1",
        "\\0",
        "\\8",
        "\\",
        "\\q",
        "\\☃",
        "\\%",
        "\\<\\>",
        "\\t\\n\\r\\f\\v\\a",
        "\\A\\z\\b\\B",
        "\\x",
        "\\x1",
        "\\xQ0",
        "\\x7f",
        "\\xFF",
        "\\x{10FFFF}",
        "\\x{}",
        "\\x{",
        "\\x{7Q}",
        "\\x{D800}",
        "\\x{110000}",
        "\\u00E9",
        "\\U0001F419",
        "\\UD8000000",
        "\\b{",
        "\\b{start}",
        "\\b{end}",
        "\\b{start-half}",
        "\\b{end-half}",
        "\\b{what}",
        "\\b{end1}",
        "\\b{2}",
        "\\b{,x}",
        "[",
        "[]",
        "[^",
        "[^]]",
        "[--]",
        "[z-a]",
        "[a-",
        "[a-]",
        "[a-\\d]",
        "[\\d-a]",
        "[\\b]",
        "[a-\\b]",
        "[a&&b]",
        "[a--b~~c&&d]",
        "[[a-z]--[aeiou]]",
        "[&&a]",
        "[a&&]",
        "[a---]",
        "[[:alpha:]]",
        "[[:^alpha:]]",
        "[[:loower:]]",
        "[[:abc]",
        "[[abc]",
        "[a&&[b]",
        "[\\p{Nd}--\\d]",
        "(?i:[^k])",
        "(?i:ss)",
        "(?i:K)",
        "(?-u:\\xFF)",
        "(?-u:.)",
        "(?-u:\\W)",
        "(?-u:\\D)",
        "(?-u:é)",
        "(?-u:[é])",
        "(?-u:[\\x00-\\xFF])",
        "(?-u:[^a])",
        "(?-u:[[:^alpha:]])",
        "(?-u:\\p{Nd})",
        "\\p{Nd}",
        "\\p{Decimal_Number}",
        "\\p{gc=Nd}",
        "\\p{isNd}",
        "\\p{digit}",
        "\\p{White_Space}",
        "\\p{wspace}",
        "\\p{space}",
        "\\P{Nd}",
        "\\p{gc!=Nd}",
        "\\pN",
        "\\pL",
        "\\p{^Nd}",
        "\\p{Nd!=x}",
        "\\p{Any}",
        "\\p{ASCII}",
        "\\p{Greek}",
        "\\p{sc=Greek}",
        "\\p{Nope}",
        "\\p{Nope=x}",
        "\\p{Alphabetic}",
        "\\p{age=3.0}",
        "\\p{wb=ALetter}",
        "\\p{XID_Start}",
        "\\p{sc=Nope}",
        "x\\p{gc=Nope}",
        "\\p{wb=Nope}",
        "\\p{gc=Any}",
        "\\p{cf}",
        "\\p{sc}",
        "\\p{lc}",
        "\\p{wspace=y}",
        "\\p{Lu}",
        "\\p{Cn}",
        "\\p{Assigned}",
        "\\P{L}",
        "\\p{Han}",
        "\\p{Latin}",
        "\\p{Script=Han}",
        "\\p{sc=Grek}",
        "\\p{ID_Continue}",
        "\\p{Alphabetic=No}",
        "\\p{is General_Category = Lowercase-Letter}",
        "[\\p{Greek}&&\\p{Ll}]",
        "\\p",
        "\\p\\",
        "\\p{a",
        "(?x)\\p{g c # split\n : N d}",
        "\\P{gc!=Nd}",
        "(a)|b(?<gone>c){0}",
        "(?<gone>a){0}(?<live>a)",
        "(?P<x>^a)|(?P<y>a)",
        "a.@Z",
        "b|ab",
        "(?m)^x",
        "\\B.*",
        "[A-Z]{2,}",
        "\\d+\\.\\d+\\.\\d+\\.35",
        "\\{\\{(.*?)\\}\\}",
        "[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}",
    ] {
        patterns.insert(p.to_owned());
    }
    for depth in [249, 250, 251, 252] {
        patterns.insert(format!("{}a{}", "(".repeat(depth), ")".repeat(depth)));
        patterns.insert(format!("a{}", "+".repeat(depth)));
        patterns.insert(format!("xa{}", "+".repeat(depth)));
        patterns.insert(format!("{}a{}\\q", "(".repeat(depth), ")".repeat(depth)));
        patterns.insert(format!("{}a{}", "[".repeat(depth), "]".repeat(depth)));
    }
    let tokens = [
        "a", "π", "字", "🐑", ".", "\\w", "(?i)", "[a-z]", "[", "]", "(", ")", "|", "*", "{2}",
        "\\pL", "\\x00", "\\b", "^", "$",
    ];
    let mut seed = 1353u64;
    for _ in 0..96 {
        let mut pattern = String::new();
        for _ in 0..5 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            pattern.push_str(tokens[((seed >> 32) as usize) % tokens.len()]);
        }
        patterns.insert(pattern);
    }

    let mut out = String::from(
        "// Generated by tools/regex_oracle.rs from the pinned regex and regex-syntax crates.\n\
         // These laws join the regex module, so RX1 can check private syntax.\n\n\
         fn holds(ok: bool) -> Result[(), ()] {\n\
         \x20   if ok { Ok(()) } else { Error(()) }\n\
         }\n\n\
         fn oracle_syntax(p: String, expected: Option[SyntaxError]) -> bool {\n\
         \x20   match compile_hir(p) {\n\
         \x20       Ok(_) => expected == None,\n\
         \x20       Error(Syntax(e)) => expected == Some(e),\n\
         \x20       Error(_) => false,\n\
         \x20   }\n\
         }\n",
    );
    let patterns: Vec<_> = patterns.into_iter().collect();
    for (i, chunk) in patterns.chunks(24).enumerate() {
        write!(
            out,
            "\n@test\nfn regex_corpus_{i}() -> Result[(), ()] {{\n"
        )
        .unwrap();
        for p in chunk {
            let expected = match syntax(p) {
                Ok(()) => "None".to_owned(),
                Err((at, kind)) => format!("Some(SyntaxError(at: {at}, kind: {kind}))"),
            };
            writeln!(
                out,
                "    holds(oracle_syntax({}, {}))?",
                literal(p),
                expected
            )
            .unwrap();
        }
        out.push_str("    Ok(())\n}\n");
    }
    match_corpus(&mut out, checkout);
    out
}

fn span_text(found: Option<regex::Match<'_>>) -> String {
    found.map_or_else(
        || "-;".to_owned(),
        |m| format!("{},{};", m.start(), m.end()),
    )
}

fn captures_text(re: &regex::Regex, found: Option<regex::Captures<'_>>, out: &mut String) {
    for i in 0..re.captures_len() {
        out.push_str(&span_text(found.as_ref().and_then(|m| m.get(i))));
    }
}

fn observations(re: &regex::Regex, text: &str, at: usize) -> String {
    let mut out = String::new();
    let yes = re.is_match_at(text, at);
    out.push(if yes { 'y' } else { 'n' });
    out.push_str(&span_text(re.find_at(text, at)));
    captures_text(re, re.captures_at(text, at), &mut out);
    out.push('|');
    for m in re.find_iter(text) {
        out.push_str(&span_text(Some(m)));
    }
    out.push('|');
    for g in re.captures_iter(text) {
        captures_text(re, Some(g), &mut out);
    }
    write!(out, "|{}", re.find_iter(text).count()).unwrap();
    out
}

const MATCH_HELPERS: &str = r#"
fn show_span(mut out: String, found: Option[Match]) -> Result[(), Capacity] {
    match found {
        Some(m) => {
            string.push_u64(mut out, m.start)
            string.push(mut out, ",")
            string.push_u64(mut out, m.end)
            string.push(mut out, ";")
        },
        None => { string.push(mut out, "-;") },
    }
    Ok(())
}

fn show_groups(mut out: String, g: Groups, n: u64) -> Result[(), Capacity] {
    let mut i: u64 = 0
    while i < n {
        show_span(mut out, group(g, i))?
        i += 1
    }
    Ok(())
}

fn observe_match(re: Regex, s: String, at: u64, budget: u64, mut out: String) -> Result[(), Capacity] {
    let mut c = cache_with_budget(re, budget)
    let mut g = groups(re)
    string.push(mut out, if is_match(re, mut c, s, at) { "y" } else { "n" })
    let m = find(re, mut c, s, at)
    show_span(mut out, m)?
    let matched = captures(re, mut c, s, at, mut g)
    if matched != (m != None) || group(g, 0) != m {
        string.push(mut out, "capture disagreement")
    }
    show_groups(mut out, g, group_len(re))?
    string.push(mut out, "|")
    let mut k = cursor(0)
    loop {
        match next(re, mut c, s, mut k) {
            Some(span) => { show_span(mut out, Some(span))? },
            None => { break },
        }
    }
    if next(re, mut c, s, mut k) != None || next_captures(re, mut c, s, mut k, mut g) {
        string.push(mut out, "finished cursor continued")
    }
    k = cursor(0)
    string.push(mut out, "|")
    while next_captures(re, mut c, s, mut k, mut g) {
        show_groups(mut out, g, group_len(re))?
    }
    if next_captures(re, mut c, s, mut k, mut g) || next(re, mut c, s, mut k) != None {
        string.push(mut out, "finished cursor continued")
    }
    let mut i: u64 = 0
    while i < group_len(re) {
        if group(g, i) != None {
            string.push(mut out, "capture survived a miss")
        }
        i += 1
    }
    string.push(mut out, "|")
    Ok(string.push_u64(mut out, count(re, mut c, s)))
}

fn oracle_match(pattern: String, s: String, at: u64, n: u64, expected: String) -> bool {
    match new(pattern) {
        Ok(re) => {
            if group_len(re) != n {
                return false
            }
            let budgets: Inline[u64, 2] = [1048576, 0]
            for budget in budgets {
                let mut observed = string.new()
                match observe_match(re, s, at, budget, mut observed) {
                    Ok(()) => {
                        if observed != expected {
                            return false
                        }
                    },
                    Error(_) => { return false },
                }
            }
            true
        },
        Error(_) => false,
    }
}
"#;

fn pinned_rows(checkout: &Path) -> Vec<(String, String, usize)> {
    // The pinned TOML describes row eligibility and inputs only. The pinned
    // Regex executes every selected search; no TOML expected span is used.
    const READ: &str = r#"
from pathlib import Path
import re
import sys
import tomllib

def unescape(text):
    tokens = re.split(rb'(\\x[0-9a-fA-F]{2}|\\[rnt\\])', text.encode())
    special = {b'\\r': b'\r', b'\\n': b'\n', b'\\t': b'\t', b'\\\\': b'\\'}
    return b''.join(special.get(token, token) if not token.startswith(b'\\x') or len(token)!=4
                    else bytes([int(token[2:], 16)]) for token in tokens)

for path in sorted(Path(sys.argv[1]).glob('*.toml')):
    if path.stem in ('anchored', 'bytes', 'earliest', 'expensive', 'leftmost-all',
                     'line-terminator', 'overlapping', 'set'):
        continue
    for row in tomllib.loads(path.read_text()).get('test', []):
        p = row['regex']
        if (not isinstance(p, str) or row.get('anchored', False)
            or not row.get('utf8', True) or row.get('match-kind', 'leftmost-first') != 'leftmost-first'
            or row.get('search-kind', 'leftmost') != 'leftmost'
            or row.get('line-terminator', '\n') != '\n'):
            continue
        t = row['haystack']
        if not isinstance(t, str):
            continue
        t = unescape(t) if row.get('unescape', False) else t.encode()
        try:
            t.decode()
        except UnicodeDecodeError:
            continue
        start, end = row.get('bounds', [0, len(t)])
        if end != len(t) or start not in range(len(t)+1) or start < len(t) and t[start] & 0xc0 == 0x80:
            continue
        p = ('(?i)' if row.get('case-insensitive', False) else '') + ('(?-u)' if not row.get('unicode', True) else '') + p
        print(p.encode().hex(), t.hex(), start, sep='\t')
"#;
    let output = std::process::Command::new("python3")
        .args(["-c", READ])
        .arg(checkout.join("testdata"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    fn from_hex(s: &str) -> String {
        let bytes: Vec<_> = s
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        String::from_utf8(bytes).unwrap()
    }
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| {
            let mut fields = line.split('\t');
            let p = from_hex(fields.next().unwrap());
            let s = from_hex(fields.next().unwrap());
            (p, s, fields.next().unwrap().parse().unwrap())
        })
        .filter(|(p, _, _)| !names_crate_only_property(p))
        .collect()
}

// The binary properties the crate accepts and the package refuses (SPEC RE-2), compared
// after UAX44-LM3 loose matching. The crate's testdata uses these three.
const CRATE_ONLY: [&str; 3] = ["emoji", "extendedpictographic", "regionalindicator"];

fn names_crate_only_property(pattern: &str) -> bool {
    pattern.split("{").skip(1).any(|rest| {
        let name: String = rest
            .split('}')
            .next()
            .unwrap()
            .chars()
            .filter(|c| !matches!(c, ' ' | '_' | '-'))
            .flat_map(char::to_lowercase)
            .collect();
        CRATE_ONLY.contains(&name.as_str())
    })
}

fn match_corpus(out: &mut String, checkout: &Path) {
    out.push_str(MATCH_HELPERS);
    let mut rows: BTreeSet<_> = pinned_rows(checkout).into_iter().collect();
    let explicit = [
        ("(a)|b(?<gone>c){0}", "a b c ab"),
        ("(?<gone>a){0}(?<live>a)", "a"),
        ("(?<empty>)a", "a"),
        ("a()z", "az xaz"),
        ("é(?<body>a*?)界", "xé界éaaa界"),
        ("(é+?)x", "yééx"),
        ("x(é+?)", "yxéé"),
        ("é(?<body>a*?)界|z", "xé界zéaaa界"),
        ("(?:é(?<body>ab)界)?", "éab界z"),
        ("(?P<x>^a)|(?P<y>a)", "ba"),
        ("a*", "baaab"),
        ("", "é"),
        ("b|ab", "xab"),
        ("(?m)^x", "a\nx"),
        ("(?m)^x", "aax"),
        ("a.@Z", "a@@Z"),
        ("\\B.*", "!˗"),
        ("(?i:k)", "K"),
        ("(?i:[^k])", "K"),
        ("(?i:ss)", "ß"),
        ("\\p{Nd}", "٣"),
        ("\\p{White_Space}", "\u{a0}"),
        ("\\p{Greek}+", "abc αβγ δ"),
        ("\\p{Han}+", "漢字かな字"),
        ("(?i)\\p{Lu}+", "aBcΣσ"),
        ("\\P{L}+", "ab12 cd"),
        ("\\p{sc=Cyrillic}+\\s\\p{Latin}", "привет world"),
        ("[a-z&&[^aeiou]]+", "abecdef"),
        ("[a-z--[aeiou]]+", "abecdef"),
        ("[a-z~~[x-z]]+", "_abxy_"),
    ];
    for (p, s) in explicit {
        let mut points: Vec<_> = s.char_indices().map(|(i, _)| i).collect();
        points.push(s.len());
        for at in points {
            rows.insert((p.to_owned(), s.to_owned(), at));
        }
    }
    let mut seed = 0xd7d9_f6cc_u64;
    let atoms = [
        "a", "é", "π", "字", "🐑", "[a-z]", r"\d", r"\w", ".", "(?:a|b)",
    ];
    let scalars = ["a", "é", "π", "字", "🐑", "3", " ", "\n"];
    for _ in 0..64 {
        let mut choose = |limit| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((seed >> 32) as usize) % limit
        };
        let first = atoms[choose(atoms.len())];
        let second = atoms[choose(atoms.len())];
        let p = match choose(4) {
            0 => format!("{first}+{second}?"),
            1 => format!("({first})|(?:{second}){{2,4}}"),
            2 => format!("(?i:{first}{second}*?)"),
            _ => format!(r"{first}\b|{second}"),
        };
        let tail: String = (0..6).map(|_| scalars[choose(scalars.len())]).collect();
        rows.insert((p.clone(), format!("x{tail}"), 0));
        rows.insert((p, format!("x{tail}"), 1));
    }
    let cases: Vec<_> = rows
        .into_iter()
        .filter_map(|(p, s, at)| {
            let re = regex::RegexBuilder::new(&p)
                .size_limit(1_048_576)
                .build()
                .ok()?;
            if re.find_iter(&s).count() > 1000 || s.len() > 10000 {
                return None;
            }
            Some(format!(
                "({}, {}, {at}, {}, {})",
                literal(&p),
                literal(&s),
                re.captures_len(),
                literal(&observations(&re, &s, at))
            ))
        })
        .collect();
    for (i, chunk) in cases.chunks(32).enumerate() {
        write!(
            out,
            "\n@test\nfn regex_search_{i}() -> Result[(), ()] {{\n    let cases: Inline[(String, String, u64, u64, String), {}] =[\n",
            chunk.len()
        ).unwrap();
        for test in chunk {
            writeln!(out, "        {test},").unwrap();
        }
        out.push_str("    ]\n    for (p, s, at, n, expected) in cases {\n        holds(oracle_match(p, s, at, n, expected))?\n    }\n    Ok(())\n}\n");
    }
    group_names(out);
    log_corpus(out);
}

fn group_names(out: &mut String) {
    out.push_str(
        r#"
fn oracle_name(pattern: String, name: String, expected: Option[u64]) -> bool {
    match new(pattern) {
        Ok(re) => group_index(re, name) == expected,
        Error(_) => false,
    }
}

@test
fn regex_group_names() -> Result[(), ()] {
"#,
    );
    for (pattern, name) in [
        ("(a)|b(?<gone>c){0}", "gone"),
        ("(?<gone>a){0}(?<live>a)", "gone"),
        ("(?<gone>a){0}(?<live>a)", "live"),
        ("(?<empty>)a", "empty"),
        ("(?P<x>^a)|(?P<y>a)", "x"),
        ("(?P<x>^a)|(?P<y>a)", "y"),
        ("(?<é.2[3]>a)", "é.2[3]"),
    ] {
        let re = regex::Regex::new(pattern).unwrap();
        let expected = re.capture_names().position(|n| n == Some(name));
        let result = expected.map_or_else(|| "None".to_owned(), |i| format!("Some({i})"));
        writeln!(
            out,
            "    holds(oracle_name({}, {}, {result}))?",
            literal(pattern),
            literal(name)
        )
        .unwrap();
    }
    out.push_str("    Ok(())\n}\n");
}

fn log_corpus(out: &mut String) {
    let mut log = String::new();
    for i in 0..2000 {
        let status = [200, 404, 500, 302][i % 4];
        let agent = ["Mozilla", "Googlebot", "crawler", "scanner"][i % 4];
        let path = ["/api/users", "/login", "/wp-admin", "/signin"][i % 4];
        let method = ["GET", "POST", "PUT"][i % 3];
        let time = 11 + i % 9;
        writeln!(log, "192.168.1.{} [1/Oct/2023:{time}:55:36 +0000] {method} {path} HTTP/1.1 {status} {agent} user@x.io password=key{}&token=tok{}&session_id=s{}",
                 if i % 11 == 0 { 35 } else { 1 + i % 247 }, i % 13, i % 7, i % 19).unwrap();
    }
    writeln!(out, "\nfn oracle_log() -> String {{ {} }}", literal(&log)).unwrap();
    out.push_str(
        r#"
fn oracle_log_count(p: String, expected: u64) -> bool {
    match new(p) {
        Ok(re) => {
            let log = oracle_log()
            let budgets: Inline[u64, 2] = [1048576, 0]
            for budget in budgets {
                let mut c = cache_with_budget(re, budget)
                if count(re, mut c, log) != expected {
                    return false
                }
            }
            true
        },
        Error(_) => false,
    }
}
"#,
    );
    for (i, p) in [
        r" [5][0-9]{2} | [4][0-9]{2} ",
        r"(?i)bot|crawler|scanner|spider|indexing|crawl|robot|spider",
        r"(?i)etc/passwd|wp-admin|\.\./",
        r"\d+\.\d+\.\d+\.35",
        r#"/api/[^ "]+"#,
        r"POST [^ ]* HTTP",
        r"(?i)/login|/signin",
        r"(?i)get|post|put",
        r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}",
        r#"password=[^&\s"]+"#,
        r#"token=[^&\s"]+|api[_-]?key=[^&\s"]+"#,
        r#"session[_-]?id=[^&\s"]+"#,
        r"\[\d+/\w+/\d+:1[3-7]:\d+:\d+ [+\-]\d+\]",
    ]
    .into_iter()
    .enumerate()
    {
        let n = regex::Regex::new(p).unwrap().find_iter(&log).count();
        write!(out, "\n@test\nfn regex_log_{i}() -> Result[(), ()] {{\n    holds(oracle_log_count({}, {n}))\n}}\n", literal(p)).unwrap();
    }
}

fn formatted(hirsel: &Path, source: &str) -> String {
    use std::io::Write as _;

    let mut child = std::process::Command::new(hirsel)
        .args(["fmt", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

fn observe(path: &Path, expected: String, write: bool) -> bool {
    if write {
        std::fs::write(path, expected).unwrap();
        return true;
    }
    if std::fs::read_to_string(path).as_deref().ok() == Some(&expected) {
        return true;
    }
    eprintln!("{} is stale", path.display());
    false
}

fn main() -> std::process::ExitCode {
    const USAGE: &str = "usage: regex_oracle --check HIRSEL CHECKOUT | --write HIRSEL CHECKOUT";
    let options: Vec<_> = std::env::args_os().skip(1).collect();
    let [mode, executable, checkout] = options.as_slice() else {
        eprintln!("{USAGE}");
        return std::process::ExitCode::FAILURE;
    };
    let write = match mode.to_str() {
        Some("--write") => true,
        Some("--check") => false,
        _ => {
            eprintln!("{USAGE}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let corpus = formatted(Path::new(executable), &corpus(Path::new(checkout)));
    if observe(Path::new("corpus.hirsel"), corpus, write) {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
