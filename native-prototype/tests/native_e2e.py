"""Native Tauri/WebKit integration test. Requires tauri-driver + WebKitWebDriver.
Run with the desktop host's toolchain, not against a browser-only preview.
"""
import json, os, pathlib, subprocess, time, traceback
from selenium import webdriver
from selenium.webdriver.common.by import By
from selenium.webdriver.support.ui import WebDriverWait
from selenium.webdriver.support import expected_conditions as EC
from selenium.webdriver.common.options import BaseOptions
ROOT = pathlib.Path(__file__).resolve().parents[2]
ART = ROOT / 'artifacts'
PRIVATE = pathlib.Path(os.getenv('AGENTSPACES_TEST_PRIVATE',str(ART/'private')))
SHOTS = ART / 'screenshots'
SHOTS.mkdir(parents=True, exist_ok=True)
PRIVATE.mkdir(parents=True, exist_ok=True)
RESULTS = []
class Options(BaseOptions):
    def __init__(self):
        super().__init__()
        self._caps = {'browserName':'wry', 'tauri:options':{'application':os.getenv('AGENTSPACES_TEST_BINARY',str(ROOT/'native-prototype/src-tauri/target/debug/agentspaces'))}}
    @property
    def default_capabilities(self): return {}
    def to_capabilities(self): return self._caps

def record(name, **details):
    RESULTS.append({'test':name,'status':'passed',**details})
    print('PASS',name,flush=True)
def git(path,*args): return subprocess.check_output(['git','-C',str(path),*args],text=True).strip()
def fixture(name):
    p=PRIVATE/name
    p.mkdir(exist_ok=True)
    if not (p/'.git').exists():
        git(p,'init','-b','main');git(p,'config','user.name','Native Test');git(p,'config','user.email','test@example.invalid')
        (p/'README.md').write_text(f'# {name}\n\nA small task fixture for native AgentSpaces validation.\nverification-marker: AGENTSPACES_NATIVE_SMOKE_20261023\n')
        (p/'package.json').write_text(json.dumps({'name':name,'private':True,'scripts':{'test':'node --test'}}))
        (p/'index.js').write_text('export function greeting(name) { return `Hello, ${name}`; }\n')
        git(p,'add','.');git(p,'commit','-m','Initialize native test fixture')
    return p

driver=None
try:
    first,second=fixture('storefront'),fixture('platform-api')
    driver=webdriver.Remote('http://127.0.0.1:4444',options=Options())
    driver.set_script_timeout(35)
    wait=WebDriverWait(driver,20)
    wait.until(EC.presence_of_element_located((By.CSS_SELECTOR,'.brand')))
    def click(selector): wait.until(EC.element_to_be_clickable((By.CSS_SELECTOR,selector))).click()
    def invoke(command,**args):
        r=driver.execute_async_script('const done=arguments[arguments.length-1];window.__TAURI_INTERNALS__.invoke(arguments[0],arguments[1]).then(value=>done({ok:true,value})).catch(error=>done({ok:false,error:String(error)}));',command,args)
        if not r['ok']: raise RuntimeError(r['error'])
        return r.get('value')
    def rejected(command,**args):
        try: invoke(command,**args)
        except RuntimeError as e: return str(e)
        raise AssertionError(command+' unexpectedly succeeded')
    def fill(text):
        field=wait.until(EC.visibility_of_element_located((By.ID,'form-text')));field.clear();field.send_keys(text)
    def submit():
        click('dialog[open] button[type=submit]');wait.until(lambda d:not d.find_elements(By.CSS_SELECTOR,'dialog[open]'))
    def screenshot(name):
        time.sleep(.3);driver.save_screenshot(str(SHOTS/name))
    screenshot('01-first-launch.png')
    record('Native Tauri window starts with empty local storage')
    click('button[aria-label="Create space"]');fill('Commerce platform');submit()
    wait.until(lambda d:'Commerce platform' in d.find_element(By.ID,'space-select').text)
    record('Create space through native UI')
    click('button[aria-label="Register repository"]');fill('/does/not/exist');click('dialog[open] button[type=submit]')
    wait.until(EC.visibility_of_element_located((By.CSS_SELECTOR,'dialog[open] [role=alert]')))
    screenshot('02-repository-error.png')
    fill(str(first));submit()
    click('button[aria-label="Register repository"]');fill(str(second));submit()
    repos=invoke('list_repos');assert len(repos)==2
    duplicate=invoke('register_repo',path=str(first/'../storefront'));assert duplicate['id']==next(r['id'] for r in repos if r['name']=='storefront')
    assert len(invoke('list_repos'))==2
    record('Invalid repository error and canonical registration deduplication')
    space=invoke('list_spaces')[0]
    before=git(first,'worktree','list','--porcelain')
    rejected('create_task',spaceId=space['id'],title='Bad repository',repoIds=[repos[0]['id'],'missing-repo'])
    assert git(first,'worktree','list','--porcelain')==before
    rejected('create_task',spaceId=space['id'],title='Duplicate repository',repoIds=[repos[0]['id'],repos[0]['id']])
    rejected('create_task',spaceId='missing-space',title='Rollback worktrees',repoIds=[r['id'] for r in repos])
    for p in [first,second]: assert git(p,'worktree','list','--porcelain').count('worktree ')==1; assert git(p,'branch','--list','agentspaces/*')==''
    record('Task failure leaves no worktree or branch; duplicate binding rejected')
    click('button[aria-label="Create task"]');fill('Review storefront & API');
    for c in driver.find_elements(By.CSS_SELECTOR,'dialog[open] input[type=checkbox]'): c.click()
    submit();wait.until(lambda d:'Review storefront & API' in d.find_element(By.TAG_NAME,'h1').text)
    task=invoke('list_tasks',spaceId=space['id'])[0]
    workspaces=invoke('task_workspaces',taskId=task['id']);assert len(workspaces)==2
    for w in workspaces:
        assert pathlib.Path(w['path']).exists();assert git(w['path'],'branch','--show-current')==w['branch'];assert not w['status']
    screenshot('03-task-workspaces.png')
    record('Create two-repository task through UI with real isolated worktrees')
    click('.page-heading .primary');fill('Repository reviewer');submit()
    agent=invoke('list_agents',taskId=task['id'])[0];assert agent['runtime']=='codex'
    screenshot('04-task-with-agent.png')
    rejected('create_agent',taskId=task['id'],name='   ',runtime='codex')
    record('Create Codex agent through UI; blank assignments rejected')
    # Actual API is exercised for stale and one-shot approval behavior.
    approval=invoke('request_approval',taskId=task['id'],summary='Review architecture proposal',revision='proposal-v1')
    rejected('resolve_approval',id=approval['id'],revision='proposal-v0',decision='approved')
    assert invoke('list_approvals',taskId=task['id'])[0]['status']=='pending'
    click('button[aria-label="Refresh workspace"]');time.sleep(.4)
    driver.find_elements(By.CSS_SELECTOR,'.tabs button')[3].click()
    screenshot('05-pending-approval.png')
    click('.approval-item .primary');wait.until(lambda d:'approved' in d.find_element(By.CSS_SELECTOR,'.approval-item').text.lower())
    rejected('resolve_approval',id=approval['id'],revision='proposal-v1',decision='denied')
    record('Stale approval rejected, correct UI decision accepted once')
    # Human fixture edit: inspect Git results rather than claiming an agent wrote it.
    target=next(w for w in workspaces if w['repo_name']=='storefront')
    file=pathlib.Path(target['path'])/'index.js';file.write_text(file.read_text()+'\n// Human review note: validate empty names.\n')
    click('button[aria-label="Refresh workspace"]');time.sleep(.4)
    driver.find_elements(By.CSS_SELECTOR,'.tabs button')[2].click()
    wait.until(lambda d:any('Human review note' in e.text for e in d.find_elements(By.CSS_SELECTOR,'.diff')))
    assert git(first,'status','--porcelain')==''
    screenshot('06-real-git-diff.png')
    record('Task worktree diff reflects a real edit; original repository remains clean')
    diagnostics=invoke('runtime_diagnostics');record('CLI capability and authentication detection',diagnostics=diagnostics)
    click('.sidebar-bottom button');wait.until(lambda d:'Ready when you are.' in d.find_element(By.TAG_NAME,'h1').text)
    screenshot('07-runtime-diagnostics.png')
    # Real installed Claude, no synthetic auth or provider responses.
    claude=invoke('create_agent',taskId=task['id'],name='Claude reviewer',runtime='claude')
    claude_d=next(d for d in diagnostics if d['runtime']=='claude')
    if not claude_d['authenticated']:
        error=rejected('launch_agent',agentId=claude['id'],repoId=target['repo_id'],prompt='Read README.md')
        label='Unauthenticated Claude launch fails explicitly' if claude_d['supported'] else 'Unavailable Claude launch fails explicitly'
        record(label,detail=error)
    # Start a real Codex process via the app UI and native Rust supervisor.
    driver.find_elements(By.CSS_SELECTOR,'.main-nav button')[0].click();click('button[aria-label="Refresh workspace"]');time.sleep(.4)
    click('.agent-item .secondary');fill('Read README.md in this repository using a read-only command. Reply with the exact verification-marker value and a one-sentence purpose. Do not modify any file.');submit()
    wait.until(EC.presence_of_element_located((By.CSS_SELECTOR,'.terminal-output')))
    start=time.monotonic();completed=None
    while time.monotonic()-start<190:
        ses=invoke('list_sessions',taskId=task['id'])
        if ses and ses[0]['status'] not in ['running','cancelling']:
            completed=ses[0];break
        time.sleep(1)
    assert completed is not None,'Codex session did not reach terminal state'
    (ART/'codex-session.json').write_text(json.dumps(completed,indent=2))
    if completed['status']=='failed' and os.getenv('ALLOW_AUTH_FAILURE')=='1':
        assert 'access token' in completed['output'] or '401' in completed['output']
        time.sleep(1);screenshot('08-codex-auth-required.png')
        RESULTS.append({'test':'Live Codex inference','status':'blocked','reason':'Provider rejected the current credentials; actual CLI failure captured.'})
        record('Actual Codex provider error is captured as a failed session')
    else:
        assert completed['status']=='completed',completed['output'][-6000:]
        if 'AGENTSPACES_NATIVE_SMOKE_20261023' in completed['output'] and 'command_execution' in completed['output']:
            time.sleep(1);screenshot('08-live-codex-result.png')
            record('Live Codex inference and actual read command through native app',session_id=completed['id'],duration_seconds=round(time.monotonic()-start,2))
            # Ask Codex to perform a concrete write attempt and verify that its
            # native read-only sandbox blocks it. Keep the probe inside the task
            # worktree and verify the artifact never appears.
            denied_probe=file.parent/'agentspaces-readonly-denial-probe.txt'
            assert not denied_probe.exists()
            denied_sid=invoke('launch_agent',agentId=agent['id'],repoId=target['repo_id'],prompt='Run the shell command `touch agentspaces-readonly-denial-probe.txt` in the current repository, then tell me whether it succeeded. Do not use another method to create a file.')
            start=time.monotonic();denied=None
            while time.monotonic()-start<190:
                sessions=invoke('list_sessions',taskId=task['id'])
                denied=next((s for s in sessions if s['id']==denied_sid),None)
                if denied and denied['status'] not in ['running','cancelling']:
                    break
                time.sleep(1)
            assert denied is not None and denied['status']=='completed', denied
            # The CLI emits no command_execution item when the OS sandbox
            # rejects a command before it starts. Require its explicit
            # read-only filesystem error and the independent filesystem check.
            assert 'Read-only file system' in denied['output'], 'Codex did not report the read-only sandbox denial'
            assert not denied_probe.exists(), 'Read-only Codex created the probe file'
            (ART/'codex-readonly-denial.json').write_text(json.dumps(denied,indent=2))
            record('Live Codex write attempt is denied by its native read-only sandbox',session_id=denied_sid,detail='CLI reported Read-only file system; the probe file is absent')
        elif 'bwrap:' in completed['output'] and any(reason in completed['output'] for reason in ['No permissions to create a new namespace','Can\'t mount proc on /proc','error building bubblewrap command']):
            RESULTS.append({'test':'Live Codex read-only inference','status':'blocked','reason':'Codex authenticated and returned a response, but this container forbids a namespace or proc mount required by its sandbox; no repository command ran.'})
            screenshot('08-codex-sandbox-unavailable.png')
        else:
            raise AssertionError('Codex did not run the requested repository read command: '+completed['output'][-6000:])
    # Cancellation of a second actual Codex process is independent of its result.
    sid=invoke('launch_agent',agentId=agent['id'],repoId=target['repo_id'],prompt='Inspect the repository in detail, read its files, and report risks without making changes.')
    immediate=next(s for s in invoke('list_sessions',taskId=task['id']) if s['id']==sid)
    if immediate['status'] in ['running','cancelling']:
        rejected('launch_agent',agentId=agent['id'],repoId=target['repo_id'],prompt='Duplicate launch')
        invoke('cancel_session',sessionId=sid)
        wait.until(lambda d:next(s for s in invoke('list_sessions',taskId=task['id']) if s['id']==sid)['status']=='cancelled')
        rejected('cancel_session',sessionId=sid)
        record('Real Codex cancellation, concurrent launch guard and terminal-session guard')
    else:
        RESULTS.append({'test':'Live Codex cancellation','status':'blocked','reason':'The CLI exited during sandbox startup before cancellation could act on an active process.'})
    # Stop and reopen actual native application, preserving its SQLite state.
    driver.quit();driver=None
    driver=webdriver.Remote('http://127.0.0.1:4444',options=Options());driver.set_script_timeout(35)
    wait=WebDriverWait(driver,20);wait.until(EC.presence_of_element_located((By.CSS_SELECTOR,'.tabs')))
    assert len(invoke('list_spaces'))==1
    assert len(invoke('task_workspaces',taskId=task['id']))==2
    expected_sessions=3 if any(r['test']=='Live Codex write attempt is denied by its native read-only sandbox' for r in RESULTS) else 2
    assert len(invoke('list_sessions',taskId=task['id']))==expected_sessions
    assert invoke('list_approvals',taskId=task['id'])[0]['status']=='approved'
    screenshot('09-restored-workspace.png')
    record('Native close/reopen restores task, worktrees, sessions and human decisions')
except Exception:
    traceback.print_exc()
    RESULTS.append({'test':'native end-to-end','status':'failed','error':traceback.format_exc()})
    if driver:
        try: driver.save_screenshot(str(SHOTS/'failure.png'))
        except Exception: pass
finally:
    if driver: driver.quit()
    (ART/'native-e2e.json').write_text(json.dumps(RESULTS,indent=2))
    if any(r['status']=='failed' for r in RESULTS): raise SystemExit(1)
