"""Tiny Rust source helpers shared by the analysis scripts (read-only, no deps, Python 3.9).

strip(src)      -> source with comments removed and string/char literal *contents* blanked
                   (line structure preserved, so line numbers stay valid)
strip_tests(s)  -> stripped source with `#[cfg(test)] mod x { ... }` blocks blanked
match_brace(s,i)-> index of the brace that closes the one at s[i]
"""
import re


def strip(src):
    out = []
    i, n = 0, len(src)
    while i < n:
        c = src[i]
        nx = src[i + 1] if i + 1 < n else ''
        if c == '/' and nx == '/':
            j = src.find('\n', i)
            j = n if j < 0 else j
            out.append(' ' * (j - i))
            i = j
        elif c == '/' and nx == '*':
            depth, j = 1, i + 2
            while j < n and depth:
                if src.startswith('/*', j):
                    depth += 1; j += 2
                elif src.startswith('*/', j):
                    depth -= 1; j += 2
                else:
                    j += 1
            out.append(re.sub(r'[^\n]', ' ', src[i:j]))
            i = j
        elif c == 'r' and re.match(r'r#*"', src[i:i + 10]) and (i == 0 or not (src[i - 1].isalnum() or src[i - 1] == '_')):
            m = re.match(r'r(#*)"', src[i:])
            hashes = m.group(1)
            end = src.find('"' + hashes, i + len(m.group(0)))
            end = n if end < 0 else end + 1 + len(hashes)
            body = src[i:end]
            out.append('""' + re.sub(r'[^\n]', ' ', body[2:]))
            i = end
        elif c == 'b' and nx == '"':
            out.append('b')
            i += 1
        elif c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == '\\' else 1
            body = src[i + 1:j]
            out.append('"' + re.sub(r'[^\n]', ' ', body) + '"')
            i = j + 1
        elif c == "'":
            # char literal or lifetime
            m = re.match(r"'(\\.[^']*|[^\\'])'", src[i:i + 12])
            if m:
                out.append("' '")
                out.append(' ' * (len(m.group(0)) - 3))
                i += len(m.group(0))
            else:
                out.append(c)
                i += 1
        else:
            out.append(c)
            i += 1
    return ''.join(out)


def match_brace(s, i):
    """s[i] is an opening brace; return index of the matching close."""
    depth = 0
    for j in range(i, len(s)):
        if s[j] == '{':
            depth += 1
        elif s[j] == '}':
            depth -= 1
            if depth == 0:
                return j
    return len(s) - 1


TEST_RE = re.compile(r'#\[cfg\(test\)\]\s*(pub\s+)?mod\s+\w+\s*\{')


def strip_tests(s):
    """Blank inline test modules (keeps newlines)."""
    while True:
        m = TEST_RE.search(s)
        if not m:
            return s
        open_i = m.end() - 1
        close_i = match_brace(s, open_i)
        s = s[:m.start()] + re.sub(r'[^\n]', ' ', s[m.start():close_i + 1]) + s[close_i + 1:]


def test_spans(s):
    """(start_line, end_line) of inline test modules in stripped source."""
    spans = []
    for m in TEST_RE.finditer(s):
        open_i = m.end() - 1
        close_i = match_brace(s, open_i)
        spans.append((s.count('\n', 0, m.start()) + 1, s.count('\n', 0, close_i) + 1))
    return spans
