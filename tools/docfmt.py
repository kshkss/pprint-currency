#!/usr/bin/env python3
"""doc コメントの中の Rust のコード例を rustfmt（nightly）で整形する。
使い方:
  docfmt.py <ファイル>...          → 整形が要るコード例の位置を表示する（書き換えない）
  docfmt.py --write <ファイル>...  → 整形して書き換える
    例: tools/docfmt.py --write src/*.rs
対象は ``` と ```rust のコード例だけ。隠し行（`# ...`）は隠しを外して整形し、整形後に同じ文の行を隠し直す。
`# #[cfg(...)] {` 〜 `# }` で包んだコード例は、包みの行をそのまま残して中だけを整形する。
コードの幅は rustfmt の doc_comment_code_block_width の既定と同じ 100 桁。"""
import re
import subprocess
import sys

write = '--write' in sys.argv
files = [a for a in sys.argv[1:] if a != '--write']
PREFIX = re.compile(r'^(\s*//[/!]) ?(.*)$')
FENCE_RUST = re.compile(r'^```(rust)?$')


def rustfmt(code):
    # 関数で包んで整形し、包みと字下げ 4 桁を外す（max_width 104 でコードは 100 桁になる）
    src = 'fn __f() {\n' + code + '\n}\n'
    r = subprocess.run(
        ['rustfmt', '+nightly', '--edition', '2024', '--emit', 'stdout', '--config', 'max_width=104'],
        input=src, capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(r.stderr)
    lines = r.stdout.rstrip('\n').split('\n')
    assert lines[0] == 'fn __f() {' and lines[-1] == '}', r.stdout
    return [l[4:] if l.startswith('    ') else l for l in lines[1:-1]]


def format_block(body):
    head, tail = [], []
    if body and re.match(r'^# #\[cfg\(.*\)\] \{$', body[0]) and body[-1] == '# }':
        head, tail, body = [body[0]], [body[-1]], body[1:-1]
    hidden = set()
    code = []
    for l in body:
        if l.startswith('# ') or l == '#':
            code.append(l[2:])
            hidden.add(l[2:].strip())
        else:
            code.append(l)
    new = ['# ' + l if l.strip() and l.strip() in hidden else l for l in rustfmt('\n'.join(code))]
    return head + new + tail, head + body + tail


changed = False
for path in files:
    lines = open(path).read().split('\n')
    out = []
    i = 0
    while i < len(lines):
        m = PREFIX.match(lines[i])
        if not (m and FENCE_RUST.match(m.group(2).strip())):
            out.append(lines[i])
            i += 1
            continue
        lead = m.group(1)
        start = i + 1
        out.append(lines[i])
        i += 1
        body = []
        while PREFIX.match(lines[i]).group(2).strip() != '```':
            body.append(PREFIX.match(lines[i]).group(2))
            i += 1
        new, old = format_block(body)
        if new != old:
            changed = True
            print(f'{path}:{start}: コード例が整形されていない')
        for l in new if write else old:
            out.append(f'{lead} {l}' if l else lead)
        out.append(lines[i])
        i += 1
    if write:
        open(path, 'w').write('\n'.join(out))

sys.exit(1 if changed and not write else 0)
