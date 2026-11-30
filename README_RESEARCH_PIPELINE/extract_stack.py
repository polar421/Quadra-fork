import os, sys, json, re, hashlib, collections
import duckdb
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from inspect_all import analyze, clean_text

ROOT = os.environ.get('QUADRA_STACK_DIR', '.research-stack')
OUT = os.environ.get('QUADRA_STACK_OUT', '/tmp/quadra-research/inspections.stack.jsonl')
TARGET = int(os.environ.get('TARGET', '260000'))
SKIP_LANGS = {'markdown', 'text', 'plain text', 'json', 'yaml', 'yml', 'xml', 'html', 'css', 'csv', 'tsv', 'toml', 'ini', 'dockerfile', 'makefile', 'shell', 'batchfile', 'powershell', 'gitignore', 'license', 'unknown', ''}
seen = set()
if os.path.exists(OUT):
    for line in open(OUT):
        try: seen.add(json.loads(line)['repo'])
        except Exception: pass
print('resume', len(seen), flush=True)
files = sorted([os.path.join(ROOT, f) for f in os.listdir(ROOT) if re.fullmatch(r'\d+\.parquet', f)], key=lambda x: int(os.path.basename(x).split('.')[0]))
con = duckdb.connect()
out = open(OUT, 'a', encoding='utf-8')
n = 0
for fp in files:
    if len(seen) >= TARGET: break
    print('reading', os.path.basename(fp), 'have', len(seen), flush=True)
    rows = con.execute("select repo_path, github_metadata, files from read_parquet(?)", [fp]).fetchall()
    for repo, meta, flist in rows:
        if len(seen) >= TARGET: break
        if not repo or repo in seen: continue
        readme = None
        for f in (flist or []):
            p = (f.get('file_path') or '')
            low = p.lower()
            if 'readme' not in low: continue
            if not re.search(r'(^|/)readme([^/]*)$', low): continue
            c = f.get('content') or ''
            if len(c) < 40: continue
            # prefer root README.md, then root variants, then shortest path
            base = low.rsplit('/',1)[-1]
            rank = (0 if base in ('readme.md','readme') else 1 if base in ('readme.rst','readme.txt','readme.markdown') else 2, low.count('/'), len(low))
            if readme is None or rank < readme[0]:
                readme = (rank, p, c, f.get('language') or '', f.get('license_type') or '')
        if not readme: continue
        _, path, content, _, lic = readme
        if len(content) > 500000: content = content[:500000]
        content = clean_text(content)
        branch = (meta or {}).get('branch') or 'main'
        try:
            a = analyze(repo, content, 200, f'https://github.com/{repo}/blob/{branch}/{path}', path, len(content.encode('utf-8','ignore')))
        except Exception as e:
            continue
        desc = (a.get('title','') + '. ' + a.get('first_para','')).strip()[:240]
        rec = {
            'repo': repo, 'repo_id': None, 'stars': (meta or {}).get('stars'), 'forks': (meta or {}).get('forks'),
            'language': 'Markdown', 'description': desc, 'topics': [],
            'top_category': None, 'default_branch': branch,
            'license': (lic or '')[:40], 'archived': False, 'is_fork': bool((meta or {}).get('is_fork')),
            'owner_type': 'Organization' if (meta or {}).get('is_org_owned') else 'User',
            'created_at': (meta or {}).get('repo_created_at'), 'pushed_at': None,
            **a,
            'http_status': 200, 'status': 'stack_snapshot',
            'fetch_url': 'https://huggingface.co/datasets/HuggingFaceCode/stack-v3-train',
            'stack_commit': None,
        }
        out.write(json.dumps(rec, ensure_ascii=False) + '\n')
        seen.add(repo); n += 1
        if n % 5000 == 0:
            out.flush(); print('wrote', n, 'total', len(seen), flush=True)
out.flush(); out.close()
print('done', n, 'total', len(seen), flush=True)
