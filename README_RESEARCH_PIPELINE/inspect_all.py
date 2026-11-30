import json, re, time, hashlib, os, sys, threading, queue
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
import requests
from requests.adapters import HTTPAdapter
from urllib.parse import quote

REPOS=os.environ.get('REPOS','/tmp/quadra-research/all_repos.jsonl')
OUT=os.environ.get('OUT','/tmp/quadra-research/inspections.jsonl')
ERR=OUT+'.errors'
PATHS=['README.md','readme.md','README.rst','README','README.txt','README.markdown','Readme.md','docs/README.md']
THREADS=int(os.environ.get('THREADS','64'))
SHARD=int(os.environ.get('SHARD','0'))
SHARDS=int(os.environ.get('SHARDS','1'))
local=threading.local()

def session():
    if not hasattr(local,'s'):
        s=requests.Session()
        s.headers.update({'User-Agent':'Quadra-README-research/1.0 (+https://github.com/polar421/Quadra-fork)'})
        a=HTTPAdapter(pool_connections=2,pool_maxsize=2,max_retries=0)
        s.mount('https://',a)
        local.s=s
    return local.s

def clean_text(t):
    t=t.replace('\x00',' ')
    t=re.sub(r'\r\n?','\n',t)
    return t

def strip_md(t):
    t=re.sub(r'!\[([^\]]*)\]\([^)]+\)',r'\1',t)
    t=re.sub(r'\[([^\]]+)\]\([^)]+\)',r'\1',t)
    t=re.sub(r'<[^>]+>',' ',t)
    t=re.sub(r'[`*_>#|]+',' ',t)
    t=re.sub(r'\s+',' ',t)
    return t.strip()

def word_present(text, term):
    # word-ish boundary that works for hyphenated and multiword terms
    return re.search(r'(?<![a-z0-9])'+re.escape(term)+r'(?![a-z0-9])', text) is not None

FLAG_TERMS={
 'roblox':['roblox'],'rbx':['rbx'],'rojo':['rojo'],'luau':['luau'],
 'linux':['linux'],'steam':['steam','steamos'],'proton':['proton'],'wine':['wine'],
 'gaming':['gaming','gamer'],'game':['game','games'],'launcher':['launcher','launchers'],
 'emulator':['emulator','emulation','emulate'],'mod':['mod','mods','modding','mod-manager','mod manager'],
 'plugin':['plugin','plugins','addon','addons','add-on'],'overlay':['overlay','overlays'],'hud':['hud'],
 'kde':['kde'],'plasma':['plasma'],'kwin':['kwin'],'wayland':['wayland'],'wlroots':['wlroots'],
 'compositor':['compositor'],'rust':['rust'],'desktop':['desktop'],'gui':['gui','graphical user interface'],
 'icon':['icon','icons'],'font':['font','fonts','typeface'],'typography':['typography'],
 'design_system':['design system','design-system'],'component':['component library','component-library','ui kit','ui-kit','ui library'],
 'dotfiles':['dotfiles'],'theme':['theme','themes','theming'],'wallpaper':['wallpaper','wallpapers'],
 'window_manager':['window manager','window-manager'],'dock':['dock'],'panel':['panel'],'statusbar':['status bar','statusbar'],
 'productivity':['productivity','productivity app'],'notes':['notes','note-taking','note taking'],
 'todo':['todo','to-do','task management','task-manager'],'calendar':['calendar'],
 'media':['media'],'music':['music'],'audio':['audio'],'video':['video'],'image':['image','images'],
 'photo':['photo','photography'],'graphic':['graphic','graphics','graphic design'],
 'monitor':['monitor','monitoring'],'benchmark':['benchmark','benchmarking'],'hardware':['hardware'],
 'sensor':['sensor','sensors'],'performance':['performance'],
 'network':['network','networking'],'vpn':['vpn'],'privacy':['privacy'],'security':['security'],
 'firewall':['firewall'],'password':['password','password manager'],'crypto':['cryptography','encryption'],
 'developer':['developer','developers','developer tool','developer tools'],'ide':['ide'],
 'editor':['editor'],'compiler':['compiler'],'debugger':['debugger'],'linter':['linter','formatter'],
 'web':['web','webapp','web app','web application'],'pwa':['pwa','progressive web app'],
 'browser':['browser','browser extension'],'mobile':['mobile'],'android':['android'],'ios':['ios'],
 'flutter':['flutter'],'react_native':['react native','react-native'],
 'ai':['ai','artificial intelligence'],'llm':['llm','large language model'],'ml':['machine learning','deep learning'],
 'selfhosted':['self-hosted','self hosted','selfhosted'],'docker':['docker'],'kubernetes':['kubernetes','k8s'],
 'infrastructure':['infrastructure','devops'],'docs':['documentation','docs'],'awesome':['awesome'],
 'guide':['guide','tutorial','handbook'],'template':['template','boilerplate'],'portfolio':['portfolio'],
 'education':['education','learning','course'],'api':['api','sdk'],'cli':['cli','command line','command-line'],
 'terminal':['terminal'],'database':['database','sql'],'embedded':['embedded','iot'],'science':['scientific','science'],
}

def analyze(repo, text, status, url, path, size):
    low=text.lower()
    # headings
    heads=[]
    for m in re.finditer(r'(?m)^(#{1,6})\s+(.+?)\s*#*\s*$', text):
        h=re.sub(r'\s+',' ',m.group(2)).strip()
        if h and len(h)<160 and h not in [x[1] for x in heads]:
            heads.append((len(m.group(1)),h))
    # title / opening
    title=next((h for lvl,h in heads if lvl==1),None) or (heads[0][1] if heads else repo.split('/')[-1])
    # strip fenced code for prose
    prose=re.sub(r'```.*?```',' ',text,flags=re.S)
    paras=[strip_md(p) for p in re.split(r'\n\s*\n',prose) if strip_md(p)]
    first_para=next((p for p in paras if not p.startswith(('#','!','<')) and len(p)>25),'')
    words=len(re.findall(r"[A-Za-z0-9][A-Za-z0-9'_-]*",text))
    # images / badges
    md_imgs=re.findall(r'!\[([^\]]*)\]\(([^)\s]+)(?:\s+["\'][^"\']*["\'])?\)',text)
    html_imgs=re.findall(r'<img\b[^>]*>',text,flags=re.I)
    imgs=[]
    for alt,u in md_imgs: imgs.append((alt.strip(),u.strip()))
    for tag in html_imgs:
        alt=re.search(r'\balt=["\']([^"\']*)["\']',tag,flags=re.I)
        src=re.search(r'\bsrc=["\']([^"\']*)["\']',tag,flags=re.I)
        if src: imgs.append(((alt.group(1) if alt else '').strip(),src.group(1).strip()))
    badge_re=re.compile(r'(shields\.io|badge|badgen|img\.shields|codecov\.io|travis-ci|appveyor|circleci|coveralls|badge\.fury|crates\.io/.*/badge|npmjs\.com/.*/badge|github\.com/.*/workflows/.*/badge|gitlab\.com/.*/badges|opencollective|buymeacoffee|ko-fi)',re.I)
    badges=[u for a,u in imgs if badge_re.search(u)]
    nonbadge=[(a,u) for a,u in imgs if not badge_re.search(u)]
    logo=any(re.search(r'logo|banner|hero|wordmark|brand|header',a+' '+u,re.I) for a,u in nonbadge[:3])
    if not logo:
        top=text[:2500]
        logo=bool(re.search(r'<p\s+align=["\']center|<div\s+align=["\']center|<h1\s+align=["\']center|logo|banner',top,re.I))
    screenshot_alts=[]
    for a,u in nonbadge:
        if re.search(r'screenshot|screen shot|demo|preview|interface|ui\b|dashboard|app|panel|overlay|theme|settings|home|menu|window',a+' '+u,re.I):
            if a and len(a)<140: screenshot_alts.append(a)
    # section detection
    hnorm=[h.lower().strip(' :') for _,h in heads]
    def sec(*names):
        return any(any(n in h for n in names) for h in hnorm)
    sections={
      'features':sec('feature','what it does','highlights'),
      'screenshots':sec('screenshot','gallery','preview','interface'),
      'install':sec('install','installation','getting started','quick start','quickstart','setup','download'),
      'usage':sec('usage','how to use','using','run','quick start'),
      'build':sec('build','compile','from source','development setup'),
      'development':sec('development','develop','contributing','contribute','hacking'),
      'contributing':sec('contributing','contribute','community'),
      'license':sec('license','licence','legal'),
      'troubleshooting':sec('troubleshoot','faq','common issues','known issues','support'),
      'docs':sec('documentation','docs','reference','api','manual','wiki'),
      'config':sec('config','configuration','settings','environment'),
      'privacy':sec('privacy','security','permissions','data'),
      'platform':sec('platform','compatibility','requirements','supported'),
      'roadmap':sec('roadmap','todo','planned','status'),
      'acknowledg':sec('acknowledg','credits','thanks','third-party','third party'),
      'toc':sec('contents','table of contents'),
    }
    toc_list=bool(re.search(r'(?im)^\s*[-*]\s*\[.+\]\(#',text[:12000])) or 'table of contents' in low[:5000]
    code_blocks=len(re.findall(r'```',text))//2
    headings_count=len(heads)
    table_rows=len(re.findall(r'(?m)^\s*\|.*\|\s*$',text))
    details=low.count('<details')
    html_tables=len(re.findall(r'<table\b',text,re.I))
    # install commands
    install_cmds=[]
    for m in re.finditer(r'(?m)^\s*(?:\$ |>\s*)?((?:npm|pnpm|yarn|bun|cargo|pip|pip3|uv|brew|apt|apt-get|dnf|pacman|flatpak|snap|go|git|docker|podman|winget|scoop|choco|make|cmake|meson|ninja|curl|wget|nix|guix|zypper|apk)\b[^\n]{0,180})',text,re.I):
        c=m.group(1).strip()
        if c not in install_cmds: install_cmds.append(c)
        if len(install_cmds)>=8: break
    # links
    links=re.findall(r'\[[^\]]*\]\((https?://[^)]+)\)',text)
    # license
    lic=bool(re.search(r'(?i)\b(mit|apache|gpl|lgpl|agpl|bsd|mpl|isc|unlicense|cc0|creative commons)\b',text[:20000]))
    # status/experimental
    experimental=bool(re.search(r'(?i)\b(experimental|alpha|beta|preview|work in progress|wip|unstable|planned|roadmap)\b',text[:20000]))
    # first 900 chars for excerpt
    excerpt=re.sub(r'\s+',' ',strip_md(text[:2200]))[:650]
    # flags
    flags={}
    headblob=' '.join(h for _,h in heads[:60])
    blob=(low[:14000]+' '+headblob.lower())
    for k,terms in FLAG_TERMS.items():
        flags[k]=sum(1 for t in terms if word_present(blob,t))
    # headings quality
    long_heads=sum(1 for _,h in heads if len(h)>90)
    screenshots=len(screenshot_alts)
    alt_ratio=(len([1 for a,u in nonbadge if a.strip()])/len(nonbadge)) if nonbadge else 1.0
    return {
      'title':title[:160], 'first_para':first_para[:500], 'excerpt':excerpt,
      'headings':[h[:120] for _,h in heads[:35]], 'heading_count':headings_count,
      'badge_count':len(badges), 'image_count':len(imgs), 'screenshots':screenshots,
      'screenshot_alts':screenshot_alts[:6], 'logo':bool(logo), 'toc':bool(toc_list or sections['toc']),
      'sections':sections, 'install_cmds':install_cmds[:6], 'links':len(links), 'words':words,
      'code_blocks':code_blocks, 'tables':table_rows, 'details':details, 'html_tables':html_tables,
      'license_mention':lic, 'experimental_terms':experimental, 'long_headings':long_heads,
      'alt_text_ratio':round(alt_ratio,2), 'flags':flags, 'status':status,
      'readme_path':path, 'readme_url':url, 'bytes':size,
      'sha256':hashlib.sha256(text.encode('utf-8','ignore')).hexdigest(),
    }

def fetch(repo):
    r=repo
    name=r['name_with_owner']; br=r.get('default_branch') or 'main'
    qbr=quote(br,safe='')
    tried=set()
    for path in PATHS:
      rawurl=f'https://raw.githubusercontent.com/{name}/{br}/{path}'
      proxyurl=f'https://gh-proxy.com/https://raw.githubusercontent.com/{name}/{br}/{path}'
      jsurl=f'https://cdn.jsdelivr.net/gh/{name}@{qbr}/{path}'
      hackurl=f'https://raw.githack.com/{name}/{br}/{path}'
      source=os.environ.get('SOURCE','proxy')
      if source=='raw': urls=[rawurl,proxyurl,jsurl]
      elif source=='js': urls=[jsurl,proxyurl,rawurl]
      elif source=='githack': urls=[hackurl,jsurl,rawurl]
      elif source=='githack+': urls=[hackurl,proxyurl,rawurl]
      else: urls=[proxyurl,rawurl,jsurl]
      for url in urls:
        if url in tried: continue
        tried.add(url)
        for attempt in range(2):
            try:
                x=session().get(url,timeout=15)
                code=x.status_code
                if code==200:
                    content=x.content[:500000]
                    if len(content)<40: continue
                    try: text=content.decode('utf-8')
                    except: text=content.decode('utf-8','replace')
                    text=clean_text(text)
                    if '<!DOCTYPE html>' in text[:500] or '404: Not Found' in text[:200]: continue
                    canonical=f'https://github.com/{name}/blob/{br}/{path}'
                    a=analyze(name,text,200,canonical,path,len(content))
                    return {**base_record(r),**a,'http_status':200,'fetch_url':url}
                if code in (403,429,500,502,503,504):
                    time.sleep(1.5*(attempt+1)); continue
                if code==404: break
                return {**base_record(r),'status':'http_'+str(code),'http_status':code}
            except Exception as e:
                if attempt==0: time.sleep(0.4); continue
                return {**base_record(r),'status':'error','http_status':0,'error':str(e)[:120]}
    return {**base_record(r),'status':'missing','http_status':404}

def base_record(r):
    return {'repo':r['name_with_owner'],'repo_id':r.get('repo_node_id'),'stars':r.get('stars_count'),
      'forks':r.get('fork_count'),'language':r.get('language'),'description':(r.get('description') or '')[:240],
      'topics':(r.get('topics') or [])[:8],'top_category':r.get('top_category'),'default_branch':r.get('default_branch'),
      'license':r.get('license_spdx_id'),'archived':r.get('archived'),'is_fork':r.get('is_fork'),
      'owner_type':r.get('owner_type'),'created_at':r.get('created_at'),'pushed_at':r.get('pushed_at')}

def main():
    repos={}
    for line in open(REPOS):
        o=json.loads(line); repos[o['name_with_owner']]=o
    done=set()
    if os.path.exists(OUT):
        for line in open(OUT):
            try: done.add(json.loads(line)['repo'])
            except: pass
    todo=[r for n,r in repos.items() if n not in done and (int(hashlib.sha1(n.encode()).hexdigest(),16)%SHARDS)==SHARD]
    print('total',len(repos),'done',len(done),'shard',SHARD,'of',SHARDS,'todo',len(todo),flush=True)
    t0=time.time(); n=0
    with open(OUT,'a') as out, open(ERR,'a') as err:
      with ThreadPoolExecutor(max_workers=THREADS) as ex:
        futs={ex.submit(fetch,r):r for r in todo}
        for fut in as_completed(futs):
            try: rec=fut.result()
            except Exception as e:
                r=futs[fut]; rec={**base_record(r),'status':'fatal','error':str(e)[:80]}
            if rec.get('status')=='error':
                err.write(json.dumps(rec,separators=(',',':'))+'\n'); err.flush()
            out.write(json.dumps(rec,separators=(',',':'))+'\n')
            n+=1
            if n%2000==0:
                out.flush(); el=time.time()-t0; rate=n/el
                print(f'{n}/{len(todo)} {rate:.1f}/s eta {(len(todo)-n)/rate/60:.1f}m ok={sum(1 for _ in [])}',flush=True)
      out.flush()
    print('DONE',n,'elapsed',round(time.time()-t0,1),flush=True)

if __name__=='__main__': main()
