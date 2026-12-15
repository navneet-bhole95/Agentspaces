"""Run against a built agentspaces executable. Uses only disposable local repos."""
import argparse
from contextlib import closing
import hashlib
import json
import os
from pathlib import Path
import secrets
import sqlite3
import subprocess
import tempfile
import time

# Source text and expected behaviours are independent of the Rust extractor.
SOURCES = {
    "urls.py": """from django.urls import path
urlpatterns = [path("items/",listItems)]
def listItems():
    return fetchItems()
""",
    "Program.cs": """using Microsoft.AspNetCore.Builder;
class Program {
    void listItems() {fetchItems();}
    void bind(){app.MapGet("/items",listItems);}
}""",
    "api.py": """from fastapi import FastAPI
app = FastAPI()
@app.get("/items")
def listItems():
    return fetchItems()
""",
    "router.js": """import express from 'express';
const app = express();
app.get('/items', listItems);
cache.get('/decoy', ignored);
function listItems() { return fetchItems(); }
""",
    "web.ts": """import make from "fastify";
const server = make();
server.post('/items', listItems);
function listItems(): number { return fetchItems(); }
""",
    "page.tsx": "const listItems = () => <p>{fetchItems()}</p>;",
    "native.go": """package api
import "net/http"
func bind(){http.HandleFunc("/items",listItems)}
func listItems(){fetchItems()}""",
    "gin.go": """package api
import "github.com/gin-gonic/gin"
func routes() {r := gin.Default(); r.GET("/items",listItems)}
func listItems(){fetchItems()}""",
    "App.java": """import org.springframework.web.bind.annotation.GetMapping;
class App { @GetMapping("/items") void listItems() { fetchItems(); } }""",
    "Service.cs": "class Service { void listItems() { fetchItems(); } }",
    "app.rs": """use axum::Router;
fn listItems(){fetchItems();}
fn routes(){Router::new().route("/items",get(listItems));}
struct Session { native_session_ref: String }
fn read(s:Session) {let _ = s.native_session_ref;}""",
}
ROUTES = {"urls.py":"django", "Program.cs":"aspnet", "api.py":"fastapi", "router.js":"express", "web.ts":"fastify",
          "native.go":"net_http", "gin.go":"gin", "App.java":"spring", "app.rs":"axum"}
DECOYS = {"noise.js":"cache.get('/ignored', listItems); // function phantom() { fetchItems(); }",
          "notes.txt":"fn listItems(){fetchItems();}", ".gitignore":"ignored.py\n"}

def run(binary, root, size):
    src, ws = root / "sample", root / "workspace"
    src.mkdir()
    env = {k:v for k,v in os.environ.items() if not k.startswith(("AGENTSPACES_", "GIT_", "CODEX_"))}
    base = [binary, "--workspace", ws]
    times = {}
    def execute(*args):
        return subprocess.run(args, cwd=src, env=env, capture_output=True,
                              text=True, check=True, timeout=180).stdout
    def cli(*args):
        return execute(*base, *args)
    def timed(label, operation):
        start = time.perf_counter()
        value = operation()
        times[label] = round((time.perf_counter()-start)*1000, 1)
        return value
    def graph(task="first", term="", limit=500):
        return json.loads(cli("task","graph","demo",task,"app","--search",term,"--limit",str(limit)))
    for path, value in (SOURCES | DECOYS).items():
        (src/path).write_text(value, encoding="utf8")
    for i in range(size):
        (src/f"scale{i}.py").write_text(f"def scale{i}():\n    return step{i}()\n", encoding="utf8")
    execute("git","init","-q")
    execute("git","add",".")
    execute("git","-c","user.name=fixture","-c","user.email=test@example.org",
            "-c","commit.gpgsign=false","commit","-qm","fixture")
    cli("init")
    cli("space","create","demo","--title","Graph benchmark")
    def attach(task):
        cli("task","create","demo",task,"--title",task)
        return Path(json.loads(cli("task","attach","demo",task,"app","--from",src))["path"])
    cli("task","create","demo","first","--title","First")
    repo = ws/"spaces/demo/tasks/first/repos/app"
    repo.parent.mkdir(parents=True,exist_ok=True)
    timed("git_clone",lambda:execute("git","clone","--quiet","--no-hardlinks","--",src,repo))
    timed("cold_attach",lambda:cli("task","attach","demo","first","app"))
    db, = (ws/"graphs").glob("*/graph.sqlite3")
    def cached(name):
        with closing(sqlite3.connect(db)) as conn:
            return conn.execute("SELECT count(*) FROM facts WHERE name=?",(name,)).fetchone()[0]
    assert cached("listItems") >= len(SOURCES), "attachment did not populate the index"
    warm = timed("warm_query",lambda:graph(term="listItems"))
    assert warm["parsed"] == 0 and warm["reused"] == len(SOURCES)+len(DECOYS)-2+size, warm
    assert warm["syntax_errors"] == 0 and not warm["truncated"]
    assert warm == graph(term="listItems"), "non-deterministic graph"
    facts = warm["facts"]
    defs = {f["path"] for f in facts if f["kind"]=="def" and f["name"]=="listItems"}
    callers = {f["path"] for f in facts if f["kind"]=="call" and f["owner"]=="listItems" and f["name"]=="fetchItems"}
    candidates = graph(term="/")["facts"]
    routes = [(f["path"], f["provider"], f["owner"], f["name"]) for f in candidates if f["kind"]=="route_candidate"]
    assert defs == set(SOURCES), defs
    assert callers == set(SOURCES), callers
    assert len(routes)==len(ROUTES) and {(p,r) for p,r,_,_ in routes}==set(ROUTES.items()), routes
    assert all(path.strip().strip("/").endswith("items") and name=="listItems" for _,_,path,name in routes), routes
    assert {f["kind"] for f in graph(term="native_session_ref")["facts"]}=={"field","reference"}
    assert graph(term="phantom")["facts"]==[]
    assert graph(limit=1)["truncated"]
    (repo/"ignored.py").write_text("def phantom(): pass")
    timed("second_attach_including_clone",lambda:attach("second"))
    assert len(list((ws/"graphs").glob("*/graph.sqlite3")))==1
    (repo/"api.py").write_text("def replacement(): pass\n")
    delta=timed("one_edit",lambda:graph(term="replacement"))
    assert delta["parsed"]==1 and len(delta["facts"])==1
    assert not graph("second","replacement")["facts"]
    assert graph("second","listItems")["facts"]==facts
    # Renaming must reuse parsed facts under the new path.
    (repo/"api.py").rename(repo/"new_api.py")
    moved=graph(term="replacement")
    assert moved["parsed"]==0 and moved["facts"][0]["path"]=="new_api.py"
    (repo/"new_api.py").unlink()
    assert not graph(term="replacement")["facts"]
    assert not graph(term="phantom")["facts"]
    execute("git","-C",repo,"restore","--","api.py")
    assert graph(term="listItems")["facts"]==facts
    timed("mcp_watch_and_query",lambda:mcp(base,env,repo,cached))
    return dict(timing_ms=times,extra_files=size,definitions=len(defs),callers=len(callers),
                routes=len(routes),warm_reused=warm["reused"],one_edit_parsed=delta["parsed"],
                digest=hashlib.sha256(json.dumps(facts,sort_keys=True).encode()).hexdigest())

def mcp(base,env,repo,cached):
    key=secrets.token_hex(24)
    with subprocess.Popen([*base,"mcp"],env=env,stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE,text=True) as p:
        def send(method, params, i=None):
            message=dict(jsonrpc="2.0",method=method,params=params)
            if i:
                message["id"]=i
            p.stdin.write(json.dumps(message)+"\n")
            p.stdin.flush()
            if i:
                return json.loads(p.stdout.readline())["result"]
        def tool(name,arguments,i):
            return send("tools/call",dict(name=name,arguments=arguments),i)
        try:
            send("initialize",dict(protocolVersion="2025-11-25",clientInfo=dict(name="benchmark",version="1"),capabilities={}),1)
            send("notifications/initialized",{})
            reg=tool("register_agent",dict(space="demo",task="first",activity="benchmark",registration_key=key),2)["structuredContent"]
            args=dict(run_id=reg["run_id"],registration_key=key,repository="app",search="watchProbe")
            assert tool("repository_graph",dict(args,registration_key=secrets.token_hex(24)),3)["isError"]
            time.sleep(1)  # allow the registration refresh to finish before editing
            (repo/"watch.py").write_text("def watchProbe(): pass\n")
            deadline=time.monotonic()+45
            while not cached("watchProbe") and time.monotonic()<deadline:
                time.sleep(.25)
            assert cached("watchProbe"), "no automatic update without a graph query"
            result=tool("repository_graph",args,4)["structuredContent"]
            assert result["parsed"]==0 and result["facts"][0]["name"]=="watchProbe"
        finally:
            p.stdin.close()
            p.wait(timeout=45)

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("binary",type=Path)
    parser.add_argument("--extra-files",type=int,default=0)
    args=parser.parse_args()
    if not __debug__:
        parser.error("Run without -O to enforce correctness checks")
    with tempfile.TemporaryDirectory(prefix="agentspaces-graph-") as path:
        result = run(args.binary.resolve(),Path(path),args.extra_files)
    print(json.dumps(result,indent=2))
