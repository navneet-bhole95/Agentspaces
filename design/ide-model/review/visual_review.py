"""Read-only browser checks for the static AgentSpaces IDE visual model."""
from pathlib import Path
import json
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
ROUTES = [
    ('explorer', 'Task workspace'), ('search', 'Search'), ('source', 'Source Control'),
    ('tasks', 'Persist task sessions'), ('agents', 'Agent Tree'), ('inbox', 'Inbox'),
    ('verification', 'Verification'), ('product', 'Product & Architecture'),
    ('activity', 'Activity'), ('settings', 'Settings'),
]
html = (ROOT / 'workspace.html').read_text()
css = (ROOT / 'workspace.css').read_text()
js = (ROOT / 'workspace.js').read_text()
html = html.replace('<link rel="stylesheet" href="workspace.css" />', '<style>' + css + '</style>')
html = html.replace('<script src="workspace.js"></script>', '<script>' + js + '</script>')
report = {'routes': [], 'viewports': [], 'interactions': [], 'font_sizes': {}, 'console_errors': []}

with sync_playwright() as p:
    browser = p.chromium.launch(executable_path='/usr/bin/chromium', headless=True, args=['--no-sandbox'])
    page = browser.new_page(viewport={'width':1600,'height':1000}, device_scale_factor=1)
    page.on('pageerror', lambda e: report['console_errors'].append(str(e)))
    page.set_content(html, wait_until='load')
    page.wait_for_selector('#view-content .screen')

    # All destinations must be visibly named, navigable, and render a non-empty screen.
    nav_names = page.locator('.rail-button[aria-label]').evaluate_all('(xs) => xs.map(x => x.getAttribute("aria-label"))')
    settings_name = page.locator('.settings-button').get_attribute('aria-label')
    report['interactions'].append({'check':'rail destinations accessible by label','pass':len(nav_names)==10 and len(set(nav_names))==10 and settings_name=='Settings','labels':nav_names})
    for route, expected_heading in ROUTES:
        if route == 'settings':
            page.locator('.settings-button').click()
        else:
            page.locator(f'.rail-button[data-view="{route}"]').click()
        state = page.evaluate('window.getDesignState()')
        heading = page.locator('#view-content h1').first.inner_text()
        content_len = len(page.locator('#view-content').inner_text().strip())
        assert state['view'] == route, (route, state['view'])
        assert content_len > 40, (route, content_len)
        assert expected_heading.lower() in heading.lower(), (route, heading)
        report['routes'].append({'route':route,'heading':heading,'content_chars':content_len,'pass':True})

    # Sidebar toggle must preserve route and task/file context; switching rail routes must preserve task/file.
    page.locator('.rail-button[data-view="explorer"]').click()
    page.locator('[data-action="open-file"][data-file="style.css"]').first.click()
    before = page.evaluate('window.getDesignState()')
    page.locator('[data-action="collapse-panel"]').click()
    collapsed = page.locator('#side-panel').evaluate('(e)=>e.classList.contains("collapsed")')
    collapsed_state = page.evaluate('window.getDesignState()')
    assert collapsed and collapsed_state['view']=='explorer' and collapsed_state['file']=='style.css'
    page.locator('.rail-button[data-view="explorer"]').click()
    expanded = page.locator('#side-panel').evaluate('(e)=>!e.classList.contains("collapsed")')
    assert expanded and page.evaluate('window.getDesignState()')['file']=='style.css'
    page.locator('.rail-button[data-view="agents"]').click()
    page.locator('.rail-button[data-view="explorer"]').click()
    after = page.evaluate('window.getDesignState()')
    assert after['task']==before['task'] and after['file']=='style.css'
    report['interactions'].append({'check':'sidebar collapse/restore and route context preservation','pass':True,'view':after['view'],'task':after['task'],'file':after['file']})

    # Agent tree hierarchy, real parent expand/collapse, runtime filtering, and selected inspector.
    page.locator('.rail-button[data-view="agents"]').click()
    initial_rows = page.locator('.agent-tree-row').count()
    levels = page.locator('.agent-name-text small').all_inner_texts()
    assert initial_rows == 6 and any('depth 0' in x for x in levels) and any('depth 1' in x for x in levels) and any('depth 2' in x for x in levels), (initial_rows,levels)
    page.locator('.agent-tree-row .tree-toggle[data-value="Codex"]').click()
    collapsed_rows = page.locator('.agent-tree-row').count()
    assert collapsed_rows == 4, collapsed_rows
    page.locator('.agent-tree-row .tree-toggle[data-value="Codex"]').click()
    expanded_rows = page.locator('.agent-tree-row').count()
    assert expanded_rows == 6, expanded_rows
    page.locator('#view-content select[aria-label="Filter by runtime"]').select_option(label='Claude Code')
    filtered_names = page.locator('.agent-select').all_inner_texts()
    assert len(filtered_names)==2 and any('Claude' in x for x in filtered_names), filtered_names
    page.locator('.agent-select[data-value="Claude"]').click()
    selected_state = page.evaluate('window.getDesignState()')
    assert selected_state['agent']=='Claude'
    inspector_text = page.locator('.agent-inspector').inner_text() if page.locator('.agent-inspector').count() else page.locator('#view-content').inner_text()
    assert 'Claude' in inspector_text and 'northstar-api' in inspector_text
    report['interactions'].append({'check':'Agent Tree depth 0-2, expand/collapse, runtime filter, inspector selection','pass':True,'initial_rows':initial_rows,'collapsed_rows':collapsed_rows,'expanded_rows':expanded_rows,'filtered_names':filtered_names,'selected_agent':selected_state['agent']})

    # Check global bounds and per-screen layout at both requested viewport sizes.
    for width,height in [(1600,1000),(1280,820)]:
        page.set_viewport_size({'width':width,'height':height})
        for route,_ in ROUTES:
            if route=='settings': page.locator('.settings-button').click()
            else: page.locator(f'.rail-button[data-view="{route}"]').click()
            metrics = page.evaluate('''() => {
              const root=document.documentElement, body=document.body, main=document.querySelector('.main-pane'), view=document.querySelector('#view-content'), screen=view.querySelector('.screen');
              return {vw:innerWidth,vh:innerHeight,rootWidth:root.scrollWidth,bodyWidth:body.scrollWidth,mainClient:main.clientWidth,mainScroll:main.scrollWidth,viewClient:view.clientWidth,viewScroll:view.scrollWidth,screenClient:screen.clientWidth,screenScroll:screen.scrollWidth,heading:screen.querySelector('h1')?.innerText||''};
            }''')
            metrics['route']=route
            metrics['no_global_overflow']=metrics['rootWidth']<=width and metrics['bodyWidth']<=width
            metrics['no_screen_overflow']=metrics['screenScroll']<=metrics['screenClient']+1
            report['viewports'].append(metrics)
        assert all(x['no_global_overflow'] for x in report['viewports'] if x['vw']==width), width

    # Sample/data labeling and representative text sizes.
    banner = page.locator('.model-banner').inner_text()
    assert 'DESIGN PROTOTYPE' in banner and 'Illustrative data' in banner
    page.locator('.rail-button[data-view="agents"]').click()
    sizes = page.evaluate('''() => {
      const selectors=['body','.agent-tree-row','.agent-assignment','.agent-name-text small','.state-label','.agent-tree-foot','.context-warning','.agent-tree-row .state-label','.tree-section','.row-count','.side-foot','.statusbar'];
      return Object.fromEntries(selectors.map(s=>{const e=document.querySelector(s);return [s,e?{fontSize:getComputedStyle(e).fontSize,text:e.textContent.trim().slice(0,80)}:null]}));
    }''')
    report['font_sizes']=sizes
    report['sample_label']=banner
    assert not report['console_errors'], report['console_errors']
    browser.close()

(ROOT / 'review' / 'visual_review.json').write_text(json.dumps(report,indent=2))
print(json.dumps({'routes':len(report['routes']),'viewports':len(report['viewports']),'interactions':report['interactions'],'font_sizes':report['font_sizes'],'console_errors':report['console_errors']},indent=2))
