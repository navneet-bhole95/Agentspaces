"""Read-only browser probes against the frozen v4 static model over HTTP."""
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
import json
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
ROUTES = ['explorer', 'search', 'source', 'tasks', 'agents', 'inbox',
          'verification', 'product', 'activity', 'settings']

class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(ROOT), **kwargs)
    def log_message(self, *_args): pass

server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
Thread(target=server.serve_forever, daemon=True).start()
base = f'http://127.0.0.1:{server.server_port}'
report = {'assets': {}, 'routes': [], 'interactions': [], 'viewports': [], 'gallery': [], 'errors': [], 'external_requests': []}

def check(name, fn):
    try:
        data = fn()
        report['interactions'].append({'name':name, 'pass':True, 'result':data})
    except Exception as e:
        report['interactions'].append({'name':name, 'pass':False, 'error':str(e)})

try:
    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path='/usr/bin/chromium', headless=True, args=['--no-sandbox'])
        page = browser.new_page(viewport={'width':1600,'height':1000})
        page.set_default_timeout(5000)
        page.set_default_navigation_timeout(5000)
        page.on('pageerror', lambda e: report['errors'].append(str(e)))
        page.on('request', lambda r: report['external_requests'].append(r.url) if not r.url.startswith(base) else None)
        response = page.goto(base+'/workspace.html?view=explorer', wait_until='networkidle')
        report['assets'].update(workspace_http=response.status,
            css_loaded=page.evaluate("[...document.styleSheets].some(s=>s.href&&s.href.includes('workspace.css'))"),
            js_loaded=page.evaluate("typeof window.getDesignState==='function'"))
        assert response.status==200 and report['assets']['css_loaded'] and report['assets']['js_loaded']
        assert 'one Space' in page.locator('.model-banner').inner_text() or 'NORTHSTAR SPACE' in page.locator('#topbar').inner_text()

        rail=page.locator('#rail-items .rail-button[aria-label]').evaluate_all('(xs)=>xs.map(x=>x.getAttribute("aria-label"))')
        labels=rail+[page.locator('.settings-button').get_attribute('aria-label')]
        assert len(labels)==10 and len(set(labels))==10, labels
        report['assets']['left_rail_labels']=labels
        for route in ROUTES:
            if route=='settings': page.locator('.settings-button').click()
            else: page.locator(f'.rail-button[data-view="{route}"]').click()
            state=page.evaluate('window.getDesignState()')
            heading=page.locator('#view-content h1').first.inner_text()
            assert state['view']==route and len(page.locator('#view-content').inner_text().strip())>30
            assert page.locator('#agent-dock').is_visible()
            report['routes'].append({'route':route,'heading':heading})

        def task_agent_sync():
            page.locator('.rail-button[data-view="tasks"]').click()
            page.locator('.nav-row[data-action="select-task"]').filter(has_text='Review workspace events').click(force=True)
            s=page.evaluate('window.getDesignState()')
            selector=page.locator('#terminal-agent').input_value()
            agent=page.evaluate('window.getDesignState().selectedAgent')
            assert s['task']=='Review workspace events' and agent and agent['task']==s['task']
            assert agent['name']=='Git inspector' and selector=='Git inspector'
            page.locator('.nav-row[data-action="select-task"]').filter(has_text='Persist task sessions').click(force=True)
            restored=page.evaluate('window.getDesignState()')
            assert restored['agent']=='UI reviewer' and restored['selectedAgent']['task']==restored['task']
            return {'switch_to':agent['name'],'task':s['task'],'selector':selector,'restore':restored['agent']}
        check('Task switching keeps the right terminal attached to that Task', task_agent_sync)

        def empty_task_state():
            page.locator('.rail-button[data-view="tasks"]').click()
            page.locator('.nav-row[data-action="select-task"]').filter(has_text='Add runtime capability view').click(force=True)
            s=page.evaluate('window.getDesignState()')
            select=page.locator('#terminal-agent')
            terminal=page.locator('#agent-dock .native-cli-screen').inner_text()
            page.locator('.rail-button[data-view="agents"]').click()
            tree=page.locator('#view-content').inner_text()
            assert s['agent']=='' and select.is_disabled()
            assert 'No agent session assigned' in terminal and 'No agents assigned to this Task' in tree
            return {'task':s['task'],'selector_disabled':select.is_disabled(),'terminal_empty_state':True,'tree_empty_state':True,
                    'right_copy':terminal}
        check('Task with no assigned agent has explicit empty terminal and Agent Tree states', empty_task_state)

        def fixed_space_control():
            page.locator('.rail-button[data-view="explorer"]').click()
            badge=page.locator('.fixed-space')
            assert badge.evaluate('(e)=>e.tagName.toLowerCase()==="div"')
            assert badge.inner_text().startswith('N\nFIXED WINDOW SPACE\nNorthstar')
            assert badge.get_attribute('aria-label')=='Fixed Space for this window: Northstar'
            assert badge.get_attribute('data-action') is None
            assert page.locator('button.space-switch, [data-action="space-menu"]').count()==0
            page.locator('.rail-button[data-view="product"]').click()
            product_badge=page.locator('.fixed-space')
            assert product_badge.evaluate('(e)=>e.tagName.toLowerCase()==="div"')
            assert 'FIXED WINDOW SPACE' in product_badge.inner_text()
            assert product_badge.get_attribute('data-action') is None
            assert page.locator('button.space-switch, [data-action="space-menu"]').count()==0
            return {'explorer_badge':badge.inner_text(),'product_badge':product_badge.inner_text(),
                    'interactive_space_switches':0,'window_header':page.locator('.window-space').inner_text()}
        check('Fixed Space is labeled as a static window binding on Explorer and Product', fixed_space_control)

        def choose_agent_and_preserve_routes():
            page.locator('.rail-button[data-view="tasks"]').click()
            page.locator('.nav-row[data-action="select-task"]').filter(has_text='Persist task sessions').click(force=True)
            page.locator('#terminal-agent').select_option(label='Claude · Claude')
            start=page.evaluate('window.getDesignState()')
            chosen=start['selectedAgent']
            assert start['agent']=='Claude' and chosen['runtime']=='Claude Code'
            assert chosen['session']=='sess-cld-27'
            for route in ROUTES:
                if route=='settings': page.locator('.settings-button').click()
                else: page.locator(f'.rail-button[data-view="{route}"]').click()
                s=page.evaluate('window.getDesignState()')
                assert s['agent']=='Claude' and s['selectedAgent']['session']=='sess-cld-27'
                assert page.locator('#terminal-agent').input_value()=='Claude'
            return {'agent':'Claude','runtime':chosen['runtime'],'session':chosen['session'],'routes':len(ROUTES)}
        check('Agent/session selection stays consistent across all destinations', choose_agent_and_preserve_routes)

        def tree_sync():
            page.locator('.rail-button[data-view="agents"]').click()
            rows=page.locator('.agent-tree-row').count()
            depth=page.locator('.agent-tree-row .agent-name-text small').all_inner_texts()
            assert rows==5 and all(any(f'depth {n}' in x for x in depth) for n in [0,1,2])
            page.locator('.agent-tree-row .tree-toggle[data-value="Codex"]').click(); collapsed=page.locator('.agent-tree-row').count()
            page.locator('.agent-tree-row .tree-toggle[data-value="Codex"]').click(); expanded=page.locator('.agent-tree-row').count()
            page.locator('.agent-tree-row .agent-select[data-value="Claude"]').click()
            s=page.evaluate('window.getDesignState()')
            assert collapsed==3 and expanded==5 and s['agent']=='Claude' and page.locator('#terminal-agent').input_value()=='Claude'
            return {'initial':rows,'collapsed':collapsed,'expanded':expanded,'selected':s['agent'],'terminal':page.locator('#terminal-agent').input_value()}
        check('Agent Tree depth/collapse and terminal selector synchronization', tree_sync)

        def dock_toggle_retains_session():
            page.locator('[data-action="dock-toggle"]').first.click()
            assert page.evaluate('window.getDesignState().dockOpen') is False
            page.wait_for_function("document.querySelector('#agent-dock').getBoundingClientRect().width<1")
            page.locator('[data-action="dock-toggle"]').first.click()
            page.wait_for_function("document.querySelector('#agent-dock').getBoundingClientRect().width>200")
            s=page.evaluate('window.getDesignState()')
            assert s['dockOpen'] and s['agent']=='Claude' and page.locator('#terminal-agent').input_value()=='Claude'
            return {'visible':True,'agent':s['agent'],'session':s['selectedAgent']['session']}
        check('Right terminal dock hide/show retains selected agent and session', dock_toggle_retains_session)

        def terminal_truth():
            assert page.locator('#agent-dock .native-cli-screen').count()==1
            assert page.locator('#terminal .native-cli-screen').count()==0
            assert page.locator('#agent-dock textarea').count()==0
            note=page.locator('#agent-dock .pty-note').inner_text()
            assert 'no PTY connected' in note and 'no command is sent' in note
            inp=page.locator('#terminal-local-input')
            inp.fill('echo should-not-run')
            assert page.locator('#terminal-local-input').input_value()=='echo should-not-run'
            assert 'no command is sent' in page.locator('#agent-dock .pty-note').inner_text()
            return {'right_terminal_mock':1,'chat_composers':0,'bottom_native_terminal':False,'notice':note}
        check('Single right terminal is clearly a local-only mock with no command execution', terminal_truth)

        for w,h in [(1600,1000),(1280,820)]:
            page.set_viewport_size({'width':w,'height':h})
            for route in ROUTES:
                if route=='settings': page.locator('.settings-button').click()
                else: page.locator(f'.rail-button[data-view="{route}"]').click()
                m=page.evaluate('''()=>{const q=s=>document.querySelector(s),r=e=>{const x=e.getBoundingClientRect();return{x:x.x,width:x.width,right:x.right}};
                  const screen=q('#view-content .screen'),center=screen.querySelector('.editor-main,.agent-center,.screen-main')||screen;
                  return{vw:innerWidth,vh:innerHeight,doc:document.documentElement.scrollWidth,body:document.body.scrollWidth,
                    center:r(center),dock:r(q('#agent-dock')),screenClient:screen.clientWidth,screenScroll:screen.scrollWidth,
                    selected:q('#terminal-agent').value,heading:screen.querySelector('h1')?.innerText||''}}''')
                m.update(route=route,global_ok=m['doc']<=w and m['body']<=w,
                    dock_ok=m['dock']['width']>=200 and m['dock']['right']<=w,
                    center_ok=m['center']['width']>=420,
                    screen_ok=m['screenScroll']<=m['screenClient']+1)
                report['viewports'].append(m)

        gallery=browser.new_page(); gr=gallery.goto(base+'/gallery.html',wait_until='networkidle')
        report['assets']['gallery_http']=gr.status
        cards=gallery.locator('a.shot'); assert cards.count()==10
        for card in cards.all():
            label=card.locator('b').inner_text()
            purpose=card.locator('small').inner_text()
            img=card.locator('img')
            src=img.get_attribute('src'); alt=img.get_attribute('alt')
            href=card.get_attribute('href')
            loaded=img.evaluate('(e)=>e.complete&&e.naturalWidth===1600')
            assert purpose and alt and loaded and href and 'workspace.html?view=' in href, {'label':label,'purpose':purpose,'alt':alt,'src':src,'href':href,'loaded':loaded}
            report['gallery'].append({'label':label,'purpose':purpose,'alt':alt,'screenshot':src,'route':href,'loaded':loaded})
        assert not report['errors'], report['errors']
        browser.close()
finally:
    server.shutdown()

(ROOT/'review'/'http_review_v4.json').write_text(json.dumps(report,indent=2))
print(json.dumps({'assets':report['assets'],'route_count':len(report['routes']),'gallery_count':len(report['gallery']),
 'interactions':report['interactions'],'viewport_count':len(report['viewports']),
 'global_failures':[x for x in report['viewports'] if not x['global_ok']],
 'dock_failures':[x for x in report['viewports'] if not x['dock_ok']],
 'center_failures':[x for x in report['viewports'] if not x['center_ok']],
 'screen_overflow':[x for x in report['viewports'] if not x['screen_ok']],
 'errors':report['errors'],'external_requests':report['external_requests']},indent=2))
