import React, { useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import {
  Activity,
  ArrowDownLeft,
  ArrowUpRight,
  Box,
  Check,
  ChevronRight,
  Command,
  FileCode2,
  FolderGit2,
  GitBranch,
  GitCompareArrows,
  LayoutDashboard,
  Loader2,
  Plus,
  RefreshCw,
  Settings2,
  ShieldCheck,
  Square,
  Terminal,
  Workflow,
  X,
} from 'lucide-react';
import {
  api,
  type Space,
  type Repo,
  type Task,
  type Workspace,
  type Agent,
  type Approval,
  type Event,
  type Diagnostic,
  type Session,
} from './api';
type Tab = 'overview' | 'sessions' | 'changes' | 'approvals' | 'activity' | 'settings';
type Dialog = 'space' | 'repo' | 'task' | 'agent' | 'launch' | 'approval' | null;
const active = (s: string) => s === 'running' || s === 'cancelling';
const labels: Record<Tab, string> = {
  overview: 'Overview',
  sessions: 'Agent sessions',
  changes: 'Changes',
  approvals: 'Approvals',
  activity: 'Activity',
  settings: 'Runtimes',
};
function readableOutput(raw: string) {
  return raw
    .split('\n')
    .map((line) => {
      try {
        const v = JSON.parse(line);
        if (v.type === 'item.completed' && v.item?.type === 'agent_message')
          return '\n' + v.item.text + '\n';
        if (v.item?.type === 'command_execution')
          return (
            '$ ' +
            v.item.command +
            (v.item.aggregated_output ? '\n' + v.item.aggregated_output : '')
          );
        if (v.type === 'thread.started') return '[session] Connected to Codex';
        if (v.type === 'turn.started') return '[turn] Inspection started';
        if (v.type === 'turn.completed')
          return '[turn] Completed · ' + (v.usage?.output_tokens ?? '?') + ' output tokens';
        if (v.type === 'system') return '[session] ' + (v.subtype || 'Initialized');
        if (v.type === 'assistant')
          return v.message?.content?.map((c: any) => c.text || '').join('\n') || '';
        if (v.type === 'result') return v.result || '';
        if (v.type === 'error' || v.type === 'turn.failed')
          return '[error] ' + (v.message || v.error?.message || line);
        return '';
      } catch {
        return line;
      }
    })
    .filter(Boolean)
    .join('\n');
}
function Badge({ status }: { status: string }) {
  return (
    <span className={'badge ' + status}>
      <i />
      {status.replaceAll('_', ' ')}
    </span>
  );
}
function App() {
  const [spaces, setSpaces] = useState<Space[]>([]),
    [repos, setRepos] = useState<Repo[]>([]),
    [tasks, setTasks] = useState<Task[]>([]),
    [workspaces, setWorkspaces] = useState<Workspace[]>([]),
    [agents, setAgents] = useState<Agent[]>([]),
    [approvals, setApprovals] = useState<Approval[]>([]),
    [events, setEvents] = useState<Event[]>([]),
    [sessions, setSessions] = useState<Session[]>([]),
    [diagnostics, setDiagnostics] = useState<Diagnostic[]>([]);
  const [spaceId, setSpaceId] = useState(''),
    [taskId, setTaskId] = useState(''),
    [tab, setTab] = useState<Tab>('overview'),
    [dialog, setDialog] = useState<Dialog>(null),
    [error, setError] = useState(''),
    [busy, setBusy] = useState(false),
    [loading, setLoading] = useState(true),
    [message, setMessage] = useState(''),
    [selectedSession, setSelectedSession] = useState('');
  const [text, setText] = useState(''),
    [revision, setRevision] = useState(''),
    [runtime, setRuntime] = useState('codex'),
    [repoIds, setRepoIds] = useState<string[]>([]),
    [agentId, setAgentId] = useState(''),
    [repoId, setRepoId] = useState('');
  const currentSpace = useRef(''),
    currentTask = useRef('');
  currentSpace.current = spaceId;
  currentTask.current = taskId;
  const modalRef = useRef<HTMLDialogElement>(null),
    beforeModal = useRef<HTMLElement | null>(null);
  const task = tasks.find((t) => t.id === taskId),
    space = spaces.find((s) => s.id === spaceId),
    pending = approvals.filter((a) => a.status === 'pending').length;
  async function refreshBase() {
    const [s, r] = await Promise.all([api.spaces(), api.repos()]);
    setSpaces(s);
    setRepos(r);
    setSpaceId((v) => v || s[0]?.id || '');
  }
  async function refreshDetail(id = taskId) {
    if (!id) return;
    const [w, a, p, e, se] = await Promise.all([
      api.workspaces(id),
      api.agents(id),
      api.approvals(id),
      api.events(id),
      api.sessions(id),
    ]);
    if (currentTask.current !== id) return;
    setWorkspaces(w);
    setAgents(a);
    setApprovals(p);
    setEvents(e);
    setSessions(se);
  }
  async function refreshAll() {
    await refreshBase();
    if (spaceId) {
      const t = await api.tasks(spaceId);
      if (currentSpace.current === spaceId) setTasks(t);
    }
    await refreshDetail();
  }
  async function run(action: () => Promise<unknown>, close = false) {
    if (busy) return;
    setBusy(true);
    setError('');
    setMessage('');
    try {
      await action();
      if (close) setDialog(null);
      await refreshAll();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  useEffect(() => {
    refreshBase()
      .catch((e) => setError(String(e)))
      .finally(() => setLoading(false));
    api
      .diagnostics()
      .then(setDiagnostics)
      .catch((e) => setError(String(e)));
  }, []);
  useEffect(() => {
    setTasks([]);
    setTaskId('');
    if (!spaceId) return;
    api
      .tasks(spaceId)
      .then((t) => {
        if (currentSpace.current === spaceId) {
          setTasks(t);
          setTaskId(t[0]?.id || '');
        }
      })
      .catch((e) => setError(String(e)));
  }, [spaceId]);
  useEffect(() => {
    setWorkspaces([]);
    setAgents([]);
    setApprovals([]);
    setEvents([]);
    setSessions([]);
    refreshDetail().catch((e) => setError(String(e)));
  }, [taskId]);
  const hasRunning = sessions.some((s) => active(s.status));
  useEffect(() => {
    if (!hasRunning || !taskId) return;
    const timer = setInterval(() => refreshDetail(taskId).catch((e) => setError(String(e))), 700);
    return () => clearInterval(timer);
  }, [hasRunning, taskId]);
  useEffect(() => {
    if (dialog) {
      beforeModal.current = document.activeElement as HTMLElement;
      modalRef.current?.showModal();
    } else {
      modalRef.current?.close();
      beforeModal.current?.focus();
    }
  }, [dialog]);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'r') {
        e.preventDefault();
        void run(refreshAll);
      }
      if (e.key === 'Escape' && !busy) setDialog(null);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [busy, spaceId, taskId]);
  function open(d: Dialog, id = '') {
    setError('');
    setText('');
    setRevision('');
    setRepoIds([]);
    setAgentId(id);
    setRepoId(workspaces[0]?.repo_id || '');
    setDialog(d);
  }
  async function submit(e: React.FormEvent) {
    e.preventDefault();
    await run(async () => {
      switch (dialog) {
        case 'space': {
          const s = await api.createSpace(text.trim());
          setSpaceId(s.id);
          break;
        }
        case 'repo':
          await api.registerRepo(text.trim());
          break;
        case 'task': {
          const t = await api.createTask(spaceId, text.trim(), repoIds);
          setTasks((v) => [t, ...v]);
          setTaskId(t.id);
          break;
        }
        case 'agent':
          await api.createAgent(taskId, text.trim(), runtime);
          break;
        case 'approval':
          await api.requestApproval(taskId, text.trim(), revision.trim());
          break;
        case 'launch': {
          const id = await api.launchAgent(agentId, repoId, text.trim());
          setSelectedSession(id);
          setTab('sessions');
          break;
        }
      }
    }, true);
  }
  const session = sessions.find((s) => s.id === selectedSession) || sessions[0];
  const nav: [Tab, React.ElementType][] = [
    ['overview', LayoutDashboard],
    ['sessions', Terminal],
    ['changes', GitCompareArrows],
    ['approvals', ShieldCheck],
    ['activity', Activity],
  ];
  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand">
          <span className="brand-mark">
            <Box size={20} />
          </span>
          <strong>AgentSpaces</strong>
          <span className="prototype">PROTOTYPE</span>
        </div>
        <div className="space-switch">
          <label htmlFor="space-select">YOUR SPACE</label>
          <div>
            <select
              id="space-select"
              value={spaceId}
              onChange={(e) => {
                setSpaceId(e.target.value);
                setTab('overview');
              }}
              aria-label="Current space"
            >
              {!spaces.length && <option value="">Create your first space</option>}
              {spaces.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.name}
                </option>
              ))}
            </select>
            <button className="icon-button" aria-label="Create space" onClick={() => open('space')}>
              <Plus size={16} />
            </button>
          </div>
        </div>
        <div className="nav-label">WORKSPACE</div>
        <nav className="main-nav">
          {nav.map(([id, Icon]) => (
            <button key={id} className={tab === id ? 'active' : ''} onClick={() => setTab(id)}>
              <Icon size={17} />
              {labels[id]}
              {id === 'approvals' && pending > 0 && <span className="count">{pending}</span>}
              {id === 'sessions' && hasRunning && <span className="live-dot" />}
            </button>
          ))}
        </nav>
        <div className="nav-label section-label">
          TASKS{' '}
          <button
            className="icon-button"
            aria-label="Create task"
            disabled={!spaceId}
            onClick={() => open('task')}
          >
            <Plus size={15} />
          </button>
        </div>
        <div className="task-list">
          {tasks.map((t) => (
            <button
              className={'task-link ' + (taskId === t.id ? 'selected' : '')}
              key={t.id}
              onClick={() => {
                setTaskId(t.id);
                setTab('overview');
              }}
            >
              <span className="task-dot" />
              {t.title}
              <ChevronRight size={13} />
            </button>
          ))}
          {!tasks.length && <p className="sidebar-empty">Your next idea starts here.</p>}
        </div>
        <div className="nav-label section-label">
          GLOBAL REPOSITORIES{' '}
          <button
            className="icon-button"
            aria-label="Register repository"
            onClick={() => open('repo')}
          >
            <Plus size={15} />
          </button>
        </div>
        <div className="registry">
          {repos.map((r) => (
            <div title={r.path} key={r.id}>
              <FolderGit2 size={15} />
              <span>{r.name}</span>
            </div>
          ))}
          {!repos.length && <p className="sidebar-empty">Connect a local Git repository.</p>}
        </div>
        <div className="sidebar-bottom">
          <button className={tab === 'settings' ? 'active' : ''} onClick={() => setTab('settings')}>
            <Settings2 size={17} />
            Runtimes & diagnostics
          </button>
          <span>
            <i />
            Local storage · Native desktop
          </span>
        </div>
      </aside>
      <main>
        <header className="topbar">
          <div>
            <span>{space?.name || 'Your workspace'}</span>
            <ChevronRight size={13} />
            <b>{task?.title || 'Getting started'}</b>
          </div>
          <div className="topbar-right">
            <span className="key-hint">
              <Command size={12} /> R
            </span>
            <button
              aria-label="Refresh workspace"
              className="icon-button"
              onClick={() => run(refreshAll)}
              disabled={busy}
            >
              <RefreshCw size={16} className={busy ? 'spin' : ''} />
            </button>
            <div className="avatar">{space?.name.slice(0, 1) || 'A'}</div>
          </div>
        </header>
        {error && !dialog && (
          <div className="notice error" role="alert">
            {error}
            <button onClick={() => setError('')} aria-label="Dismiss error">
              <X size={16} />
            </button>
          </div>
        )}
        {message && (
          <div className="notice" role="status">
            {message}
          </div>
        )}
        <div className="content">
          {tab === 'settings' ? (
            <>
              <div className="page-heading">
                <div>
                  <div className="eyebrow">HOST CAPABILITIES</div>
                  <h1>Ready when you are.</h1>
                  <p>Real CLI detection. Explicit permissions. No synthetic sessions.</p>
                </div>
                <button
                  className="secondary"
                  disabled={busy}
                  onClick={() => run(async () => setDiagnostics(await api.diagnostics()))}
                >
                  <RefreshCw size={15} />
                  Check runtimes
                </button>
              </div>
              <div className="runtime-grid">
                {diagnostics.map((d) => (
                  <section className="panel runtime-card" key={d.runtime}>
                    <div className="panel-heading">
                      <span className="runtime-icon">
                        <Terminal size={22} />
                      </span>
                      <Badge
                        status={
                          d.authenticated && d.supported ? 'login detected' : 'setup required'
                        }
                      />
                    </div>
                    <h2>{d.runtime === 'codex' ? 'OpenAI Codex' : 'Claude Code'}</h2>
                    <code>{d.version || 'Not installed'}</code>
                    <p>{d.detail}</p>
                    <div className="capability">
                      <Check size={14} />{' '}
                      {d.supported ? 'Read-only adapter supported' : 'Adapter unavailable'}
                    </div>
                    <div className="capability">
                      <ShieldCheck size={14} />
                      {d.runtime === 'codex'
                        ? 'Native read-only sandbox requested'
                        : 'Restricted Read / Glob / Grep; no write tools'}
                    </div>
                  </section>
                ))}
              </div>
              <section className="panel scope-note">
                <ShieldCheck size={20} />
                <div>
                  <h3>Know the boundary</h3>
                  <p>
                    This prototype runs read-only inspections. CLI-native restrictions are not an
                    AgentSpaces OS sandbox. Native permission responses, write execution, automatic
                    integration, and session survival after app exit are unavailable.
                  </p>
                </div>
              </section>
            </>
          ) : !task ? (
            <div className="welcome">
              <span className="welcome-icon">
                <Workflow size={34} />
              </span>
              <div className="eyebrow">A LITTLE STRUCTURE. A LOT OF POSSIBILITY.</div>
              <h1>
                Your next great idea,
                <br />
                with room to build.
              </h1>
              <p>
                A focused place for your repositories, tasks, and coding agents.
                <br />
                Keep every session visible and every change reviewable.
              </p>
              <div className="onboarding">
                <button onClick={() => open('space')}>
                  <span>01</span>
                  <div>
                    <strong>Create a space</strong>
                    <small>Give your project a home</small>
                  </div>
                  {spaces.length ? <Check size={18} /> : <ArrowUpRight size={18} />}
                </button>
                <button onClick={() => open('repo')}>
                  <span>02</span>
                  <div>
                    <strong>Connect a repository</strong>
                    <small>Register an existing local Git repo</small>
                  </div>
                  {repos.length ? <Check size={18} /> : <ArrowUpRight size={18} />}
                </button>
                <button disabled={!spaceId || !repos.length} onClick={() => open('task')}>
                  <span>03</span>
                  <div>
                    <strong>Start your first task</strong>
                    <small>Work in isolated Git worktrees</small>
                  </div>
                  <ArrowUpRight size={18} />
                </button>
              </div>
              <span className="welcome-foot">
                {loading
                  ? 'Opening local workspace…'
                  : 'Your code stays local. You stay in control.'}
              </span>
            </div>
          ) : (
            <>
              <div className="page-heading">
                <div>
                  <div className="eyebrow">TASK / {task.id.slice(0, 8).toUpperCase()}</div>
                  <h1>{task.title}</h1>
                  <p>A dedicated workspace. A clear view of the work.</p>
                </div>
                <button className="primary" disabled={busy} onClick={() => open('agent')}>
                  <Plus size={16} />
                  Add agent
                </button>
              </div>
              <div className="task-meta">
                <Badge status={task.status} />
                <span>
                  <FolderGit2 size={14} />
                  {workspaces.length} repositories
                </span>
                <span>
                  <Terminal size={14} />
                  {agents.length} agents
                </span>
                <span className="meta-end">
                  <ShieldCheck size={14} />
                  Read-only prototype
                </span>
              </div>
              <div className="tabs">
                {nav.map(([id, Icon]) => (
                  <button
                    className={tab === id ? 'selected' : ''}
                    key={id}
                    onClick={() => setTab(id)}
                  >
                    <Icon size={15} />
                    {labels[id]}
                    {id === 'approvals' && pending > 0 && <span className="count">{pending}</span>}
                  </button>
                ))}
              </div>
              {tab === 'overview' && (
                <>
                  <div className="overview-grid">
                    <section className="panel">
                      <div className="panel-heading">
                        <h2>Repository workspaces</h2>
                        <span className="subtle">{workspaces.length} CONNECTED</span>
                      </div>
                      <p className="panel-description">
                        Task-owned worktrees. Original repositories stay separate.
                      </p>
                      {workspaces.map((w) => (
                        <article className="workspace-item" key={w.repo_id}>
                          <span className="repo-icon">
                            <FolderGit2 size={23} />
                          </span>
                          <div>
                            <h3>{w.repo_name}</h3>
                            <div className="branch">
                              <GitBranch size={13} />
                              {w.branch}
                            </div>
                            <code title={w.path}>{w.path}</code>
                          </div>
                          <Badge status={w.status ? 'changes' : 'clean'} />
                        </article>
                      ))}
                      <button className="panel-link" onClick={() => setTab('changes')}>
                        Inspect repository changes <ArrowUpRight size={14} />
                      </button>
                    </section>
                    <section className="panel agents-panel">
                      <div className="panel-heading">
                        <h2>Your agents</h2>
                        <button
                          className="icon-button"
                          aria-label="Add task agent"
                          onClick={() => open('agent')}
                        >
                          <Plus size={16} />
                        </button>
                      </div>
                      <p className="panel-description">
                        Assignments with a real runtime behind them.
                      </p>
                      {agents.map((a) => (
                        <article className="agent-item" key={a.id}>
                          <span className={'agent-icon ' + a.runtime}>
                            {a.runtime === 'codex' ? <Terminal size={19} /> : <span>✳</span>}
                          </span>
                          <div>
                            <h3>{a.name}</h3>
                            <small>
                              {a.runtime === 'codex' ? 'OpenAI Codex' : 'Claude Code'} · {a.status}
                            </small>
                          </div>
                          <button
                            className="secondary small"
                            disabled={busy || a.status === 'running'}
                            onClick={() => open('launch', a.id)}
                          >
                            Inspect <ArrowUpRight size={13} />
                          </button>
                        </article>
                      ))}
                      {!agents.length && (
                        <div className="inline-empty">
                          <Terminal size={27} />
                          <h3>A fresh pair of eyes.</h3>
                          <p>Add Codex or Claude Code to inspect a task repository.</p>
                          <button className="secondary small" onClick={() => open('agent')}>
                            <Plus size={14} />
                            Add your first agent
                          </button>
                        </div>
                      )}
                    </section>
                  </div>
                  <section className="panel recent">
                    <div className="panel-heading">
                      <h2>Recent activity</h2>
                      <button className="text-button" onClick={() => setTab('activity')}>
                        View all <ArrowUpRight size={14} />
                      </button>
                    </div>
                    {events.slice(0, 4).map((e) => (
                      <div className="activity-row" key={e.id}>
                        <span className="event-mark">
                          <Activity size={14} />
                        </span>
                        <div>
                          <b>{e.kind.replaceAll('.', ' / ')}</b>
                          <p>{e.detail}</p>
                        </div>
                        <time>
                          {new Date(e.created_at).toLocaleTimeString([], {
                            hour: '2-digit',
                            minute: '2-digit',
                          })}
                        </time>
                      </div>
                    ))}
                  </section>
                </>
              )}
              {tab === 'sessions' && (
                <section className="panel sessions-panel">
                  <div className="panel-heading">
                    <h2>
                      <Terminal size={17} /> Session console
                    </h2>
                    <span className="subtle">LAST 128 KiB PER SESSION</span>
                  </div>
                  {sessions.length ? (
                    <>
                      <div className="session-switch">
                        {sessions.map((s) => (
                          <button
                            className={s.id === session?.id ? 'selected' : ''}
                            key={s.id}
                            onClick={() => setSelectedSession(s.id)}
                          >
                            {s.runtime}
                            <Badge status={s.status} />
                          </button>
                        ))}
                      </div>
                      {session && (
                        <>
                          <div className="session-info">
                            <div>
                              <strong>{agents.find((a) => a.id === session.agent_id)?.name}</strong>
                              <p>{session.prompt}</p>
                              <code>
                                {workspaces.find((w) => w.repo_id === session.repo_id)?.path}
                              </code>
                            </div>
                            {active(session.status) && (
                              <button
                                className="secondary small"
                                disabled={busy || session.status === 'cancelling'}
                                onClick={() => run(() => api.cancelSession(session.id))}
                              >
                                <Square size={12} />
                                Stop session
                              </button>
                            )}
                          </div>
                          <pre className="terminal-output" aria-label="Session output">
                            {readableOutput(session.output) ||
                              'Process started. Waiting for runtime output…'}
                          </pre>
                          {session.status === 'failed' && (
                            <p className="session-error" role="alert">
                              The CLI session failed. Inspect the captured error above; a local
                              login check does not prove provider access. Resolve authentication or
                              connectivity before retrying.
                            </p>
                          )}
                          <div className="session-foot">
                            <Badge status={session.status} />
                            <span>
                              CLI turn status only · task verification remains independent
                            </span>
                          </div>
                        </>
                      )}
                    </>
                  ) : (
                    <div className="inline-empty large">
                      <Terminal size={32} />
                      <h3>No sessions yet</h3>
                      <p>Start a read-only inspection from an agent in Overview.</p>
                      <button className="secondary" onClick={() => setTab('overview')}>
                        Go to overview <ArrowUpRight size={14} />
                      </button>
                    </div>
                  )}
                </section>
              )}
              {tab === 'changes' && (
                <section className="panel">
                  <div className="panel-heading">
                    <h2>
                      <GitCompareArrows size={17} /> Repository changes
                    </h2>
                    <button className="text-button" disabled={busy} onClick={() => run(refreshAll)}>
                      <RefreshCw size={14} />
                      Refresh Git
                    </button>
                  </div>
                  <p className="panel-description">
                    Read from Git in each task worktree. No automatic commits or integration.
                  </p>
                  {workspaces.map((w) => (
                    <article className="change-item" key={w.repo_id}>
                      <div className="panel-heading">
                        <h3>
                          <FolderGit2 size={17} />
                          {w.repo_name}
                        </h3>
                        <Badge status={w.status ? 'changes' : 'clean'} />
                      </div>
                      <div className="branch">
                        <GitBranch size={13} />
                        {w.branch}
                      </div>
                      {w.status && <pre className="git-status">{w.status}</pre>}
                      <pre className="diff">{w.diff || 'No tracked changes to review.'}</pre>
                    </article>
                  ))}
                </section>
              )}
              {tab === 'approvals' && (
                <section className="panel">
                  <div className="panel-heading">
                    <h2>
                      <ShieldCheck size={17} /> Approval records
                    </h2>
                    <button className="secondary small" onClick={() => open('approval')}>
                      <Plus size={14} />
                      Request approval
                    </button>
                  </div>
                  <p className="panel-description">
                    Revision-bound human decisions. These records do not authorize or enforce CLI
                    operations.
                  </p>
                  {approvals.length ? (
                    approvals.map((a) => (
                      <article className="approval-item" key={a.id}>
                        <div>
                          <h3>{a.summary}</h3>
                          <code>Revision: {a.revision}</code>
                        </div>
                        <Badge status={a.status} />
                        {a.status === 'pending' && (
                          <div className="actions">
                            <button
                              className="secondary small"
                              disabled={busy}
                              onClick={() =>
                                run(() => api.resolveApproval(a.id, a.revision, 'denied'))
                              }
                            >
                              Deny
                            </button>
                            <button
                              className="primary small"
                              disabled={busy}
                              onClick={() =>
                                run(() => api.resolveApproval(a.id, a.revision, 'approved'))
                              }
                            >
                              <Check size={14} />
                              Approve revision
                            </button>
                          </div>
                        )}
                      </article>
                    ))
                  ) : (
                    <div className="inline-empty large">
                      <ShieldCheck size={32} />
                      <h3>Nothing waiting on you.</h3>
                      <p>New revision-bound approval requests will appear here.</p>
                    </div>
                  )}
                </section>
              )}
              {tab === 'activity' && (
                <section className="panel">
                  <div className="panel-heading">
                    <h2>
                      <Activity size={17} /> Durable activity
                    </h2>
                    <span className="subtle">LATEST 200 EVENTS</span>
                  </div>
                  {events.map((e) => (
                    <div className="activity-row" key={e.id}>
                      <span className="event-mark">
                        <ArrowDownLeft size={14} />
                      </span>
                      <div>
                        <b>{e.kind}</b>
                        <p>{e.detail}</p>
                      </div>
                      <time>{new Date(e.created_at).toLocaleString()}</time>
                    </div>
                  ))}
                </section>
              )}
            </>
          )}
        </div>
        <footer>
          <span>
            <span className="live-dot" />
            Embedded control plane
          </span>
          <span>AgentSpaces / native prototype</span>
          <span>
            Git-backed workspaces <GitBranch size={12} />
          </span>
        </footer>
      </main>
      <dialog
        ref={modalRef}
        onCancel={(e) => {
          if (busy) e.preventDefault();
          else setDialog(null);
        }}
        className="dialog"
      >
        <form onSubmit={submit}>
          <div className="dialog-heading">
            <span className="eyebrow">YOUR WORKSPACE, WITH INTENT</span>
            <button
              type="button"
              className="icon-button"
              aria-label="Close dialog"
              disabled={busy}
              onClick={() => setDialog(null)}
            >
              <X size={18} />
            </button>
          </div>
          <h2>
            {
              {
                space: 'Create a space',
                repo: 'Connect a repository',
                task: 'Start a task',
                agent: 'Add an agent',
                launch: 'Start a read-only inspection',
                approval: 'Request a decision',
              }[dialog || 'space']
            }
          </h2>
          <p className="dialog-description">
            {
              {
                space: 'A lasting home for a product, idea, or initiative.',
                repo: 'Use the absolute path to an existing local Git repository.',
                task: 'Each selected repository gets a separate task-owned Git worktree.',
                agent: 'Create an identity, then assign an inspection to its runtime.',
                launch:
                  'The selected CLI runs in the task worktree. Write tools and approval bypasses are disabled.',
                approval: 'Describe the exact proposal and pin the revision you want reviewed.',
              }[dialog || 'space']
            }
          </p>
          {error && (
            <div className="notice error" role="alert">
              {error}
            </div>
          )}
          <label htmlFor="form-text">
            {dialog === 'repo'
              ? 'Repository path'
              : dialog === 'launch'
                ? 'Assignment'
                : dialog === 'approval'
                  ? 'Proposal'
                  : dialog === 'task'
                    ? 'Task title'
                    : dialog === 'agent'
                      ? 'Agent name'
                      : 'Space name'}
          </label>
          {dialog === 'launch' ? (
            <textarea
              id="form-text"
              autoFocus
              required
              maxLength={16000}
              rows={5}
              value={text}
              onChange={(e) => setText(e.target.value)}
              placeholder="Inspect this repository and summarize its purpose and any risks."
            />
          ) : (
            <input
              id="form-text"
              autoFocus
              required
              maxLength={dialog === 'repo' ? 4096 : 240}
              value={text}
              onChange={(e) => setText(e.target.value)}
              placeholder={
                dialog === 'repo'
                  ? '/path/to/your/repository'
                  : dialog === 'space'
                    ? 'e.g. Platform engineering'
                    : dialog === 'task'
                      ? 'e.g. Review the authentication flow'
                      : dialog === 'agent'
                        ? 'e.g. Code reviewer'
                        : 'Describe the proposed change'
              }
            />
          )}
          {dialog === 'task' && (
            <fieldset>
              <legend>Attach repositories</legend>
              {repos.map((r) => (
                <label className="checkbox-label" key={r.id}>
                  <input
                    type="checkbox"
                    checked={repoIds.includes(r.id)}
                    onChange={(e) =>
                      setRepoIds((v) =>
                        e.target.checked ? [...v, r.id] : v.filter((x) => x !== r.id),
                      )
                    }
                  />
                  <FolderGit2 size={17} />
                  <span>
                    {r.name}
                    <small>{r.path}</small>
                  </span>
                </label>
              ))}
              {!repos.length && <p>Connect a local repository before creating a task.</p>}
            </fieldset>
          )}
          {dialog === 'agent' && (
            <>
              <label htmlFor="runtime">Runtime</label>
              <select id="runtime" value={runtime} onChange={(e) => setRuntime(e.target.value)}>
                <option value="codex">OpenAI Codex</option>
                <option value="claude">Claude Code</option>
              </select>
            </>
          )}
          {dialog === 'launch' && (
            <>
              <label htmlFor="repository">Task repository</label>
              <select
                id="repository"
                required
                value={repoId}
                onChange={(e) => setRepoId(e.target.value)}
              >
                {workspaces.map((w) => (
                  <option key={w.repo_id} value={w.repo_id}>
                    {w.repo_name}
                  </option>
                ))}
              </select>
              <p className="field-hint">
                Sessions stop on normal app exit. No background continuation.
              </p>
            </>
          )}
          {dialog === 'approval' && (
            <>
              <label htmlFor="revision">Exact revision or content digest</label>
              <input
                id="revision"
                required
                value={revision}
                onChange={(e) => setRevision(e.target.value)}
                placeholder="e.g. proposal-v1 / SHA-256"
              />
            </>
          )}
          <div className="dialog-actions">
            <button
              className="secondary"
              type="button"
              disabled={busy}
              onClick={() => setDialog(null)}
            >
              Cancel
            </button>
            <button
              className="primary"
              type="submit"
              disabled={busy || !text.trim() || (dialog === 'task' && !repoIds.length)}
            >
              {busy ? <Loader2 size={15} className="spin" /> : <Plus size={15} />}{' '}
              {busy
                ? 'Working…'
                : dialog === 'launch'
                  ? 'Start inspection'
                  : dialog === 'repo'
                    ? 'Connect repository'
                    : dialog === 'approval'
                      ? 'Request approval'
                      : 'Create ' + dialog}
            </button>
          </div>
        </form>
      </dialog>
    </div>
  );
}
createRoot(document.getElementById('root')!).render(<App />);
