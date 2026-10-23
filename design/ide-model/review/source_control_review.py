"""Read-only Source Control checks against the current served design model."""
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
import json
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
EXPECTED = {
    "Persist task sessions": {"id": "TASK-184", "repos": ["agentspaces", "northstar-api"], "agent": "UI reviewer", "branch": "task/session-state", "repo_count": 2, "file": "main.tsx"},
    "Review workspace events": {"id": "TASK-179", "repos": ["event-store"], "agent": "Git inspector", "branch": "task/event-cursor", "repo_count": 1, "file": "cursor.rs"},
    "Add runtime capability view": {"id": "TASK-172", "repos": ["agentspaces"], "agent": "", "branch": "task/runtime-capabilities", "repo_count": 1, "file": "runtime.ts"},
}

class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(ROOT), **kwargs)
    def log_message(self, *_args):
        pass

server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
Thread(target=server.serve_forever, daemon=True).start()
base = f"http://127.0.0.1:{server.server_port}"
out = {"http": {}, "tasks": [], "checks": [], "errors": [], "external_requests": []}

try:
    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path="/usr/bin/chromium", headless=True, args=["--no-sandbox"])
        page = browser.new_page(viewport={"width": 1600, "height": 1000})
        page.set_default_timeout(5000)
        page.on("pageerror", lambda e: out["errors"].append(str(e)))
        page.on("request", lambda r: out["external_requests"].append(r.url) if not r.url.startswith(base) else None)
        resp = page.goto(base + "/workspace.html?view=source", wait_until="networkidle")
        out["http"]["workspace"] = resp.status
        out["http"]["css_loaded"] = page.evaluate("[...document.styleSheets].some(s=>s.href&&s.href.includes('workspace.css'))")
        out["http"]["js_loaded"] = page.evaluate("typeof window.getDesignState==='function'")
        assert resp.status == 200 and out["http"]["css_loaded"] and out["http"]["js_loaded"]

        for task, expect in EXPECTED.items():
            file_selection = {"initial": expect["file"]}
            page.locator('.subnav [data-action="source-subview"][data-value="Changes"]').click(force=True)
            page.locator("#terminal-agent")
            page.locator("#source-task-select").select_option(label=f"{task} · {expect['id']}")
            state = page.evaluate("window.getDesignState()")
            banner = page.locator(".source-task-banner").inner_text()
            assert state["task"] == task and expect["id"] in banner and task in banner
            assert state["selectedAgent"]["name"] == expect["agent"] if expect["agent"] else not state["selectedAgent"]
            statusbar = page.locator(".statusbar").inner_text()
            branch = page.locator("#branch-name").inner_text()
            repo_label = f"{expect['repo_count']} {'repository' if expect['repo_count'] == 1 else 'repositories'}"
            assert branch == expect["branch"] and repo_label in statusbar, {"task": task, "branch": branch, "statusbar": statusbar}
            assert state["sourceFile"] == expect["file"]
            if task == "Persist task sessions":
                page.locator('.source-file-row[data-file="style.css"]').click(force=True)
                assert page.evaluate("window.getDesignState().sourceFile") == "style.css"
                assert page.locator('.source-file-row.selected').inner_text().startswith("style.css")
                assert page.locator(".diff-header").inner_text().startswith("style.css · agentspaces")
                file_selection["after_click"] = page.locator(".diff-header").inner_text()
            elif task == "Review workspace events":
                page.locator('.source-file-row[data-file="replay.rs"]').click(force=True)
                assert page.evaluate("window.getDesignState().sourceFile") == "replay.rs"
                assert page.locator('.source-file-row.selected').inner_text().startswith("replay.rs")
                assert page.locator(".diff-header").inner_text().startswith("replay.rs · event-store")
                file_selection["after_click"] = page.locator(".diff-header").inner_text()
            names = page.locator(".source-repo-group .source-repo-heading b").all_inner_texts()
            assert names == expect["repos"], {"task": task, "repos": names, "expected": expect["repos"]}
            changes = page.locator("#view-content").inner_text()
            assert "task scope" in changes.lower()
            assert all(repo in changes for repo in expect["repos"])
            diff = page.locator(".diff-header").inner_text()
            assert expect["repos"][0] in diff

            # Worktree metadata is available as secondary disclosure, not a top-level section.
            details = page.locator("details.source-advanced")
            assert details.count() == 1 and not details.evaluate("e=>e.open")
            assert page.locator(".screen-main").inner_text().count("Worktree") == 0

            page.locator('.subnav [data-action="source-subview"][data-value="Reviews"]').click(force=True)
            review_text = page.locator("#view-content").inner_text()
            assert f"SUBMITTED CHANGE SETS · {task}" in review_text
            review_scope = {"Persist task sessions": ["2 repos", "northstar-api"],
                            "Review workspace events": ["event-store"],
                            "Add runtime capability view": ["agentspaces"]}[task]
            assert all(scope in review_text for scope in review_scope), {"task": task, "review": review_text, "required_scope": review_scope}
            other_repos = {"Persist task sessions": ["event-store"], "Review workspace events": ["northstar-api"], "Add runtime capability view": ["event-store", "northstar-api"]}[task]
            assert not any(repo in review_text for repo in other_repos), {"task": task, "review": review_text}

            page.locator('.subnav [data-action="source-subview"][data-value="Integration"]').click(force=True)
            integration_text = page.locator("#view-content").inner_text()
            assert f"PER-REPOSITORY OUTCOME · {task}" in integration_text
            integration_repos = page.locator(".integration-row .repo-badge").all_inner_texts()
            assert integration_repos == expect["repos"], {"task": task, "integration_repos": integration_repos}
            assert all(repo in integration_text for repo in expect["repos"])

            # Check the right selector remains tied to the selected Task after each Source Control switch.
            terminal = page.locator("#agent-dock #terminal-agent")
            if expect["agent"]:
                assert terminal.input_value() == expect["agent"] and not terminal.is_disabled()
            else:
                assert terminal.is_disabled()
            page.locator(".rail-button[data-view='agents']").click()
            assert page.evaluate("window.getDesignState().task") == task
            page.locator(".rail-button[data-view='source']").click()
            assert page.evaluate("window.getDesignState().task") == task
            out["tasks"].append({"task": task, "id": expect["id"], "repos": names, "review_repos": review_text,
                                 "integration_repos": integration_repos, "agent": expect["agent"],
                                 "status_branch": branch, "status_repo_count": repo_label,
                                 "file_selection": file_selection, "worktree_details_collapsed": True, "pass": True})

        # Source Control should fit at both reviewed viewport sizes.
        for w, h in [(1600, 1000), (1280, 820)]:
            page.set_viewport_size({"width": w, "height": h})
            page.locator('.subnav [data-action="source-subview"][data-value="Changes"]').click(force=True)
            m = page.evaluate("""()=>{const s=document.querySelector('.source-grid'),d=document.querySelector('#agent-dock'),r=d.getBoundingClientRect();
              return{width:innerWidth,doc:document.documentElement.scrollWidth,body:document.body.scrollWidth,
              sourceClient:s.clientWidth,sourceScroll:s.scrollWidth,dockRight:r.right,dockWidth:r.width}}""")
            m["global_ok"] = m["doc"] <= w and m["body"] <= w
            m["screen_ok"] = m["sourceScroll"] <= m["sourceClient"] + 1
            m["dock_ok"] = m["dockRight"] <= w and m["dockWidth"] >= 200
            assert m["global_ok"] and m["screen_ok"] and m["dock_ok"], m
            out["checks"].append({"viewport": [w, h], "global_ok": m["global_ok"], "screen_ok": m["screen_ok"], "dock_ok": m["dock_ok"]})
        assert not out["errors"], out["errors"]
        browser.close()
finally:
    server.shutdown()

(ROOT / "review" / "source_control_review.json").write_text(json.dumps(out, indent=2))
print(json.dumps({"http": out["http"], "tasks": [{"task":t["task"],"repos":t["repos"],"integration_repos":t["integration_repos"],
                  "status_branch":t["status_branch"],"status_repo_count":t["status_repo_count"],"file_selection":t["file_selection"],"pass":t["pass"]} for t in out["tasks"]],
                  "viewport_checks": out["checks"], "errors": out["errors"], "external_requests":out["external_requests"]}, indent=2))
