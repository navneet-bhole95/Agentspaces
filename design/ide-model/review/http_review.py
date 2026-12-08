"""Exercise the actual static design files over HTTP in Chromium."""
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
    def log_message(self, *_args):
        pass

server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
Thread(target=server.serve_forever, daemon=True).start()
base = f'http://127.0.0.1:{server.server_port}'
result = {'served_assets': {}, 'gallery_images': 0, 'routes': [], 'interactions': [], 'viewports': [], 'errors': []}

try:
    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path='/usr/bin/chromium', headless=True, args=['--no-sandbox'])
        page = browser.new_page(viewport={'width':1600, 'height':1000})
        page.on('pageerror', lambda e: result['errors'].append(str(e)))
        response = page.goto(base + '/workspace.html?view=explorer', wait_until='networkidle')
        result['served_assets']['workspace_http'] = response.status
        for route in ROUTES:
            if route == 'settings':
                page.locator('.settings-button').click()
            else:
                page.locator(f'.rail-button[data-view="{route}"]').click()
            state = page.evaluate('window.getDesignState()')
            heading = page.locator('#view-content h1').first.inner_text()
            text = page.locator('#view-content').inner_text().strip()
            assert state['view'] == route and len(text) > 40, (route, state, len(text))
            result['routes'].append({'route': route, 'heading': heading, 'chars': len(text)})

        # Verify the actual tree event handling and selected-inspector response.
        page.locator('.rail-button[data-view="agents"]').click()
        assert page.locator('.agent-tree-row').count() == 6
        page.locator('.agent-tree-row .tree-toggle[data-value="Codex"]').click()
        assert page.locator('.agent-tree-row').count() == 4
        page.locator('.agent-tree-row .tree-toggle[data-value="Codex"]').click()
        assert page.locator('.agent-tree-row').count() == 6
        page.locator('#view-content select[aria-label="Filter by runtime"]').select_option(label='Claude Code')
        assert page.locator('.agent-select').count() == 2
        page.locator('.agent-select[data-value="Claude"]').click()
        assert page.evaluate('window.getDesignState().agent') == 'Claude'
        assert 'northstar-api' in page.locator('.agent-inspector').inner_text()
        result['interactions'].append('Agent Tree expand/collapse, runtime filter, and inspector selection')

        # Editor tabs switch the selected file; verification subtabs produce visible feedback.
        page.locator('.rail-button[data-view="explorer"]').click()
        page.locator('.tab[data-file="style.css"]').click()
        assert page.evaluate('window.getDesignState().file') == 'style.css'
        assert page.locator('.tab[data-file="style.css"]').get_attribute('class').find('active') >= 0
        assert 'style.css' in page.locator('.code-meta').inner_text()
        page.locator('.tab[data-file="main.tsx"]').click()
        assert page.evaluate('window.getDesignState().file') == 'main.tsx'
        result['interactions'].append('Editor tabs switch active file and update path/content')
        page.locator('.rail-button[data-view="verification"]').click()
        page.locator('.subnav button').filter(has_text='LOGS').click()
        assert 'LOGS detail' in page.locator('#toast').inner_text()
        page.locator('.subnav button').filter(has_text='EVIDENCE').click()
        assert 'EVIDENCE detail' in page.locator('#toast').inner_text()
        result['interactions'].append('Verification Logs/Evidence subtabs respond with visible prototype feedback')

        # Sidebar collapse and repeated active-route click toggle while preserving context.
        page.locator('.rail-button[data-view="explorer"]').click()
        page.locator('[data-action="open-file"][data-file="style.css"]').first.click()
        page.locator('[data-action="collapse-panel"]').click()
        assert page.locator('#side-panel').evaluate('(e)=>e.classList.contains("collapsed")')
        assert page.evaluate('window.getDesignState().file') == 'style.css'
        page.locator('.rail-button[data-view="explorer"]').click()
        assert page.locator('#side-panel').evaluate('(e)=>!e.classList.contains("collapsed")')
        assert page.evaluate('window.getDesignState().file') == 'style.css'
        result['interactions'].append('Sidebar toggle and selected-file context persistence')

        # Test every destination at both target viewport sizes, including per-screen horizontal clipping.
        for width, height in [(1600, 1000), (1280, 820)]:
            page.set_viewport_size({'width': width, 'height': height})
            for route in ROUTES:
                if route == 'settings': page.locator('.settings-button').click()
                else: page.locator(f'.rail-button[data-view="{route}"]').click()
                metrics = page.evaluate('''() => {
                  const screen=document.querySelector('#view-content .screen');
                  return {vw:innerWidth, doc:document.documentElement.scrollWidth, body:document.body.scrollWidth,
                    viewClient:screen.clientWidth, viewScroll:screen.scrollWidth, heading:screen.querySelector('h1')?.innerText||''};
                }''')
                metrics['route'] = route
                metrics['global_ok'] = metrics['doc'] <= width and metrics['body'] <= width
                metrics['screen_ok'] = metrics['viewScroll'] <= metrics['viewClient'] + 1
                result['viewports'].append(metrics)

        gallery = browser.new_page()
        r = gallery.goto(base + '/gallery.html', wait_until='networkidle')
        result['served_assets']['gallery_http'] = r.status
        result['gallery_images'] = gallery.locator('img').count()
        missing = gallery.locator('img').evaluate_all('(xs)=>xs.filter(x=>!x.complete||x.naturalWidth===0).map(x=>x.src)')
        assert result['gallery_images'] == 10 and not missing, (result['gallery_images'], missing)
        result['served_assets']['css_loaded'] = page.evaluate("[...document.styleSheets].some(s=>s.href&&s.href.includes('workspace.css'))")
        result['served_assets']['js_loaded'] = page.evaluate("typeof window.getDesignState === 'function'")
        assert not result['errors'], result['errors']
        browser.close()
finally:
    server.shutdown()

out = ROOT / 'review' / 'http_review.json'
out.write_text(json.dumps(result, indent=2))
print(json.dumps({'assets':result['served_assets'], 'gallery_images':result['gallery_images'],
                  'routes':len(result['routes']), 'interactions':result['interactions'],
                  'viewport_routes':len(result['viewports']),
                  'global_overflows':[x for x in result['viewports'] if not x['global_ok']],
                  'screen_overflows':[x for x in result['viewports'] if not x['screen_ok']],
                  'errors':result['errors']}, indent=2))
