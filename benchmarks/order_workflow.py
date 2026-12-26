"""Offline Order lifecycle benchmark. Uses real Git, AgentSpaces CLI and MCP in throwaway workspaces."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import secrets
import statistics
import subprocess
import sys
import tempfile
import time

PAY = """import sqlite3

def total(amount):
    with sqlite3.connect(":memory:") as db:
        return db.execute("SELECT ?", (amount,)).fetchone()[0]
"""
FILES = {
    "src/pay/billing.py": PAY,
    "src/auth/login.py": "def allowed(user):\n    return bool(user)\n",
    "tests/test_pay.py": "from src.pay.billing import total\ndef test_total():\n    assert total(12) == 12\n",
    "pyproject.toml": '[project]\nname = "billing"\nversion = "0.1.0"\n',
}
ENTRY = "src/pay/billing.py"
# A known answer for the validator. No model is credited for these decisions.
RULES = """## Language

- L1 | python | function | .
  Require: Use a context manager for transaction scope
  Avoid: Unconditional commit in finally
  Evidence: {cite}
  Check: Raise inside the transaction and verify rollback

## Framework

- F1 | sqlite3 | function | src/pay/
  Require: Bind query values as parameters
  Avoid: Formatting SQL with user input
  Evidence: {cite}
  Check: A string containing quotes round-trips without changing the query

## Repository

- R1 | billing | flow | src/pay/
  Require: Route payment totals through billing.total
  Avoid: Recomputing totals in callers
  Evidence: {cite}
  Check: The billing entry point returns the submitted amount

## Observations
"""


def require(condition, message):
    if not condition:
        raise AssertionError(message)


class Trial:
    def __init__(self, binary, root):
        self.root = root
        self.ws = root / "test workspace"
        self.base = [binary, "--workspace", self.ws]
        self.env = {k: v for k, v in os.environ.items()
                    if not k.startswith(("AGENTSPACES_", "GIT_", "CODEX_"))}
        self.env.update(GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull,
                        GIT_TERMINAL_PROMPT="0", GIT_ALLOW_PROTOCOL="file")
        self.cases = []
        self.probes = {}
        self.times = {}

    def run(self, *args, data=None, cwd=None, reject=None):
        p = subprocess.run(args, cwd=cwd or self.root, env=self.env, input=data,
                           capture_output=True, text=True, encoding="utf8", timeout=60)
        if reject is not None:
            require(p.returncode != 0 and reject.lower() in p.stderr.lower(),
                    f"expected rejection containing {reject!r}, got {p.returncode} {p.stderr[:200]}")
        elif p.returncode:
            raise RuntimeError(f"{Path(args[0]).name} exited {p.returncode}: {p.stderr[:350]}")
        return p.stdout

    def cli(self, *args, reject=None):
        out = self.run(*self.base, *args, reject=reject)
        if not reject and out.strip().startswith(("{", "[")):
            return json.loads(out)
        return out

    def rpc(self, tool, args, *, allow_block=False):
        messages = [
            {"id": 1, "method": "initialize", "params": {"protocolVersion": "2025-11-25",
             "capabilities": {}, "clientInfo": {"name": "order-benchmark", "version": "1"}}},
            {"method": "notifications/initialized", "params": {}},
            {"id": 2, "method": "tools/call", "params": {"name": tool, "arguments": args}},
        ]
        data = "".join(json.dumps(dict(m, jsonrpc="2.0")) + "\n" for m in messages)
        output = self.run(*self.base, "mcp", data=data)
        response = json.loads(output.splitlines()[-1])
        result = response.get("result", {})
        if allow_block and (response.get("error") or result.get("isError")):
            require("order" in output.lower(), "completion failed for an unrelated reason")
            return None
        require(response.get("id") == 2 and not result.get("isError") and "structuredContent" in result,
                f"{tool} failed: {response.get('error', {}).get('message', 'tool error')}")
        return result["structuredContent"]

    def register(self, task, key=None, **extra):
        return self.rpc("register_agent", dict(space="demo", task=task, activity="Inspect billing",
                        registration_key=key or secrets.token_hex(32), **extra))

    def commit(self, folder, message):
        self.run("git", "add", ".", cwd=folder)
        self.run("git", "-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                 "commit", "-qm", message, cwd=folder)

    def source(self, name):
        path = self.root / name
        path.mkdir()
        self.run("git", "init", "-q", cwd=path)
        for rel, content in FILES.items():
            (path / rel).parent.mkdir(parents=True, exist_ok=True)
            (path / rel).write_text(content, encoding="utf8")
        self.commit(path, "baseline")
        return path

    def attach(self, task, src, name="app"):
        return self.cli("task", "attach", "demo", task, name, "--from", src)

    def check(self, name, actual, expected):
        require(actual == expected, f"{name}: expected {expected!r}, got {actual!r}")
        self.cases.append(name)

    def action(self, name, response, expected, repo="app"):
        actions = [a for a in response["order_actions"] if a["repository"] == repo]
        self.check(name, [(a["action"], a["order_ready"]) for a in actions],
                   [(expected, expected == "apply_approved")])
        return actions[0]

    def measure(self, label, fn):
        start = time.perf_counter()
        result = fn()
        self.times[label] = round((time.perf_counter() - start) * 1000, 1)
        return result

    def exercise(self):
        self.cli("init")
        self.cli("space", "create", "demo", "--title", "Demo")
        for task in ("first", "second", "late", "manual", "race-a", "race-b", "legacy", "existing", "empty"):
            self.cli("task", "create", "demo", task, "--title", task)
        src = self.source("billing")
        repo = self.attach("first", src)
        draft = Path(repo["order_path"])
        self.check("fresh attach waits for writer", draft.exists(), False)
        reviewer = self.register("second", role="reviewer")
        self.check("repo-free discovery", reviewer["order_actions"], [])
        self.attach("second", src)
        workflow = lambda a: self.cli("agent", "workflow", a["agent_id"])
        self.action("reviewer cannot claim draft", workflow(reviewer), "await_author")
        child = self.register("second", parent_agent_id=reviewer["agent_id"], role="developer")
        self.action("child cannot claim draft", child, "await_author")
        key = secrets.token_hex(32)
        author = self.measure("fresh_registration_ms", lambda: self.register("first", key))
        a = self.action("new repo assigns writer", author, "author_draft")
        self.check("assigned path and identity", (Path(a["draft_path"]) == draft,
                   a["author_agent"] == author["agent_id"]), (True, True))
        fields = ["assignment_path", "todo_path", "memory_path"]
        self.check("embedded prompts", all("<!-- Agent prompt:" in p.read_text(encoding="utf8")
                   for p in [draft, *(Path(author[f]) for f in fields)]), True)
        self.action("other Task coordinates", workflow(reviewer), "coordinate")
        original = draft.read_bytes()
        Path(author["todo_path"]).write_text("# TODO\n- [>] inspect billing\n", encoding="utf8")
        retry = self.register("first", key)
        self.check("reconnect preserves run, notes and draft",
                   (retry["run_id"] == author["run_id"], draft.read_bytes() == original,
                    "inspect billing" in Path(retry["todo_path"]).read_text()), (True, True, True))
        aid = author["agent_id"]
        self.cli("agent", "check", aid, reject="TODO.md")
        self.cases.append("unfinished notes blocked")
        for field, value in zip(fields, ["Outcome: audit\nScope: billing\nCheck: verify citations",
                                         "- [x] inspected", "Evidence: inspected\nNext: owner review"]):
            Path(author[field]).write_text(value + "\n", encoding="utf8")
        self.cli("agent", "finish", aid, "--summary", "early", reject="ORDER.md")
        self.cases.append("unfinished Order blocks completion")

        def order(command, *args, reject=None):
            return self.cli("task", "order-" + command, "demo", "first", "app", *args, reject=reject)

        scan = order("scan")
        self.check("coverage includes unrelated areas", (scan["tracked"], scan["missing_groups"]), (4, 4))
        location = ENTRY + ":1-5"
        blob = self.run("git", "rev-parse", "HEAD:" + ENTRY, cwd=src).strip()
        citation = location + "@" + blob
        header = draft.read_text(encoding="utf8").split("## Language")[0]
        body = header + RULES.format(cite=citation)
        draft.write_text(body, encoding="utf8")
        order("check", reject="missing order-read")
        self.cases.append("real hash without read receipt rejected")
        self.check("citation matches Git", order("read", location, "--agent", aid)["citation"], citation)
        order("check", reject="unsampled")
        self.cases.append("ticket-only investigation rejected")
        for rel in sorted(FILES.keys() - {ENTRY}):
            order("read", rel + ":1-" + str(len(FILES[rel].splitlines())), "--agent", aid)
        self.check("three layers verified", order("check")["verified_rules"], 3)
        self.action("validated draft waits for owner", workflow(author), "request_owner_review")
        order("for", ENTRY, reject="No approved Order")
        self.check("preview allowed only with draft flag",
                   order("for", ENTRY, "--draft")["matched_rules"], 3)
        approved = body.replace("status: draft", "status: approved")
        draft.write_text(approved, encoding="utf8")  # simulated owner in disposable workspace
        saved = draft.read_bytes()
        self.action("owner approval enables author", workflow(author), "apply_approved")
        self.action("approved Order reused across Tasks", workflow(reviewer), "apply_approved")
        self.cli("agent", "check", aid)
        self.cases.append("complete notes and approved Order pass")
        for file, count in [("src/pay/refund.py", 3), ("src/payment/refund.py", 1), ("README.md", 0)]:
            self.check("scoped rules " + file, order("for", file)["matched_rules"], count)
        reused = self.measure("reuse_registration_ms", lambda: self.register("first", key))
        self.action("reconnect with existing Order", reused, "apply_approved")
        self.check("no redraft or additional reads", (draft.read_bytes() == saved,
                   len(order("scan")["reads"])), (True, 4))
        # A new session, new Task, upstream already reviewed by someone else.
        self.attach("existing", src)
        existing = self.register("existing")
        self.action("fresh developer inherits existing approved Order", existing, "apply_approved")
        self.check("approved Order unchanged after new registration", draft.read_bytes() == saved, True)
        self.history(repo, author, reviewer, workflow, order)
        completion = self.rpc("report_activity", dict(registration_key=key, run_id=author["run_id"],
                              status="completed", expected_version=0, activity="Submitting change"),
                              allow_block=True)
        self.probes["stale_mcp_completion_accepted"] = completion is not None
        self.check("stale Order blocks MCP completion", completion is not None, False)
        state = self.cli("agent", "inspect", aid, "--json")
        self.check("rejection preserves unfinished status", state["status"] == "completed", False)
        self.other_cases(src, saved, draft, workflow)

    def history(self, repo, author, reviewer, workflow, order):
        checkout = Path(repo["path"])
        (checkout / "README.md").write_text("New docs\n")
        self.commit(checkout, "unrelated documentation")
        self.action("unchanged evidence reused at new HEAD", workflow(author), "apply_approved")
        shared = Path(repo["order_path"])
        original = shared.read_bytes()
        reads = len(order("scan")["reads"])
        (checkout / ENTRY).write_text(PAY + "\ndef another_feature():\n    return 42\n")
        self.commit(checkout, "unrelated change in the cited file")
        self.action("unrelated same-file edit preserves approval", workflow(author), "apply_approved")
        self.check("all cited ranges reused", len(order("check")["reused_rules"]), 3)
        scan = order("scan")
        self.check("no synthesized reads or rewritten Order",
                   (len(scan["reads"]), len(scan["reused_samples"]), shared.read_bytes() == original),
                   (reads, 1, True))
        (checkout / ENTRY).write_text("# Billing module\n" + PAY)
        self.commit(checkout, "insert header before the cited range")
        self.action("shifted but unchanged block", workflow(author), "apply_approved")
        self.check("shifted range remapped without rewriting",
                   (order("check")["reused_rules"][0]["current_start"], shared.read_bytes() == original),
                   (2, True))
        new = checkout / "src/refunds/new.py"
        new.parent.mkdir()
        new.write_text("def refund(): pass\n")
        self.commit(checkout, "new feature area")
        self.action("new unsampled group stops reuse", workflow(author), "review_required")
        self.check("one missing group", order("scan")["missing_groups"], 1)
        order("read", "src/refunds/new.py:1-1", "--agent", author["agent_id"])
        self.action("sampling closes new gap", workflow(author), "apply_approved")
        def total():
            return int(self.run(sys.executable, "-B", "-c",
                       "from src.pay.billing import total; print(total(12))", cwd=checkout))
        self.check("billing baseline", total(), 12)
        (checkout / ENTRY).write_text(PAY.replace("SELECT ?", "SELECT ? + 1"))
        self.check("working tree behavior actually changed", total(), 13)
        self.probes["dirty_checkout_ready"] = workflow(author)["order_actions"][0]["order_ready"]
        self.commit(checkout, "change cited behavior")
        self.action("changed citation blocks reuse", workflow(author), "review_required")
        order("for", ENTRY, reject="evidence changed")
        self.cases.append("stale rules unavailable to path lookup")
        self.action("earlier checkout stays valid", workflow(reviewer), "apply_approved")
        # Keep scope and notes current so the rejection must come from Order.
        Path(author["assignment_path"]).write_text(
            "Outcome: audit checkout\nScope: billing and refunds\nCheck: verify citations\n"
            f"Path: app README.md\nPath: app src/refunds/new.py\nPath: app {ENTRY}\n", encoding="utf8")
        Path(author["todo_path"]).write_text("- [x] checked changed billing evidence\n", encoding="utf8")
        Path(author["memory_path"]).write_text(
            "Evidence: order-for rejected the changed billing citation\nNext: review billing rule\n",
            encoding="utf8")
        result = subprocess.run(
            [*self.base, "agent", "check", author["agent_id"]], cwd=self.root, env=self.env,
            capture_output=True, timeout=60)
        self.probes["stale_agent_check_exit"] = result.returncode
        self.check("stale Order blocks CLI check", result.returncode != 0 and
                   b"order" in (result.stdout + result.stderr).lower(), True)

    def other_cases(self, src, saved, draft, workflow):
        empty = self.root / "empty"
        empty.mkdir()
        self.run("git", "init", "-q", cwd=empty)
        self.run("git", "-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                 "commit", "--allow-empty", "-qm", "empty baseline", cwd=empty)
        self.attach("empty", empty)
        blank = self.register("empty")
        self.check("empty initial commit cannot claim verified rules",
                   blank["order_actions"][0]["order_ready"], False)
        self.probes["empty_initial_commit_action"] = blank["order_actions"][0]["action"]
        key = secrets.token_hex(32)
        late = self.register("late", key)
        self.attach("late", src)
        self.attach("late", self.source("second repo"), "other")
        report = self.rpc("report_activity", dict(registration_key=key, run_id=late["run_id"],
                         status="working", expected_version=0, activity="Checking repositories"))
        feedback = report["workflow"]
        self.action("late attach reuses approved upstream", feedback, "apply_approved")
        self.action("second repo independently needs Order", feedback, "author_draft", "other")
        self.check("CLI and MCP agree", workflow(late) == feedback, True)
        self.check("approved Order bytes preserved", draft.read_bytes() == saved, True)
        for task, content, expected in [
            ("manual", "# Existing owner notes\n", "preserve_existing"),
            ("legacy", "---\ntype: order\nrevision: 1\nstatus: approved\n---\n# Legacy\n", "review_required")
        ]:
            path = Path(self.attach(task, self.source(task))["order_path"])
            path.write_bytes(content.encode())
            self.action(task + " guidance handled safely", self.register(task), expected)
            self.check(task + " contents preserved", path.read_bytes(), content.encode())
        fresh = self.source("racing upstream")
        for task in ("race-a", "race-b"):
            self.attach(task, fresh)
        with ThreadPoolExecutor(max_workers=2) as pool:
            pair = list(pool.map(self.register, ["race-a", "race-b"]))
        actions = [r["order_actions"][0] for r in pair]
        self.check("concurrent registrations elect one writer",
                   sorted(a["action"] for a in actions), ["author_draft", "coordinate"])
        self.check("both see the same owner", len({a["author_agent"] for a in actions}), 1)
        writer = next(a for a in actions if a["action"] == "author_draft")
        self.check("winner matches disk", "author_agent: " + writer["author_agent"] in
                   Path(writer["draft_path"]).read_text(encoding="utf8"), True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("runs must be positive")
    binary = args.binary.resolve(strict=True)
    results = []
    for i in range(args.runs):
        with tempfile.TemporaryDirectory(prefix="order-bench-") as temp:
            trial = Trial(binary, Path(temp))
            try:
                trial.exercise()
            except Exception:
                print(f"Trial {i+1} stopped after {len(trial.cases)} cases: {trial.cases[-1:]}", file=sys.stderr)
                raise
            results.append({"cases": trial.cases, "probes": trial.probes, "timings": trial.times})
            print(f"Trial {i+1}: {len(trial.cases)} checks passed. Probes {trial.probes}", flush=True)
    stable = all(r["cases"] == results[0]["cases"] and r["probes"] == results[0]["probes"] for r in results)
    summary = {"binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
               "reproducible": stable if len(results) > 1 else None, "runs": len(results), "checks_per_run": len(results[0]["cases"]),
               "checks": results[0]["cases"], "probes": results[0]["probes"],
               "median_ms": {k: statistics.median(r["timings"][k] for r in results) for k in results[0]["timings"]},
               "samples": [{"probes": r["probes"], "timings": r["timings"]} for r in results]}
    if args.output:
        args.output.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf8")
    require(stable, "workflow decisions varied across runs")


if __name__ == "__main__":
    main()
