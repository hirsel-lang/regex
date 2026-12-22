# Benchmarks

`regex_bench.hirsel` times eight workloads: compile time and search time on 1 MiB texts.
Each figure is the median of seven timed runs after one warm run that uses the same cache,
read from `host.mono_ns`. The search answer printed next to each time (match count, match
end or output length) must be the same in every version compared.

```sh
(cd tools/stage && hirsel run . --frozen -- .stage)   # or -- .stage PACKAGE
cd .stage
hirsel lock . --package-store ../vendor
cd bench
hirsel build . --frozen --release --package-store ../../vendor --grant Clock --grant Stdout -o regex-bench
./regex-bench
```

[`tools/stage`](../tools/stage/main.hirsel) copies the package's manifest and `.hirsel` files
(from this checkout, or from PACKAGE, another checkout under the repository root such as
a `git worktree`) into a scratch workspace beside the bench, because a `Path` dependency
must name a workspace member. Paths are relative to the repository root. The 1.0.0
figures below came from a checkout that predates `hirsel.hdata`.

| # | Workload | Pattern | Text |
|---|---|---|---|
| 1 | literals | `Sherlock\|Holmes\|Watson\|Moriarty` | ASCII prose |
| 2 | word | `\w+` | Latin, Cyrillic, CJK, Greek, Arabic and emoji words |
| 3a | han | `\p{Han}+` | CJK and kana |
| 3b | han-range | `[\x{4E00}-\x{9FFF}]+` | the same; 1.x refuses `\p{Han}` |
| 3c | cyrillic | `(?i)привет\|здравствуй` | Cyrillic words in both cases |
| 4a | date-miss | `^\d{4}-\d{2}-\d{2}` (find) | dated lines after one `x` |
| 4b | error-hit | `\AERROR:` (find) | a log that starts with `ERROR:` |
| 5a–c | levels | `(?P<lvl>ERROR\|WARN\|INFO): ([0-9]+)` | structured log: count, captures walk, replace `[$0]` |
| 6a | optional | `a?{25}a{25}` | `a` × 10,240 |
| 6b | nested | `(a+)+b` | `a` × 10,240 |
| 7a–c | lazy | `a*?b\|a` | `a` × 16,384: count, captures walk, replace `[$0]` |
| 8a | dot | `(?m)^.*:\|[a-z]+` | structured log |
| 8b | word-captures | `([a-zA-Z]+)[:=] ?(\w+)` | structured log: captures walk |
| 8c | empty | `x*` | ASCII prose |

## 1.0.0 against 2.0.0

Measured on an AMD Ryzen 9 5950X, x86_64 Linux, with the Hirsel toolchain at
`6920e195`. 1.0.0 is `96bc527`. Every search answer agrees. Compile times of a few
microseconds are single compiles and vary by about ±30% between runs.

| Workload | Op | 1.0.0 | 2.0.0 | 2.0.0 MB/s | Speedup | Answer |
|---|---|--:|--:|--:|--:|--:|
| 1 literals | compile | 4.8 µs | 5.4 µs |  | 0.89× |  |
| 1 literals | count | 2.19 ms | 2.31 ms | 454 | 0.95× | 37449 |
| 2 word | compile | 55.0 µs | 53.2 µs |  | 1.04× |  |
| 2 word | count | 4,320.81 ms | 5.26 ms | 199 | 821.95× | 123362 |
| 3a han | compile | refused | 5.0 µs |  | - |  |
| 3a han | count | refused | 4.07 ms | 257 | - | 76261 |
| 3b han-range | compile | 1.5 µs | 2.0 µs |  | 0.75× |  |
| 3b han-range | count | 37.05 ms | 5.28 ms | 198 | 7.02× | 76261 |
| 3c cyrillic | compile | 11.4 µs | 28.5 µs |  | 0.40× |  |
| 3c cyrillic | count | 39.08 ms | 3.54 ms | 295 | 11.03× | 43241 |
| 4a date-miss | compile | 25.1 µs | 17.7 µs |  | 1.42× |  |
| 4a date-miss | find | 2.20 ms | 0.1 µs | 20971680 | 43,911.68× | 0 |
| 4b error-hit | compile | 1.6 µs | 1.7 µs |  | 0.98× |  |
| 4b error-hit | find | 0.1 µs | 0.1 µs | 17476566 | 1.83× | 6 |
| 5a levels | compile | 3.8 µs | 4.2 µs |  | 0.88× |  |
| 5a levels | count | 4.02 ms | 3.06 ms | 343 | 1.32× | 51151 |
| 5b levels | compile | 6.5 µs | 4.3 µs |  | 1.52× |  |
| 5b levels | captures | 20.90 ms | 22.77 ms | 46 | 0.92× | 51151 |
| 5c levels | compile | 4.0 µs | 7.2 µs |  | 0.55× |  |
| 5c levels | replace | 24.81 ms | 7.92 ms | 132 | 3.13× | 1150887 |
| 6a optional | compile | 2.9 µs | 2.9 µs |  | 1.01× |  |
| 6a optional | count | 27.7 µs | 27.2 µs | 377 | 1.02× | 205 |
| 6b nested | compile | 1.6 µs | 1.6 µs |  | 0.99× |  |
| 6b nested | count | 22.2 µs | 18.6 µs | 550 | 1.19× | 0 |

Against the design targets: `\w+` is 822× faster (target 10–50×), and the anchored miss
is 43,912× faster (target >1,000×). The anchored hit is 1.83× faster (target ~2×).
Cyrillic is 11× faster (target 10–40×). On the Han text, `\p{Han}+` runs at 257 MB/s;
1.x refuses it, and the range proxy is 7.0× faster (target 10–40×, missed). Literals,
the level count and the captures walk stay at parity (0.92–1.32×), and `replace` is 3.1×
faster. Both ReDoS patterns finish 10 KiB in under 30 µs in both versions; the
linear bound itself is a law in `laws.hirsel`.

## 2.0.4 to 2.1.0

2.0.5 made every whole pass over a text linear, and 2.1.0 added POSIX syntax, longest
matches and byte searches. Each ratio is the later version's time over the earlier one's:
the median over pairs of runs that alternate (A B B A), pinned to one core of a shared
machine. 2.0.4 against 2.0.5 had 6 pairs on one machine, and 2.0.5 against 2.1.0 had 16 pairs
on each of two (both medians are shown). Single pairs vary by 5 to 10% and more, so a ratio
between 0.95 and 1.05 shows no difference. Every answer agrees.

| Workload | Op | 2.0.5 / 2.0.4 | 2.1.0 / 2.0.5 |
|---|---|--:|--:|
| 1 literals | count | 0.96 | 0.99, 0.97 |
| 2 word | count | 0.97 | 0.95, 0.96 |
| 3a han | count | 0.94 | 0.96, 0.98 |
| 3b han-range | count | 0.93 | 0.95, 0.98 |
| 3c cyrillic | count | 0.95 | 0.99, 0.99 |
| 4a date-miss | find | 0.96 | 1.00, 0.99 |
| 4b error-hit | find | 0.92 | 1.03, 1.05 |
| 5a levels | count | 0.93 | 0.96, 0.96 |
| 5b levels | captures | 1.03 | 1.01, 1.00 |
| 5c levels | replace | 0.96 | 0.96, 0.98 |
| 6a optional | count | 0.96 | 0.97, 0.96 |
| 6b nested | count | 0.87 | 1.06, 1.01 |
| 7a lazy | count | 943 ms to 11.1 ms | 1.05, 1.03 |
| 7b lazy | captures | 926 ms to 12.0 ms | 1.07, 1.05 |
| 7c lazy | replace | 920 ms to 11.6 ms | 1.06, 1.03 |
| 8a dot | count | 0.88 | 0.98, 0.99 |
| 8b word-captures | captures | 0.98 | 1.00, 1.00 |
| 8c empty | count | 0.99 | 0.90, 0.92 |

Instructions repeat to within a millionth. The whole bench takes 24.83 billion in 2.0.5 and
24.20 billion in 2.1.0. The lazy rows alone, which run on the fallback engine, take 2.8%
more in 2.1.0.
