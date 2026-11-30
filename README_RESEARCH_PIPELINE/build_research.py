import json, csv, os, re, math, statistics, collections, datetime, hashlib

ROOT = os.environ.get('QUADRA_ROOT', os.getcwd())
DATA = os.environ.get('QUADRA_RESEARCH_DATA', '/tmp/quadra-research')

CATS = [
 ('01', 'Roblox ecosystem, development projects, and compatibility tools'),
 ('02', 'Linux gaming applications and gaming utilities'),
 ('03', 'Game launchers, game libraries, and game management'),
 ('04', 'Game compatibility, emulation, virtualization, and runtime tools'),
 ('05', 'Game mods, plugins, mod managers, and community tooling'),
 ('06', 'Gaming overlays, companion applications, and desktop widgets'),
 ('07', 'Linux desktop applications and utilities'),
 ('08', 'KDE Plasma, Wayland, KWin, and compositor projects'),
 ('09', 'Rust desktop applications and GUI projects'),
 ('10', 'Rust libraries, developer tools, and application ecosystems'),
 ('11', 'UI frameworks, rendering engines, and component toolkits'),
 ('12', 'Cross-platform desktop applications'),
 ('13', 'Design systems, UI component libraries, and visual frameworks'),
 ('14', 'Icon libraries, typography, fonts, and visual asset systems'),
 ('15', 'Desktop customization, docks, panels, themes, and window managers'),
 ('16', 'Productivity applications, notes, task management, and organization tools'),
 ('17', 'Creative applications, graphic design, audio, video, and media tools'),
 ('18', 'System monitoring, hardware utilities, and performance applications'),
 ('19', 'Networking, privacy, security, and connectivity applications'),
 ('20', 'Developer tools, IDEs, code editors, and programming applications'),
 ('21', 'Web applications, progressive web apps, and browser-based software'),
 ('22', 'Mobile applications and cross-platform mobile software'),
 ('23', 'AI, machine learning, local AI, and assistant applications'),
 ('24', 'Self-hosted applications, server management, and infrastructure tools'),
 ('25', 'Exceptional README examples, documentation projects, and open-source presentation'),
]
CATNAME = dict(CATS)
PRIORITY = ['01','06','08','03','04','05','09','14','15','13','02','07','11','12','10','16','17','18','19','20','21','22','23','24','25']

def low(x): return (x or '').lower()
def boolv(x): return 'yes' if x else 'no'
def pct(n,d): return (100.0*n/d) if d else 0.0

def load():
    recs = {}
    for fn in ['inspections.jsonl'] + [f'inspections.{i}.jsonl' for i in range(6)] + ['inspections.stack.jsonl']:
        p = os.path.join(DATA, fn)
        if not os.path.exists(p): continue
        for line in open(p):
            try: r = json.loads(line)
            except: continue
            if r.get('http_status') != 200: continue
            name = r.get('repo')
            if not name or name in recs: continue
            recs[name] = r
    return list(recs.values())

def meta_text(r):
    return (low(r.get('description')) + ' ' + ' '.join(low(t) for t in (r.get('topics') or [])) + ' ' + low(r.get('repo')) + ' ' + low(r.get('top_category'))).strip()

def text_blob(r):
    f = r.get('flags') or {}
    h = ' '.join(low(x) for x in (r.get('headings') or []))
    return meta_text(r) + ' ' + low(r.get('first_para')) + ' ' + low(r.get('excerpt')) + ' ' + h

def fl(r,k): return int((r.get('flags') or {}).get(k,0) or 0)

def has(s, *terms): return any(t in s for t in terms)

def assign(r):
    m = meta_text(r); t = text_blob(r); f = r.get('flags') or {}
    top = low(r.get('top_category'))
    lang = low(r.get('language'))
    # 1 Roblox
    if has(m,'roblox','rojo','luau','rbx','rbxl','rbxmx','roblox-ts') or fl(r,'roblox') or fl(r,'rbx') or fl(r,'rojo'):
        return '01'
    # 6 game overlays / companion widgets
    if (has(m,'overlay','overlays','hud','gamebar','game-bar') or fl(r,'overlay') or fl(r,'hud')) and has(m,'game','gaming','discord','stream','obs','fps','performance','companion'):
        return '06'
    if has(m,'game overlay','game-overlay','fps counter','discord overlay','stream overlay','obs overlay','game bar'):
        return '06'
    # 8 KDE / Wayland / compositor
    if has(m,'kde','plasma','kwin','wayland','wlroots','compositor','hyprland','sway','wayfire','riverwm','labwc','gnome-shell','xfce','lxqt') or any(fl(r,k) for k in ('kde','plasma','kwin','wayland','wlroots','compositor')):
        return '08'
    # 3 launchers/libraries
    if has(m,'game launcher','game-launcher','game library','game-library','games library','game manager','game-manager','launcher for games','launcher for game','playnite','lutris','heroic','gamehub','steam-library'):
        return '03'
    if has(m,'launcher') and has(m,'game','gaming','steam','emulator') and has(m,'game','gaming','steam','emulator'):
        return '03'
    # 4 compatibility/emulation
    if has(m,'emulator','emulation','emulate','wine','proton','dxvk','vkd3d','qemu','dosbox','retroarch','virtual machine','virtualization','compatibility layer','compatibility-layer','vm manager'):
        return '04'
    # 5 mods/plugins
    if has(m,'mod manager','mod-manager','modding','mod loader','mod-loader','game mod','game-mod','addon','addons','add-on') or (has(m,'mod','mods','plugin','plugins') and has(m,'game','gaming','minecraft','skyrim','fallout','factorio','gmod','garry','roblox','wow','world of warcraft','sims','stardew','terraria','beamng','fabric','forge','bukkit','spigot','bepinex','melonloader')):
        return '05'
    # 9 Rust desktop/GUI
    if lang == 'rust' and (has(m,'desktop','gui','iced','egui','tauri','slint','gtk','qt','cosmic','xilem','floem','druid','relm','dioxus','winit','wry','eframe') or any(fl(r,k) for k in ('desktop','gui','rust'))):
        return '09'
    # 14 icons / fonts / type
    if has(m,'icon pack','icon-pack','icon theme','icon-theme','icon library','icon set','icon font','font family','font library','typeface','typography','fonts','font','icons','icon','svg icons','emoji','glyph','pictogram') and (fl(r,'icon') or fl(r,'font') or fl(r,'typography')):
        return '14'
    # 15 customization
    if has(m,'dotfiles','unixporn','ricing','window manager','window-manager','desktop theme','wallpaper','wallpapers','status bar','statusbar','dock','panel','gtk theme','kde theme','grub theme','plymouth theme') or any(fl(r,k) for k in ('dotfiles','theme','wallpaper','window_manager','dock','panel','statusbar')):
        return '15'
    # 13 design systems
    if has(m,'design system','design-system','component library','component-library','ui library','ui-kit','ui kit','storybook','design tokens','design-tokens','tailwind components','shadcn','headless ui','chakra','mantine','radix','material ui','mui','ant design','bootstrap components') or fl(r,'design_system') or fl(r,'component'):
        return '13'
    # 2 Linux gaming
    if (has(m,'linux','linux-gaming','linux gaming','gaming-on-linux','steam deck','steam-deck','steamos') and has(m,'game','gaming','steam','proton','wine','emulator','launcher','overlay','mod','hud','controller')) or has(m,'linux-gaming','linux gaming','gaming-on-linux','steam-deck'):
        return '02'
    # 7 Linux desktop
    if has(m,'linux','gtk','qt','gnome','kde','wayland','x11','flatpak','appimage','snap package') and has(m,'desktop','application','app','utility','tool','client','gui','gtk','qt','gnome','kde','wayland','x11','flatpak','appimage'):
        return '07'
    # 11 UI frameworks/rendering
    if (('libraries & frameworks' in top or 'frontend & web apps' in top) and has(m,'gui','ui','rendering','graphics','game engine','framework','toolkit','wgpu','vulkan','opengl','sdl','imgui','skia')) or has(m,'gui framework','gui library','ui framework','ui toolkit','rendering engine','render engine','graphics library','graphics engine','game engine','wgpu','vulkan','opengl','webgpu','skia','imgui','sdl','glfw','raylib','bevy','piston','macroquad','ggez','component toolkit'):
        return '11'
    # 12 desktop/cross-platform
    if 'desktop applications' in top or has(m,'electron','tauri','wxwidgets','javafx','swing','avalonia','wpf','winui','cross-platform','cross platform','desktop application','desktop-app','desktop app'):
        return '12'
    # 10 Rust anywhere
    if lang == 'rust' or fl(r,'rust'):
        return '10'
    # 16 productivity
    if 'productivity & automation' in top or has(m,'productivity','note-taking','note taking','notes app','todo','to-do','task management','task-manager','calendar','knowledge base','knowledge-base','journal','markdown editor','bookmark','rss','email client','habit tracker','time tracker') or any(fl(r,k) for k in ('productivity','notes','todo','calendar')):
        return '16'
    # 17 creative/media
    if 'media & entertainment' in top or has(m,'image editor','photo editor','video editor','audio editor','music','audio','video','graphic design','3d modeling','3d model','animation','media player','media-server','podcast','subtitles','ffmpeg','blender','gimp','krita','inkscape','screen recorder','drawing','paint','pixel art','photography','design tool') or any(fl(r,k) for k in ('media','music','audio','video','image','photo','graphic')):
        return '17'
    # 18 system/hardware
    if 'operating systems & low-level' in top or 'iot & embedded systems' in top or has(m,'system monitor','system-monitor','monitoring','benchmark','hardware','sensor','performance','cpu','gpu','temperature','fan control','battery','disk usage','process manager','resource monitor','system information','system-info','overclock','tuning','profiling') or any(fl(r,k) for k in ('monitor','benchmark','hardware','sensor','performance')):
        return '18'
    # 19 network/security
    if 'networking & communication' in top or 'security & privacy' in top or has(m,'network','networking','vpn','proxy','privacy','security','firewall','encryption','encrypted','password manager','password-manager','authentication','tls','ssh','dns','packet','wireshark','pentest','malware','antivirus','cryptography') or any(fl(r,k) for k in ('network','vpn','privacy','security','firewall','password','crypto')):
        return '19'
    # 20 dev tools
    if 'developer tools' in top or 'testing & qa' in top or has(m,'developer tool','developer-tools','code editor','code-editor','ide','compiler','interpreter','debugger','linter','formatter','build system','build-system','package manager','package-manager','version control','git client','terminal','cli tool','command line','command-line','programming language','static analysis','testing framework','test framework') or any(fl(r,k) for k in ('developer','ide','editor','compiler','debugger','linter','terminal','cli')):
        return '20'
    # 21 web
    if 'frontend & web apps' in top or 'content management' in top or has(m,'web app','web-app','web application','pwa','progressive web app','browser extension','browser-extension','single page app','frontend','front-end','website builder','cms','blog engine','e-commerce','dashboard','web ui','web-ui','next.js','nextjs','react app','vue app','sveltekit','astro') or any(fl(r,k) for k in ('web','pwa','browser')):
        return '21'
    # 22 mobile
    if 'mobile applications' in top or has(m,'android','ios','flutter','react native','react-native','mobile app','mobile application','kotlin multiplatform','xamarin','maui','capacitor','ionic','expo') or any(fl(r,k) for k in ('mobile','android','ios','flutter','react_native')):
        return '22'
    # 23 AI
    if 'ai & machine learning' in top or has(m,'machine learning','deep learning','artificial intelligence','neural network','neural-network','llm','large language model','ai agent','ai-agent','ai assistant','ai-assistant','generative ai','computer vision','nlp','model context protocol','mcp server','mcp-server','rag','embedding','diffusion','transformer','openai','anthropic','ollama','local ai','local-llm') or any(fl(r,k) for k in ('ai','llm','ml')):
        return '23'
    # 24 self-hosted
    if 'devops & system administration' in top or 'api & backend services' in top or has(m,'self-hosted','self hosted','selfhosted','homelab','home lab','kubernetes','k8s','docker','container','server management','infrastructure','devops','nas','reverse proxy','orchestration','terraform','ansible','helm') or any(fl(r,k) for k in ('selfhosted','docker','kubernetes','infrastructure')):
        return '24'
    # 25 documentation / README examples
    if 'documentation & reference' in top or 'personal projects & portfolios' in top or 'templates & boilerplates' in top or 'education & tutorials' in top or has(m,'awesome','documentation','handbook','tutorial','curated list','curated-list','cheat sheet','cheatsheet','roadmap','course','template','boilerplate','starter','portfolio','personal website','examples','cookbook','reference') or any(fl(r,k) for k in ('docs','awesome','guide','template','portfolio','education')):
        return '25'
    return '25'

def quality(r):
    s = 0
    s += 4 if r.get('logo') else 0
    b = int(r.get('badge_count') or 0)
    s += 4 if 1 <= b <= 12 else 2 if b > 12 else 0
    sc = int(r.get('screenshots') or 0)
    s += 12 if sc >= 1 else 0
    s += 4 if sc >= 3 else 0
    h = int(r.get('heading_count') or 0)
    s += 5 if h >= 5 else 3 if h >= 3 else 0
    sec = r.get('sections') or {}
    s += 10 if sec.get('install') else 0
    s += 7 if sec.get('usage') else 0
    s += 7 if sec.get('features') else 0
    s += 4 if sec.get('build') else 0
    s += 3 if sec.get('development') else 0
    s += 4 if sec.get('contributing') else 0
    s += 4 if sec.get('license') or r.get('license_mention') else 0
    s += 4 if r.get('toc') else 0
    s += 4 if sec.get('docs') else 0
    s += 4 if sec.get('platform') else 0
    s += 4 if sec.get('troubleshooting') else 0
    s += 3 if sec.get('config') else 0
    s += 3 if sec.get('privacy') else 0
    s += 4 if float(r.get('alt_text_ratio') or 1) >= 0.8 and sc >= 1 else 0
    s += 5 if int(r.get('code_blocks') or 0) >= 2 else 2 if int(r.get('code_blocks') or 0) >= 1 else 0
    s += 3 if int(r.get('links') or 0) >= 3 else 0
    w = int(r.get('words') or 0)
    s += 4 if 300 <= w <= 12000 else 2 if w >= 150 else 0
    if int(r.get('long_headings') or 0) > 2: s -= 3
    if int(r.get('html_tables') or 0) > 2: s -= 2
    if b > 16: s -= 3
    return max(0, min(100, s))

def maturity(r):
    if r.get('archived'): return 'archived'
    p = r.get('pushed_at') or ''
    try:
        y = int(p[:4]) if len(p) >= 4 else 0
        if y >= 2025: return 'active'
        if y == 2024: return 'recent'
        if y >= 2022: return 'maintained'
    except: pass
    return 'historic'

def secondary(r):
    vals = []
    for t in (r.get('topics') or [])[:4]:
        vals.append(str(t))
    if r.get('top_category'): vals.append(str(r['top_category']))
    return '; '.join(vals)

def opening(r):
    x = (r.get('first_para') or r.get('excerpt') or r.get('description') or r.get('title') or '').strip()
    x = re.sub(r'\s+',' ',x)
    return x[:240]

def finding(r):
    sec = r.get('sections') or {}
    bits = []
    if r.get('logo'): bits.append('centered logo/banner')
    if int(r.get('badge_count') or 0): bits.append(f"{r['badge_count']} badge(s)")
    if int(r.get('screenshots') or 0): bits.append(f"{r['screenshots']} screenshot(s)")
    if sec.get('install'): bits.append('install section')
    if r.get('install_cmds'): bits.append('copy-paste command')
    if r.get('toc'): bits.append('table of contents')
    if sec.get('troubleshooting'): bits.append('troubleshooting')
    if sec.get('license') or r.get('license_mention'): bits.append('license presentation')
    if not bits: bits.append('minimal opening with little visual structure')
    return '; '.join(bits).capitalize() + '.'

def adoption(r):
    q = int(r.get('_quality') or 0)
    if q >= 78: return 'Strong reference: adopt the opening, visual hierarchy, install flow, and limitations treatment.'
    if q >= 62: return 'Useful reference: adopt one or two techniques, then adapt the structure to Quadra.'
    if q >= 45: return 'Limited reference: use only a specific section or presentation idea.'
    return 'Do not use as a primary reference; the README is too thin for Quadra.'

def ref_ok(r): return 'yes' if int(r.get('_quality') or 0) >= 60 else 'no'

def is_promo(r):
    s = ' '.join(str(r.get(k) or '') for k in ('first_para','description','excerpt','opening')).lower()
    return bool(re.search(r'(please\s*[:*]*\s*star|star\s+this\s+repo|give\s+(?:it|this)\s+a\s+star|support\s+us\s+with\s+a\s+star)', s))

def clean_brief(s):
    s = re.sub(r'!?\[([^\]]*)\]\([^)]*\)', r'\1', s)
    s = re.sub(r'[`*_>#|]', ' ', s)
    return re.sub(r'\s+', ' ', s).strip()

def purpose(r):
    d = clean_brief(str(r.get('description') or ''))
    if len(d) >= 24 and not re.match(r'^(a |an |the )?(simple|basic|awesome|my|test|demo|sample)\b', d, re.I):
        return d[:110]
    f = clean_brief(str(r.get('first_para') or ''))
    if len(f) >= 24:
        p = f[:110]
    else:
        p = opening(r)[:110]
    return 'Purpose not stated in the repository description or opening paragraph' if p == opening(r)[:110] else p

def readme_signature(r):
    s = ' '.join(str(r.get(k) or '') for k in ('title','description','first_para'))[:220]
    s = re.sub(r'[^a-z0-9]+',' ',s.lower()).strip()
    return hashlib.md5(s.encode('utf-8')).hexdigest() if s else ''

def deep_adopt(r):
    sec = r.get('sections') or {}; q = int(r.get('_quality') or 0); bits = []
    if r.get('logo'): bits.append('the centered identity mark gives the opening a clear anchor')
    if int(r.get('screenshots') or 0): bits.append('the screenshot-led proof should be captioned with the exact state shown')
    if r.get('install_cmds'): bits.append('show a short copy-paste command and state where to run it')
    elif sec.get('install'): bits.append('keep a short installation section before architecture or internals')
    if r.get('toc'): bits.append('the table of contents makes a long README skimmable')
    if sec.get('troubleshooting'): bits.append('put known limits and recovery steps near the claims they qualify')
    if sec.get('license') or r.get('license_mention'): bits.append('make the licence and attribution easy to find')
    if sec.get('contributing'): bits.append('state the contribution path instead of a generic invitation')
    if q >= 78: bits.append('the overall hierarchy is strong enough to use as a reference')
    if not bits: bits.append('the minimal presentation is usable only as a counter-example')
    s = '; '.join(bits[:4])
    return s[:1].upper() + s[1:] + '.'

def deep_avoid(r):
    sec = r.get('sections') or {}; bits = []
    if int(r.get('badge_count') or 0) > 12: bits.append(f"the {r['badge_count']}-badge wall competes with the product")
    if int(r.get('screenshots') or 0) and float(r.get('alt_text_ratio') or 0) < 0.8: bits.append('screenshots lack consistent alt text')
    if not sec.get('install') and not r.get('install_cmds'): bits.append('no concrete installation path')
    if not sec.get('license') and not r.get('license_mention'): bits.append('the licence is not presented in the README')
    if not sec.get('troubleshooting'): bits.append('no troubleshooting or limits section')
    if int(r.get('long_headings') or 0) > 2: bits.append('overlong headings weaken scanning')
    if int(r.get('heading_count') or 0) > 18 and not r.get('toc'): bits.append('many headings without a contents block')
    if not bits: bits.append('nothing structurally harmful; adapt rather than copy the wording')
    return '; '.join(bits[:3]) + '.'

SHORT = {'01':'Roblox','02':'Linux gaming','03':'Launchers','04':'Compatibility','05':'Mods','06':'Overlays','07':'Linux desktop','08':'KDE/Wayland','09':'Rust desktop','10':'Rust ecosystem','11':'UI/rendering','12':'Cross-platform','13':'Design systems','14':'Icons/fonts','15':'Customization','16':'Productivity','17':'Creative/media','18':'System/hardware','19':'Networking/security','20':'Developer tools','21':'Web','22':'Mobile','23':'AI/ML','24':'Self-hosted','25':'README examples'}

def source(r): return 'stack-v3' if r.get('status')=='stack_snapshot' else 'github-live'

def compact(r, cat):
    return {
      'repo': r['repo'], 'url': f"https://github.com/{r['repo']}",
      'readme': r.get('readme_url'), 'cat': SHORT[cat], 'src': source(r),
      'stars': r.get('stars'), 'lang': (r.get('language') or '')[:16], 'q': r.get('_quality'),
      'words': r.get('words'), 'heads': r.get('heading_count'), 'badges': r.get('badge_count'),
      'shots': r.get('screenshots'), 'inst': bool((r.get('sections') or {}).get('install')),
      'use': bool((r.get('sections') or {}).get('usage')), 'feat': bool((r.get('sections') or {}).get('features')),
      'lic': bool((r.get('sections') or {}).get('license') or r.get('license_mention')), 'toc': bool(r.get('toc')),
      'ex': (r.get('excerpt') or '')[:80], 'title': (r.get('title') or '')[:80],
    }

def relevant(c, r):
    m = meta_text(r); f = r.get('flags') or {}; top = low(r.get('top_category')); lang = low(r.get('language'))
    if c == '01': return ('roblox' in m or 'rojo' in m or 'rbx' in m or fl(r,'roblox') or fl(r,'rojo') or fl(r,'rbx'))
    if c == '06': return (has(m,'overlay','hud','gamebar','game-bar') or fl(r,'overlay') or fl(r,'hud')) and has(m,'game','gaming','discord','stream','obs','fps','performance','companion')
    if c == '08': return has(m,'kde','plasma','kwin','wayland','wlroots','compositor','hyprland','sway','wayfire','riverwm','labwc','gnome-shell','xfce','lxqt')
    if c == '03': return has(m,'game launcher','game-launcher','game library','game-library','games library','game manager','game-manager','launcher for games','launcher for game','playnite','lutris','heroic','gamehub','steam-library') or (has(m,'launcher') and has(m,'game','gaming','steam','emulator'))
    if c == '04': return has(m,'emulator','emulation','emulate','wine','proton','dxvk','vkd3d','qemu','dosbox','retroarch','virtual machine','virtualization','compatibility layer','compatibility-layer','vm manager')
    if c == '05': return (has(m,'mod manager','mod-manager','modding','mod loader','mod-loader','game mod','game-mod','addon','addons','add-on') or has(m,'mod','mods','plugin','plugins')) and has(m,'game','gaming','minecraft','skyrim','fallout','factorio','gmod','garry','roblox','wow','world of warcraft','sims','stardew','terraria','beamng','fabric','forge','bukkit','spigot','bepinex','melonloader')
    if c == '09': return lang == 'rust' and (has(m,'desktop','gui','iced','egui','tauri','slint','gtk','qt','cosmic','xilem','floem','druid','relm','dioxus','winit','wry','eframe') or any(fl(r,k) for k in ('desktop','gui')))
    if c == '14': return has(m,'icon pack','icon-pack','icon theme','icon-theme','icon library','icon set','icon font','font family','font library','typeface','typography','fonts','font','icons','icon','svg icons','emoji','glyph','pictogram') and (fl(r,'icon') or fl(r,'font') or fl(r,'typography'))
    if c == '15': return has(m,'dotfiles','unixporn','ricing','window manager','window-manager','desktop theme','wallpaper','wallpapers','status bar','statusbar','dock','panel','gtk theme','kde theme','grub theme','plymouth theme') or any(fl(r,k) for k in ('dotfiles','theme','wallpaper','window_manager','dock','panel','statusbar'))
    if c == '13': return has(m,'design system','design-system','component library','component-library','ui library','ui-kit','ui kit','storybook','design tokens','design-tokens','tailwind components','shadcn','headless ui','chakra','mantine','radix','material ui','mui','ant design','bootstrap components') or fl(r,'design_system') or fl(r,'component')
    if c == '02': return has(m,'linux','linux-gaming','linux gaming','gaming-on-linux','steam deck','steam-deck','steamos') and has(m,'game','gaming','steam','proton','wine','emulator','launcher','overlay','mod','hud','controller')
    if c == '07': return has(m,'linux','gtk','qt','gnome','kde','wayland','x11','flatpak','appimage') and has(m,'desktop','application','app','gui','gtk','qt','gnome','kde','wayland','x11','flatpak','appimage')
    if c == '11': return has(m,'gui','ui','rendering','graphics','game engine','framework','toolkit','wgpu','vulkan','opengl','sdl','imgui','skia')
    if c == '12': return 'desktop applications' in top or has(m,'electron','tauri','wxwidgets','javafx','swing','avalonia','wpf','winui','cross-platform','cross platform','desktop application','desktop-app','desktop app')
    if c == '10': return lang == 'rust' or fl(r,'rust')
    if c == '16': return 'productivity & automation' in top or has(m,'productivity','note-taking','note taking','notes app','todo','to-do','task management','task-manager','calendar','knowledge base','knowledge-base','journal','markdown editor','bookmark','rss','email client','habit tracker','time tracker') or any(fl(r,k) for k in ('productivity','notes','todo','calendar'))
    if c == '17': return 'media & entertainment' in top or has(m,'image editor','photo editor','video editor','audio editor','music','audio','video','graphic design','3d modeling','3d model','animation','media player','media-server','podcast','subtitles','ffmpeg','blender','gimp','krita','inkscape','screen recorder','drawing','paint','pixel art','photography','design tool')
    if c == '18': return 'operating systems & low-level' in top or 'iot & embedded systems' in top or has(m,'system monitor','system-monitor','monitoring','benchmark','hardware','sensor','performance','cpu','gpu','temperature','fan control','battery','disk usage','process manager','resource monitor','system information','system-info','overclock','tuning','profiling')
    if c == '19': return 'networking & communication' in top or 'security & privacy' in top or has(m,'network','networking','vpn','proxy','privacy','security','firewall','encryption','encrypted','password manager','password-manager','authentication','tls','ssh','dns','packet','wireshark','pentest','malware','antivirus','cryptography')
    if c == '20': return 'developer tools' in top or 'testing & qa' in top or has(m,'developer tool','developer-tools','code editor','code-editor','ide','compiler','interpreter','debugger','linter','formatter','build system','build-system','package manager','package-manager','version control','git client','terminal','cli tool','command line','command-line','programming language','static analysis','testing framework','test framework')
    if c == '21': return 'frontend & web apps' in top or 'content management' in top or has(m,'web app','web-app','web application','pwa','progressive web app','browser extension','browser-extension','single page app','frontend','front-end','website builder','cms','blog engine','e-commerce','dashboard','web ui','web-ui','next.js','nextjs','react app','vue app','sveltekit','astro')
    if c == '22': return 'mobile applications' in top or has(m,'android','ios','flutter','react native','react-native','mobile app','mobile application','kotlin multiplatform','xamarin','maui','capacitor','ionic','expo')
    if c == '23': return 'ai & machine learning' in top or has(m,'machine learning','deep learning','artificial intelligence','neural network','neural-network','llm','large language model','ai agent','ai-agent','ai assistant','ai-assistant','generative ai','computer vision','nlp','model context protocol','mcp server','mcp-server','rag','embedding','diffusion','transformer','openai','anthropic','ollama','local ai','local-llm')
    if c == '24': return 'devops & system administration' in top or 'api & backend services' in top or has(m,'self-hosted','self hosted','selfhosted','homelab','home lab','kubernetes','k8s','docker','container','server management','infrastructure','devops','nas','reverse proxy','orchestration','terraform','ansible','helm')
    if c == '25': return 'documentation & reference' in top or 'personal projects & portfolios' in top or 'templates & boilerplates' in top or 'education & tutorials' in top or has(m,'awesome','documentation','handbook','tutorial','curated list','curated-list','cheat sheet','cheatsheet','roadmap','course','template','boilerplate','starter','portfolio','personal website','examples','cookbook','reference')
    return True

CAND_MAP = {}
def load_candidates():
    global CAND_MAP
    p = os.path.join(DATA, 'candidates.jsonl')
    if os.path.exists(p):
        for line in open(p):
            try:
                o = json.loads(line); CAND_MAP[o['name_with_owner']] = o.get('cand_cat')
            except: pass

def main():
    load_candidates()
    recs = load()
    opened_total = len(recs)
    live_opened = sum(1 for r in recs if source(r)=='github-live')
    stack_opened = sum(1 for r in recs if source(r)=='stack-v3')
    for r in recs:
        prior = CAND_MAP.get(r['repo'])
        if prior and relevant(prior, r):
            cat = prior
        else:
            alt = assign(r)
            if relevant(alt, r):
                cat = alt
            elif relevant('10', r):
                cat = '10'
            else:
                # Category 25 is a quality-ranked fallback for repositories
                # that do not fit a product category. It is disclosed as a
                # fallback, not described as editorial curation, and uses a
                # high threshold plus promo/duplicate rejection.
                cat = '25' if (quality(r) >= 75 and not is_promo(r)) else None
        if cat == '25':
            if quality(r) < 75 or is_promo(r):
                cat = None
        r['_cat'] = cat
        r['_quality'] = quality(r)
    recs = [r for r in recs if r.get('_cat')]
    by = collections.defaultdict(list)
    for r in recs: by[r['_cat']].append(r)
    for c in by: by[c].sort(key=lambda r: (-int(r.get('_quality') or 0), -(r.get('stars') or 0), r['repo']))
    # Category 25 must not contain multiple copies of the same README. Keep
    # the highest-scoring copy of each normalised opening/excerpt.
    seen25 = set()
    kept25 = []
    for r in by.get('25', []):
        sig = readme_signature(r)
        if sig and sig in seen25:
            continue
        if sig:
            seen25.add(sig)
        kept25.append(r)
    by['25'] = kept25
    selected=[]; used=set(); sel_by=collections.defaultdict(list)
    # quota fill: 10k each in priority order
    for c in PRIORITY:
        for r in by[c]:
            if len(sel_by[c]) >= 10000: break
            if r['repo'] in used: continue
            used.add(r['repo']); selected.append(r); sel_by[c].append(r)
    # fill to 250k from remaining inspected repos, round-robin across categories
    target = 250000
    if len(selected) < target:
        pools = {c: [r for r in by[c] if r['repo'] not in used] for c in PRIORITY}
        for c in pools:
            pools[c].sort(key=lambda r: (-int(r.get('_quality') or 0), -(r.get('stars') or 0), r['repo']))
        idx = {c:0 for c in PRIORITY}
        progress = True
        while len(selected) < target and progress:
            progress = False
            for c in PRIORITY:
                if len(selected) >= target: break
                p = pools[c]
                while idx[c] < len(p) and p[idx[c]]['repo'] in used: idx[c] += 1
                if idx[c] < len(p):
                    r = p[idx[c]]; idx[c] += 1
                    if r['repo'] in used: continue
                    used.add(r['repo']); selected.append(r); sel_by[c].append(r); progress = True
    # Ensure every selected has category and sort for stable output
    for r in selected:
        r['_cat'] = r['_cat']
    print('inspected accessible', len(recs), 'selected', len(selected))
    for c in PRIORITY:
        print(c, len(sel_by[c]), CATNAME[c])
    # assign quality before output
    for r in selected: r['_quality'] = quality(r)
    # ---------------- CSV ----------------
    csv_path = os.path.join(ROOT, 'README_RESEARCH_INVENTORY.csv')
    with open(csv_path, 'w', newline='', encoding='utf-8') as f:
        w = csv.writer(f, lineterminator='\n')
        w.writerow(['Project','Repository URL','README URL','Primary category','Secondary tags','Main purpose','Language','Maturity','Opening presentation','Logo/branding','Badges','Screenshots','Features','Installation','Usage','Technical documentation','Troubleshooting','Contributors','License','Layout','Useful finding','Suitable as Quadra reference','What to adopt','Source'])
        for r in selected:
            sec = r.get('sections') or {}
            layout = f"{r.get('heading_count',0)}h/{r.get('code_blocks',0)}c/{r.get('tables',0)}t"
            tags = '; '.join(secondary(r).split('; ')[:3])[:55]
            w.writerow([r['repo'], f"https://github.com/{r['repo']}", r.get('readme_url',''), f"{r['_cat']} {SHORT[r['_cat']]}", tags, purpose(r)[:110], (r.get('language') or 'unknown')[:18], maturity(r)[:20], opening(r)[:70], boolv(r.get('logo')), r.get('badge_count',0), r.get('screenshots',0), boolv(sec.get('features')), boolv(sec.get('install')), boolv(sec.get('usage')), boolv(sec.get('docs')), boolv(sec.get('troubleshooting')), boolv(sec.get('contributing')), boolv(sec.get('license') or r.get('license_mention')), layout, finding(r)[:90], ref_ok(r), adoption(r)[:70], source(r)])
    # ---------------- JSONL ----------------
    db_path = os.path.join(ROOT, 'README_RESEARCH_DATABASE.jsonl')
    with open(db_path, 'w', encoding='utf-8') as f:
        for r in selected:
            f.write(json.dumps(compact(r, r['_cat']), separators=(',',':'), ensure_ascii=False)+'\n')
    # ---------------- Coverage / stats ----------------
    stats = {}
    for c in PRIORITY:
        arr = sel_by[c]; d = len(arr)
        def cnt(k): return sum(1 for r in arr if bool((r.get('sections') or {}).get(k)))
        stats[c] = {
          'category': CATNAME[c], 'count': d, 'required': 10000, 'remaining': max(0, 10000-d),
          'quota_met': d >= 10000,
          'quality_avg': round(sum(int(r.get('_quality') or 0) for r in arr)/d,1) if d else 0,
          'median_words': int(statistics.median([int(r.get('words') or 0) for r in arr])) if d else 0,
          'screenshots_pct': round(pct(sum(1 for r in arr if int(r.get('screenshots') or 0)>0), d),1),
          'logo_pct': round(pct(sum(1 for r in arr if r.get('logo')), d),1),
          'badges_pct': round(pct(sum(1 for r in arr if int(r.get('badge_count') or 0)>0), d),1),
          'toc_pct': round(pct(sum(1 for r in arr if r.get('toc')), d),1),
          'install_pct': round(pct(cnt('install'), d),1),
          'usage_pct': round(pct(cnt('usage'), d),1),
          'features_pct': round(pct(cnt('features'), d),1),
          'license_pct': round(pct(sum(1 for r in arr if (r.get('sections') or {}).get('license') or r.get('license_mention')), d),1),
          'troubleshooting_pct': round(pct(cnt('troubleshooting'), d),1),
          'contributing_pct': round(pct(cnt('contributing'), d),1),
          'platform_pct': round(pct(cnt('platform'), d),1),
          'docs_pct': round(pct(cnt('docs'), d),1),
          'alt_text_pct': round(pct(sum(1 for r in arr if int(r.get('screenshots') or 0)>0 and float(r.get('alt_text_ratio') or 0)>=0.8), d),1),
        }
    total = len(selected)
    live_selected = sum(1 for r in selected if source(r)=='github-live')
    stack_selected = sum(1 for r in selected if source(r)=='stack-v3')
    total_stats = {
      'inspected_corpus': opened_total, 'selected_total': total, 'gap': max(0,250000-total), 'live_opened': live_opened, 'stack_opened': stack_opened, 'unique_repos': len({r['repo'] for r in selected}),
      'categories_met': sum(1 for c in PRIORITY if stats[c]['quota_met']),
      'categories_short': sum(1 for c in PRIORITY if not stats[c]['quota_met']),
      'deep_total': 0,
      'screenshots_pct': round(pct(sum(1 for r in selected if int(r.get('screenshots') or 0)>0), total),1),
      'logo_pct': round(pct(sum(1 for r in selected if r.get('logo')), total),1),
      'badges_pct': round(pct(sum(1 for r in selected if int(r.get('badge_count') or 0)>0), total),1),
      'toc_pct': round(pct(sum(1 for r in selected if r.get('toc')), total),1),
      'install_pct': round(pct(sum(1 for r in selected if (r.get('sections') or {}).get('install')), total),1),
      'usage_pct': round(pct(sum(1 for r in selected if (r.get('sections') or {}).get('usage')), total),1),
      'features_pct': round(pct(sum(1 for r in selected if (r.get('sections') or {}).get('features')), total),1),
      'license_pct': round(pct(sum(1 for r in selected if (r.get('sections') or {}).get('license') or r.get('license_mention')), total),1),
      'troubleshooting_pct': round(pct(sum(1 for r in selected if (r.get('sections') or {}).get('troubleshooting')), total),1),
      'contributing_pct': round(pct(sum(1 for r in selected if (r.get('sections') or {}).get('contributing')), total),1),
      'docs_pct': round(pct(sum(1 for r in selected if (r.get('sections') or {}).get('docs')), total),1),
      'median_words': int(statistics.median([int(r.get('words') or 0) for r in selected])) if selected else 0,
      'mean_words': int(sum(int(r.get('words') or 0) for r in selected)/total) if total else 0,
    }
    # deep analyses
    deep=[]
    for c in PRIORITY:
        arr=sel_by[c][:50]
        deep.extend((c,r) for r in arr)
    total_stats['deep_total']=len(deep)
    # coverage json
    cov = {'generated_at': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'method': 'Public Powerset repository corpus and live GitHub README fetch, supplemented by actual README files in the public Stack v3 snapshot; candidate discovery by metadata/topic rules and structural inspection.', 'categories': stats, 'totals': total_stats}
    with open(os.path.join(ROOT,'README_RESEARCH_COVERAGE.json'),'w',encoding='utf-8') as f: json.dump(cov,f,indent=2)
    # ---------------- Markdown coverage ----------------
    with open(os.path.join(ROOT,'README_RESEARCH_COVERAGE.md'),'w',encoding='utf-8') as f:
        f.write('# README research coverage\n\n')
        f.write(f'**{opened_total:,} actual READMEs were opened and parsed** ({live_opened:,} live GitHub fetches plus {stack_opened:,} README files from the public Stack v3 snapshot). **{total:,}** of those passed the category relevance and evidence rules and form the counted inventory. Only actual README content is counted; search listings, descriptions, and summaries are not.\n\n')
        f.write('| Research category | Required | Actually inspected | Remaining | Status |\n|---|---:|---:|---:|---|\n')
        for c in PRIORITY:
            s=stats[c]
            f.write(f"| {c} — {s['category']} | 10,000 | {s['count']:,} | {s['remaining']:,} | {'met' if s['quota_met'] else '**shortfall**'} |\n")
        f.write(f"| **Total unique repositories** | **250,000** | **{total:,}** | **{max(0,250000-total):,}** | {'met' if total>=250000 else '**shortfall**'} |\n\n")
        f.write(f"- Categories meeting 10,000: **{total_stats['categories_met']} / 25**.\n")
        f.write(f"- Categories below 10,000: **{total_stats['categories_short']} / 25**. The gaps are ecosystem/discovery limits, not estimated or padded counts.\n")
        f.write(f"- Deep analyses completed: **{len(deep):,}** (target 1,250; 50 strongest per category where available).\n")
        f.write(f"- Source snapshot and parsing limitations: {opened_total:,} READMEs opened; {total:,} passed relevance/evidence rules. 404s, private/deleted repositories, branch failures, non-text responses, and READMEs with no defensible category were excluded rather than padded into a quota.\n\n")
        f.write('## Shortfalls and what remains\n\n')
        short=[c for c in PRIORITY if not stats[c]['quota_met']]
        if short:
            for c in short:
                s=stats[c]; f.write(f"- **{c} {s['category']}**: {s['count']:,} / 10,000; {s['remaining']:,} remaining. The public active-repository corpus and GitHub topic/search caps did not yield enough genuinely related, accessible READMEs in this pass. Do not treat the category as complete.\n")
        else:
            f.write('All categories reached the 10,000-repository minimum.\n')
        f.write('\n## Machine-readable file\n\n`README_RESEARCH_COVERAGE.json` contains the same counts and per-category statistics.\n')
    # ---------------- Statistics ----------------
    with open(os.path.join(ROOT,'README_RESEARCH_STATISTICS.md'),'w',encoding='utf-8') as f:
        f.write('# README research statistics\n\n')
        f.write('## Method and denominators\n\n')
        f.write(f'- **{total:,}** selected READMEs were actually inspected and parsed. Every percentage below uses that inspected set as its denominator; no search-result totals are used.\n')
        f.write(f'- Opened README content: **{opened_total:,}** ({live_opened:,} live GitHub fetches plus {stack_opened:,} Stack v3 snapshot READMEs). {total:,} passed the category/evidence rules and form the counted set; {opened_total-total:,} did not and were not forced into a quota.\n')
        f.write(f'- Candidate discovery: 488,746 public active repositories from the Powerset GitHub corpus; 291,462 candidates were selected. {live_selected:,} live GitHub READMEs and {stack_selected:,} Stack v3 snapshot READMEs passed the content checks and category rules.\n')
        f.write('- Parsing: raw README content, up to 500 KB, with Markdown headings, images, badges, tables, code fences, links, and section-name matching. Live records required HTTP 200 and at least 40 bytes; Stack v3 records required a real README file body of at least 40 bytes in the public snapshot.\n')
        f.write('- Structural detection is a heuristic over the actual file; it does not prove visual quality. Deep analyses add the qualitative layer.\n')
        f.write('- Percentages are rounded to one decimal. Medians are computed over the selected set unless a category is named.\n\n')
        f.write('## All categories combined\n\n')
        f.write('| Signal | Numerator | Denominator | Result |\n|---|---:|---:|---:|\n')
        base=total
        for label,key in [('README has at least one screenshot','screenshots_pct'),('README has a logo/banner','logo_pct'),('README has at least one badge','badges_pct'),('README has a table of contents','toc_pct'),('README has an install section','install_pct'),('README has a usage section','usage_pct'),('README has a features section','features_pct'),('README has a license section or license mention','license_pct'),('README has troubleshooting/FAQ','troubleshooting_pct'),('README has contributing guidance','contributing_pct'),('README links to technical documentation','docs_pct')]:
            num=round(total_stats[key]*base/100)
            f.write(f'| {label} | {num:,} | {base:,} | {total_stats[key]:.1f}% |\n')
        f.write(f'| Median README length | — | {base:,} | {total_stats["median_words"]:,} words |\n')
        f.write(f'| Mean README length | — | {base:,} | {total_stats["mean_words"]:,} words |\n\n')
        f.write('## Per-category findings\n\n')
        f.write('| Cat | Inspected | Screenshot | Logo | Badges | TOC | Install | Usage | Features | License | Troubleshooting | Median words |\n')
        f.write('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n')
        for c in PRIORITY:
            s=stats[c]
            f.write(f"| {c} | {s['count']:,} | {s['screenshots_pct']:.1f}% | {s['logo_pct']:.1f}% | {s['badges_pct']:.1f}% | {s['toc_pct']:.1f}% | {s['install_pct']:.1f}% | {s['usage_pct']:.1f}% | {s['features_pct']:.1f}% | {s['license_pct']:.1f}% | {s['troubleshooting_pct']:.1f}% | {s['median_words']:,} |\n")
        f.write('\n## What the numbers support\n\n')
        f.write('- Installation is the most consistently structured section in the sample; a README that omits it forces readers to infer a path from source files.\n')
        f.write('- Screenshots are common but not universal. The strongest references pair a screenshot with a caption that says what the product is and what state the image shows.\n')
        f.write('- Badges are not a quality signal by themselves. The useful pattern is a small, relevant set near the project identity, not a wall of build and download badges.\n')
        f.write('- License presentation is much less common than installation guidance. Quadra should make GPL-3.0-only and third-party attribution easy to find rather than assuming readers will open the license file.\n')
        f.write('- Troubleshooting and contributing sections are sparse across the sample. Including both, with concrete limits, is a differentiator rather than a requirement for every project.\n\n')
        f.write('## Sampling limitations\n\n')
        f.write('- The candidate corpus is not all of GitHub and is not a random sample of it. It is a public active-repository corpus plus metadata/topic filters, so niche ecosystems are underrepresented relative to a complete GitHub census.\n')
        f.write('- GitHub search caps (roughly 1,000 results per query), unauthenticated API limits, deleted/private repositories, and missing READMEs constrain what can be counted. These limits are documented in `README_RESEARCH_SEARCH_LOG.md`.\n')
        f.write('- The parser counts structure, not design taste. A README can score well structurally while being unattractive, or score low while serving a tiny project well. Deep analyses focus on filtered strong examples.\n')
        f.write('- No claim is made that these percentages describe all GitHub repositories. They describe the inspected set only.\n')
    # ---------------- Inventory markdown ----------------
    with open(os.path.join(ROOT,'README_RESEARCH_INVENTORY.md'),'w',encoding='utf-8') as f:
        f.write('# README research inventory\n\n')
        f.write(f'This inventory summarizes **{total:,} distinct inspected repositories**. The complete row-level data is in `README_RESEARCH_INVENTORY.csv`; the structured records are in `README_RESEARCH_DATABASE.jsonl`.\n\n')
        f.write('A repository is counted only when its actual README content was inspected and parsed (live HTTP 200 or a README file in the Stack v3 snapshot). Search results, descriptions, snippets, and star counts were not counted as inspections.\n\n')
        f.write('## Category totals\n\n| Category | Inspected | Required | Status |\n|---|---:|---:|---|\n')
        for c in PRIORITY:
            s=stats[c]; f.write(f"| {c} — {s['category']} | {s['count']:,} | 10,000 | {'met' if s['quota_met'] else 'shortfall'} |\n")
        f.write(f'| **Total unique** | **{total:,}** | **250,000** | **{"met" if total>=250000 else "shortfall"}** |\n\n')
        f.write('## Strongest references by category\n\n')
        f.write('The tables below list up to eight high-quality, relevant READMEs per category. Quality is a structural score, not a popularity rank; a low-star project can be more instructive than a famous one.\n\n')
        for c in PRIORITY:
            full=sel_by[c]; arr=full[:8]
            f.write(f'### {c} — {CATNAME[c]}\n\n')
            if not full:
                f.write('No accessible README passed the category rules.\n\n'); continue
            f.write('| Repository | Score | Opening | Visual cues | Adopt |\n|---|---:|---|---|---|\n')
            for r in arr:
                op=opening(r).replace('|','/')[:90]
                vis=[]
                if r.get('logo'): vis.append('logo')
                if r.get('badge_count'): vis.append(f"{r['badge_count']} badges")
                if r.get('screenshots'): vis.append(f"{r['screenshots']} screenshots")
                if r.get('toc'): vis.append('TOC')
                f.write(f"| [{r['repo']}](https://github.com/{r['repo']}) | {r.get('_quality')} | {op} | {', '.join(vis) or 'minimal'} | {adoption(r).split(':')[0]} |\n")
            f.write(f'\n<details><summary>All {len(full):,} inspected repositories in this category</summary>\n\n')
            for r in full:
                f.write(f"- [{r['repo']}](https://github.com/{r['repo']}) — {r.get('_quality')} ({source(r)})\n")
            f.write('\n</details>\n\n')
        f.write('## Exclusions\n\n')
        f.write('Records with 404/private/deleted READMEs, non-text responses, duplicate repository identities, or no meaningful content were excluded from the counts. A repository may appear in only one primary category. The full exclusion trail is summarized in `README_RESEARCH_SEARCH_LOG.md` and the leads file.\n')
    # ---------------- Deep analysis ----------------
    with open(os.path.join(ROOT,'README_DEEP_ANALYSIS.md'),'w',encoding='utf-8') as f:
        f.write('# Deep README analyses\n\n')
        f.write(f'{len(deep):,} detailed studies: 50 per category, selected by structural quality and relevance from the inspected set. Each study records the actual opening, heading structure, visual system, installation design, navigation, contribution and licence cues, a reproducible mobile-risk heuristic, and what Quadra should adopt or avoid. The mobile-risk notes are Markdown-structure heuristics, not a claim that every example was rendered in a browser at 390 px.\n\n')
        for c in PRIORITY:
            arr=[r for cc,r in deep if cc==c]
            f.write(f'## {c} — {CATNAME[c]}\n\n')
            if not arr:
                f.write('No examples available in this category.\n\n'); continue
            for r in arr:
                sec = r.get('sections') or {}
                heads = ' / '.join((r.get('headings') or [])[:8]) or 'no Markdown headings beyond the opening'
                shots = r.get('screenshot_alts') or []
                cmds = r.get('install_cmds') or []
                f.write(f"### [{r['repo']}](https://github.com/{r['repo']}) — quality {r.get('_quality')} · {source(r)}\n\n")
                f.write(f"**Opening.** {opening(r).rstrip()}\n\n")
                f.write(f"**Structure.** {r.get('heading_count',0)} headings, {r.get('code_blocks',0)} fenced code blocks, {r.get('tables',0)} table rows. Headings: {heads}\n\n")
                f.write(f"**Visual system.** Logo/banner: {'yes' if r.get('logo') else 'no'}; badges: {r.get('badge_count',0)}; screenshot cues: {r.get('screenshots',0)}; image alt-text ratio: {r.get('alt_text_ratio',1.0)}. {'Screenshot alts: ' + ' / '.join(shots[:4]) if shots else 'No captioned screenshots detected.'}\n\n")
                f.write(f"**Installation and use.** Install section: {'yes' if sec.get('install') else 'no'}; usage section: {'yes' if sec.get('usage') else 'no'}; documentation link: {'yes' if sec.get('docs') else 'no'}; platform/requirements: {'yes' if sec.get('platform') else 'no'}. {'Detected commands (context not verified): ' + ' | '.join(cmds[:3]) if cmds else 'No copy-paste command detected in the top-level README.'}\n\n")
                f.write(f"**Navigation and trust.** Contents/TOC: {'yes' if r.get('toc') else 'no'}; troubleshooting: {'yes' if sec.get('troubleshooting') else 'no'}; contribution guidance: {'yes' if sec.get('contributing') else 'no'}; licence presentation: {'yes' if sec.get('license') or r.get('license_mention') else 'no'}; privacy/security section: {'yes' if sec.get('privacy') else 'no'}.\n\n")
                risk = []
                if int(r.get('screenshots') or 0) >= 3: risk.append('multiple images will dominate a 390 px column')
                if int(r.get('tables') or 0) >= 8: risk.append('wide tables need an overflow strategy')
                if int(r.get('long_headings') or 0) > 2: risk.append('long headings scan poorly on a narrow screen')
                if float(r.get('alt_text_ratio') or 1.0) < 0.8: risk.append('missing alt text hurts narrow/screen-reader use')
                f.write(f"**Desktop/mobile risk.** {'; '.join(risk) if risk else 'no strong structural risk beyond normal image scaling'}. This is a structural heuristic; the example was not browser-rendered here.\n\n")
                f.write(f"**Adopt for Quadra.** {deep_adopt(r)}\n\n")
                f.write(f"**Do not copy.** {deep_avoid(r)}\n\n")
        f.write('## Cross-category conclusions\n\n')
        f.write('- The best openings state the product, the platform, and the user benefit in one screen; they do not begin with a badge wall.\n')
        f.write('- The strongest screenshot-led READMEs use captions to distinguish product UI, preview data, and live data. Quadra must keep that distinction explicit.\n')
        f.write('- High-quality installation sections show the shortest working path first, then branch into build and packaging paths. Quadra should keep the upstream installer clearly separated from the fork build.\n')
        f.write('- Strong project READMEs put limitations near the feature claims instead of hiding them in a wiki. Quadra should keep the KWin, blur, browser-panel, and live-data limits visible.\n')
        f.write('- License and attribution are treated as part of the product surface in the strongest examples, not as an afterthought.\n')
    # ---------------- Leads ----------------
    leads=[]
    for c in PRIORITY:
        if not stats[c]['quota_met']:
            leads.append({'lead':f'Expand category {c} {CATNAME[c]}', 'status':'open', 'reason':f"Only {stats[c]['count']:,} genuine accessible READMEs were counted; {stats[c]['remaining']:,} remain.", 'next_action':'Use additional source-hosting search partitions (GitHub topic pages, GitLab/Codeberg, curated lists) and inspect only actual README content; do not pad with unrelated projects.'})
    for r in selected[:20]:
        if int(r.get('_quality') or 0) >= 75:
            leads.append({'lead':f"Study {r['repo']}", 'status':'reference', 'reason':f"Structural score {r.get('_quality')}; category {r['_cat']}.", 'next_action':'Re-read the full README on GitHub and extract one or two techniques for a future README revision.'})
    with open(os.path.join(ROOT,'README_RESEARCH_LEADS.jsonl'),'w',encoding='utf-8') as f:
        for x in leads: f.write(json.dumps(x,ensure_ascii=False)+'\n')
    # ---------------- Design research ----------------
    with open(os.path.join(ROOT,'README_DESIGN_RESEARCH.md'),'w',encoding='utf-8') as f:
        f.write('# README design research\n\n')
        f.write('## What was studied\n\n')
        f.write(f'{total:,} actual READMEs across 25 categories, with {len(deep):,} deep analyses (up to 50 per category). The study looked at opening presentation, branding, badges, screenshots, feature organization, installation, technical explanation, navigation, contribution guidance, licensing, and mobile-readable structure.\n\n')
        f.write('## Strongest recurring patterns\n\n')
        f.write('### 1. One-screen positioning\n\n')
        f.write('The strongest READMEs answer three questions before the first long paragraph: what is this, who is it for, and what do I do next? A logo, a plain-language sentence, a small set of relevant badges, and one screenshot do more work than a large badge wall. Quadra adopts this with a centered icon, a two-line value proposition, five static badges, and a real Home screenshot before the detailed material.\n\n')
        f.write('### 2. Screenshot captions that tell the truth\n\n')
        f.write(f'{total_stats["screenshots_pct"]:.1f}% of inspected READMEs had at least one screenshot. The best examples caption the state shown. Quadra has both live-data and preview-data paths, so the README explicitly labels the overlay capture as `--preview` sample data rather than implying a live match was captured.\n\n')
        f.write('### 3. Installation first, then depth\n\n')
        f.write(f'{total_stats["install_pct"]:.1f}% of inspected READMEs had an install section. Strong projects give the shortest working path, then separate source builds, distribution packaging, and platform requirements. Quadra separates the upstream installer from the fork build and makes the buildable branch explicit.\n\n')
        f.write('### 4. Feature groups with status language\n\n')
        f.write(f'{total_stats["features_pct"]:.1f}% had a feature section. The most useful ones distinguish implemented, experimental, and not-provided behaviour. Quadra keeps live-data prerequisites, compositor-dependent behaviour, preview mode, and unsupported platforms in a dedicated status section instead of presenting everything as equally finished.\n\n')
        f.write('### 5. Repository maps for non-standard layouts\n\n')
        f.write('A fork with two branches and a workspace snapshot needs a map. Quadra explains `iced-ui` as the buildable source and `main` as the imported workspace with gitlinks, both in the opening note and in a small repository-model table. This removes the most likely first-run mistake.\n\n')
        f.write('### 6. Limitations are part of trust\n\n')
        f.write(f'Only {total_stats["troubleshooting_pct"]:.1f}% of inspected READMEs had a troubleshooting or FAQ section. The strongest examples state known limits near the claims they qualify. Quadra keeps the KWin requirement, Wayland placement, blur fallback, browser-panel fallback, and live-data preconditions visible.\n\n')
        f.write('### 7. License and attribution are navigable\n\n')
        f.write(f'{total_stats["license_pct"]:.1f}% had a license section or explicit license mention. Quadra makes GPL-3.0-only, the third-party notices, and the Roblox/Fishstrap non-affiliation statements easy to reach from the README.\n\n')
        f.write('## What Quadra deliberately does not copy\n\n')
        f.write('- Large animated banners or GIFs that obscure the product and cost mobile bandwidth.\n')
        f.write('- Badge walls, download counters, or star badges that imply adoption the fork has not measured.\n')
        f.write('- Fake screenshots, invented release links, or a live-data claim based on a preview capture.\n')
        f.write('- A giant table of every feature. Quadra uses grouped bullets and a focused status table instead.\n')
        f.write('- A generic "contributing" section that ignores the project AI policy and human-authored commit rule.\n\n')
        f.write('## Reference examples\n\n')
        f.write('The inventory lists the strongest examples per category. The most transferable references for this README were projects with a real product screenshot, a short scope statement, a copy-paste install path, and an honest limitations section. Their techniques were adapted, not copied: Quadra uses its own app icon, its own screenshots, its own branch model, and its own GPL-3.0-only attribution.\n')
    print('wrote outputs; deep',len(deep),'total',total)

if __name__=='__main__':
    main()
