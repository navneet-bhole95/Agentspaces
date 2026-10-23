import { invoke } from '@tauri-apps/api/core';
export type Space = { id: string; name: string; created_at: string };
export type Repo = { id: string; path: string; name: string };
export type Task = {
  id: string;
  space_id: string;
  title: string;
  status: string;
  created_at: string;
};
export type Workspace = {
  repo_id: string;
  repo_name: string;
  path: string;
  branch: string;
  status: string;
  diff: string;
};
export type Agent = {
  id: string;
  task_id: string;
  name: string;
  runtime: string;
  status: string;
  created_at: string;
};
export type Approval = {
  id: string;
  task_id: string;
  agent_id: string | null;
  summary: string;
  revision: string;
  status: string;
  created_at: string;
};
export type Event = {
  id: number;
  task_id: string | null;
  kind: string;
  detail: string;
  created_at: string;
};
export type Diagnostic = {
  runtime: string;
  version: string;
  authenticated: boolean;
  supported: boolean;
  detail: string;
};
export type Session = {
  id: string;
  agent_id: string;
  repo_id: string;
  runtime: string;
  status: string;
  output: string;
  prompt: string;
  created_at: string;
  finished_at: string | null;
};
export const api = {
  spaces: () => invoke<Space[]>('list_spaces'),
  createSpace: (name: string) => invoke<Space>('create_space', { name }),
  repos: () => invoke<Repo[]>('list_repos'),
  registerRepo: (path: string) => invoke<Repo>('register_repo', { path }),
  tasks: (spaceId: string) => invoke<Task[]>('list_tasks', { spaceId }),
  createTask: (spaceId: string, title: string, repoIds: string[]) =>
    invoke<Task>('create_task', { spaceId, title, repoIds }),
  workspaces: (taskId: string) => invoke<Workspace[]>('task_workspaces', { taskId }),
  agents: (taskId: string) => invoke<Agent[]>('list_agents', { taskId }),
  createAgent: (taskId: string, name: string, runtime: string) =>
    invoke<Agent>('create_agent', { taskId, name, runtime }),
  approvals: (taskId: string) => invoke<Approval[]>('list_approvals', { taskId }),
  requestApproval: (taskId: string, summary: string, revision: string) =>
    invoke<Approval>('request_approval', { taskId, summary, revision }),
  resolveApproval: (id: string, revision: string, decision: string) =>
    invoke<void>('resolve_approval', { id, revision, decision }),
  events: (taskId: string) => invoke<Event[]>('list_events', { taskId }),
  diagnostics: () => invoke<Diagnostic[]>('runtime_diagnostics'),
  sessions: (taskId: string) => invoke<Session[]>('list_sessions', { taskId }),
  launchAgent: (agentId: string, repoId: string, prompt: string) =>
    invoke<string>('launch_agent', { agentId, repoId, prompt }),
  cancelSession: (sessionId: string) => invoke<void>('cancel_session', { sessionId }),
};
