// Writes the C library's answers for POSIX patterns in the format posix_log.hirsel reads.
//
//   glibc cases < CASES      answers rows of FLAGS, pattern and texts, separated by tabs
//   glibc random SEED COUNT  answers COUNT generated patterns with eight texts each
#include <locale.h>
#include <regex.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    char at[4096];
    size_t len;
} Text;

static uint64_t state;

// The groups the pattern has so far.
static uint32_t groups;

static uint32_t below(uint32_t n) {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    return (uint32_t)((state >> 20) % n);
}

static void add(Text *t, const char *s) {
    size_t n = strlen(s);
    if (t->len + n < sizeof t->at) {
        memcpy(t->at + t->len, s, n);
        t->len += n;
    }
}

#define PICK(list) (list)[below(sizeof(list) / sizeof *(list))]

static const char *const LETTERS[] = {"a", "a", "a", "b", "b", "c", "A", "\xc3\xa9", " ", "_", "-", "1"};

static void bracket(Text *p) {
    static const char *const ITEMS[] = {
        "a", "b", "c", "\xc3\xa9", "a-c", "b-b", "0-9", ".", "*", "\\", "[",
        "[:alpha:]", "[:space:]", "[:upper:]", "[:lower:]", "[:digit:]", "[:punct:]", "[:alnum:]",
        "[.a.]", "[=b=]", "[.-.]", "\n",
    };
    add(p, below(3) ? "[" : "[^");
    if (!below(12)) add(p, "]");
    int n = 1 + below(3);
    while (n--) add(p, PICK(ITEMS));
    if (!below(8)) add(p, "-");
    add(p, "]");
}

static void branches(Text *p, int extended, int depth, int assertions);

static void atom(Text *p, int extended, int depth, int assertions) {
    static const char *const ESCAPES[] = {"\\w", "\\W", "\\s", "\\S", "\\.", "\\*", "\\[", "\\\\"};
    static const char *const ASSERTIONS[] = {"^", "$", "^", "$", "\\b", "\\B", "\\<", "\\>", "\\`", "\\'"};
    uint32_t k = below(20);
    if (groups && k < 10 && !below(6)) {
        char text[3] = {'\\', (char)('1' + below(groups < 9 ? groups : 9)), 0};
        add(p, text);
    } else if (k < 10) {
        add(p, PICK(LETTERS));
    } else if (k < 12) {
        add(p, ".");
    } else if (k < 14) {
        bracket(p);
    } else if (k < 15) {
        add(p, PICK(ESCAPES));
    } else if (k < 16) {
        add(p, assertions ? PICK(ASSERTIONS) : "a");
    } else if (depth > 0) {
        groups++;
        add(p, extended ? "(" : "\\(");
        branches(p, extended, depth - 1, assertions);
        add(p, extended ? ")" : "\\)");
    } else {
        add(p, "b");
    }
}

static void branches(Text *p, int extended, int depth, int assertions) {
    static const char *const EXTENDED[] = {"*", "+", "?", "{2}", "{1,}", "{0,2}", "{,2}", "{1,3}", "{0}"};
    static const char *const BASIC[] = {"*", "\\+", "\\?", "\\{2\\}", "\\{1,\\}", "\\{0,2\\}", "\\{,2\\}",
                                        "\\{1,3\\}", "\\{0\\}"};
    int arms = below(4) ? 1 : 2 + below(2);
    for (int i = 0; i < arms; i++) {
        if (i) add(p, extended ? "|" : "\\|");
        int n = below(10) ? 1 + below(3) : 0;
        while (n--) {
            const char *repeat = below(3) ? "" : extended ? PICK(EXTENDED) : PICK(BASIC);
            // The C library drops an assertion from the copies a repetition makes.
            atom(p, extended, depth, assertions && !*repeat);
            add(p, repeat);
        }
    }
}

// Any order of the tokens, so that most of the C library's refusals turn up.
static void soup(Text *p) {
    static const char *const TOKENS[] = {
        "a", "b", "\xc3\xa9", "*", "+", "?", "{", "}", "(", ")", "|", "^", "$", ".", "[", "]", "-", ",", "1", "2",
        "\\(", "\\)", "\\{", "\\}", "\\|", "\\+", "\\?", "\\", "[a", "[^", "[:", ":]", "[:alpha:]", "[.", ".]",
        "[=", "=]", "\\w", "\\b", "\n",
    };
    int n = 1 + below(7);
    while (n--) add(p, PICK(TOKENS));
}

static void subject(Text *t, int invalid, int newlines) {
    static const char *const BROKEN[] = {"\xff", "\xc3", "\xa9", "\xe2\x82", "a", "b", "\xc3\xa9"};
    int n = below(9);
    while (n--) {
        if (invalid && !below(3)) add(t, PICK(BROKEN));
        else if (!below(8)) add(t, newlines && below(4) ? "\n" : ".");
        else add(t, PICK(LETTERS));
    }
}

static void print(const Text *t) {
    for (size_t i = 0; i < t->len; i++) {
        unsigned char b = t->at[i];
        if (b <= ' ' || b >= 127 || b == '%') printf("%%%02X", b);
        else putchar(b);
    }
}

static int contains(const Text *p, const char *s) {
    return memmem(p->at, p->len, s, strlen(s)) != NULL;
}

// Patterns whose answer is a limit of the C library; SPEC RE-2 states what the package does.
static int skipped(const char *flags, const Text *p) {
    int references = 0, choices = 0;
    for (size_t i = 0; i + 1 < p->len; i++) {
        if (p->at[i] == '\\') {
            char c = p->at[++i];
            if (c >= '1' && c <= '9') references = 1;
            if (c == ')' && i + 1 < p->len && strchr("*\\", p->at[i + 1])) choices = 1;
            if (c == '|') choices = 1;
            if (strchr(flags, 'i') && strchr("ac", c)) return 1;
        } else if (p->at[i] == '|' || (p->at[i] == ')' && strchr("*+?{", p->at[i + 1]))) {
            choices = 1;
        }
    }
    // The C library misses matches that refer to a repeated group, and takes an unset one for
    // empty. tools/pcre compares such patterns.
    if (references && choices) return 1;
    return contains(p, "-\xc3");
}

// Prints the start of a row and compiles its pattern. A generated pattern may hold several
// mistakes, and which one is named first is not compared.
static int open_row(const char *flags, Text *p, regex_t *re, int named) {
    int f = 0;
    if (strchr(flags, 'E')) f |= REG_EXTENDED;
    if (strchr(flags, 'i')) f |= REG_ICASE;
    if (strchr(flags, 'n')) f |= REG_NEWLINE;
    p->at[p->len] = 0;
    printf("%s\t", flags);
    print(p);
    int code = regcomp(re, p->at, f);
    if (code && named) printf("\t!%d", code);
    else if (code) printf("\t!");
    return code == 0;
}

static void answer(const regex_t *re, const Text *t) {
    regmatch_t m = {0, (regoff_t)t->len};
    putchar('\t');
    print(t);
    if (regexec(re, t->at, 1, &m, REG_STARTEND)) printf("\t-");
    else printf("\t%d-%d", (int)m.rm_so, (int)m.rm_eo);
}

static void parse(const char *s, Text *t) {
    t->len = 0;
    for (; *s && t->len + 1 < sizeof t->at; s++) {
        if (*s == '%' && s[1] && s[2]) {
            char hex[3] = {s[1], s[2], 0};
            t->at[t->len++] = (char)strtol(hex, 0, 16);
            s += 2;
        } else {
            t->at[t->len++] = *s;
        }
    }
}

static void cases(void) {
    static char line[65536];
    while (fgets(line, sizeof line, stdin)) {
        line[strcspn(line, "\n")] = 0;
        char *rest = line, *flags = strsep(&rest, "\t"), *field = strsep(&rest, "\t");
        if (!field) continue;
        Text p;
        regex_t re;
        parse(field, &p);
        if (open_row(flags, &p, &re, 1)) {
            while ((field = strsep(&rest, "\t"))) {
                Text t;
                parse(field, &t);
                answer(&re, &t);
            }
            regfree(&re);
        }
        putchar('\n');
    }
}

static void generated(uint64_t seed, long count) {
    static const char *const FLAGS[] = {"B", "E", "Bn", "En", "En", "Bi", "Ei", "Bin", "Ein"};
    state = seed * 0x9e3779b97f4a7c15u + 1;
    while (count > 0) {
        const char *flags = PICK(FLAGS);
        Text p = {.len = 0};
        groups = 0;
        if (below(5)) branches(&p, flags[0] == 'E', 2, 1);
        else soup(&p);
        if (skipped(flags, &p)) continue;
        count--;
        regex_t re;
        if (open_row(flags, &p, &re, 0)) {
            int words = contains(&p, "\\b") || contains(&p, "\\B") || contains(&p, "\\<") || contains(&p, "\\>");
            int anchors = memchr(p.at, '^', p.len) || memchr(p.at, '$', p.len);
            int invalid = !words && !below(6), newlines = !anchors || strchr(flags, 'n');
            for (int i = 0; i < 8; i++) {
                Text t = {.len = 0};
                subject(&t, invalid, newlines);
                answer(&re, &t);
            }
            regfree(&re);
        }
        putchar('\n');
    }
}

int main(int argc, char **argv) {
    if (!setlocale(LC_ALL, "C.UTF-8")) return 1;
    if (argc == 2 && !strcmp(argv[1], "cases")) cases();
    else if (argc == 4 && !strcmp(argv[1], "random")) generated(strtoull(argv[2], 0, 10), atol(argv[3]));
    else return 2;
    return 0;
}
