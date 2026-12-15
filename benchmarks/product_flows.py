"""End-to-end, offline graph planning/handoff test. Pass the actual CLI path."""
import json
import os
from pathlib import Path
import secrets
import subprocess
import sys
import tempfile

SOURCE = """def charge_card():
    return True

def checkout():
    return charge_card()

def web():
    return checkout()
"""

def exercise(binary, root):
    env = {k:v for k,v in os.environ.items() if not k.startswith(("AGENTSPACES_", "GIT_", "CODEX_"))}
    src,ws = root/"src",root/"workspace"
    src.mkdir()
    base = [binary,"--workspace",ws]
    def execute(*args,success=True):
        result=subprocess.run(args,cwd=src,env=env,capture_output=True,text=True,timeout=60)
        assert (result.returncode==0)==success,result.stderr
        return result.stdout
    def cli(*args,**opts):
        return execute(*base,*args,**opts)
    execute("git","init","-q")
    (src/"pay.py").write_text(SOURCE)
    (src/"aaa.py").write_text("\n".join(f"def charge_card_extra{i}(): pass" for i in range(85)))
    execute("git","add",".")
    execute("git","-c","user.name=sample","-c","user.email=dev@example.org","-c","commit.gpgsign=false","commit","-qm","sample")
    cli("init")
    def attach(space):
        cli("space","create",space)
        cli("task","create",space,"billing","--title","Fix checkout")
        return Path(json.loads(cli("task","attach",space,"billing","app","--from",src))["path"])
    checkout=attach("alpha")
    attach("beta")
    def inspect(space,term=""):
        return json.loads(cli("task","graph",space,"billing","app","--mode","flows","--search",term))
    def share(rev,success=True):
        return cli("task","share-flow","alpha","billing","app","card-payment",str(rev),success=success)

    key=secrets.token_hex(32)
    with subprocess.Popen([*base,"mcp"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,
                          env=env,cwd=src,text=True) as proc:
        sequence=0
        def send(method,params,notify=False):
            nonlocal sequence
            sequence+=1
            req={"jsonrpc":"2.0","method":method,"params":params}
            if not notify:
                req["id"]=sequence
            proc.stdin.write(json.dumps(req)+"\n")
            proc.stdin.flush()
            if not notify:
                response=json.loads(proc.stdout.readline())
                assert "error" not in response,response.get("error")
                return response["result"]
        def tool(name,success=True,**args):
            res=send("tools/call",dict(name=name,arguments=args))
            assert bool(res["isError"])!=success,(name,res["structuredContent"].get("error"))
            return res["structuredContent"]
        def register():
            return tool("register_agent",space="alpha",task="billing",activity="Check payment",registration_key=key)
        try:
            send("initialize",dict(protocolVersion="2025-11-25",clientInfo=dict(name="probe",version="1"),capabilities={}))
            send("notifications/initialized",{},True)
            reg=register()
            plan=reg["planning_context"]["repositories"][0]["context"]
            assert plan["facts"][0]["name"]=="checkout" and len(plan["facts"])<=10
            cred=dict(registration_key=key,run_id=reg["run_id"])
            def graph(term,mode="ranked",**kwargs):
                return tool("repository_graph",**cred,repository="app",search=term,mode=mode,**kwargs)
            def complete(expected):
                return tool("report_activity",success=expected,**cred,status="completed",
                            expected_version=reg["activity_version"],activity="Review complete")
            raw=graph("charge_card","raw",limit=60)
            assert raw["truncated"] and not any(f["name"]=="charge_card" for f in raw["facts"])
            ranked=graph("charge_card",limit=2)
            assert [h["kind"] for h in ranked["facts"]]==["def","call"],ranked
            assert graph("charge_card",offset=2,limit=1)["facts"]==graph("charge_card",limit=3)["facts"][2:]
            impact=graph("charge_card","impact",depth=2)
            assert [(h["owner"],h["distance"]) for h in impact["facts"]]==[("checkout",1),("web",2)]
            assert [h["name"] for h in graph("web","expand",depth=2)["facts"]]==["checkout","charge_card"]
            flow=dict(id="card-payment",expected_revision=0,summary="Checkout charges the customer",
                      steps=[dict(path="pay.py",symbol="checkout",behavior="Submit order"),
                             dict(path="pay.py",symbol="charge_card",behavior="Attempt payment")],
                      evidence="Reviewed pay.py in the local fixture")
            def record(payload,ok=True):
                return tool("record_flow",**cred,repository="app",flow=payload,success=ok)
            tool("record_flow",success=False,registration_key=secrets.token_hex(32),run_id=reg["run_id"],repository="app",flow=flow)
            record(dict(flow,steps=[dict(flow["steps"][0],symbol="invented")]),False)
            rev=record(flow)["revision"]
            record(flow,False)
            assert not inspect("beta")["flows"]
            assert register()["planning_context"]["repositories"][0]["context"]["flows"][0]["revision"]==rev
            share(rev)
            assert inspect("beta","card-payment")["flows"][0]["detail"]["steps"]==flow["steps"]
            # Rebuildable syntax index is independent from the authored flow history.
            database,=(ws/"graphs").glob("*/graph.sqlite3")
            database.rename(database.with_suffix(".previous"))
            assert inspect("alpha")["flows"][0]["revision"]==rev
            (checkout/"pay.py").write_text(SOURCE.replace("return True","return False"))
            stale=graph("card-payment","flows")
            assert stale["pending_reviews"]==1 and stale["flows"][0]["changed_paths"]==["pay.py"]
            assert not inspect("beta")["pending_reviews"]
            share(rev,False)
            error=complete(False)
            assert "review" in json.dumps(error).lower(),error
            flow.update(expected_revision=rev,evidence="Reviewed decline behavior")
            flow["steps"][1]["behavior"]="Payment declines"
            changed=record(flow)["revision"]
            assert changed!=rev and not graph("","flows")["pending_reviews"]
            assert inspect("beta")["flows"][0]["revision"]==rev
            (checkout/"pay.py").unlink()
            assert inspect("alpha")["pending_reviews"]==1
            complete(False)
            record(dict(flow,expected_revision=changed,steps=[],retire=True,evidence="Payment code removed"))
            complete(True)
            print(json.dumps(dict(top_hits=len(ranked["facts"]),impact_hops=2,flow_review=True,
                                  isolated=True,retired=True,cache_rebuilt=True)))
        finally:
            proc.stdin.close()
            proc.wait(timeout=45)

if __name__=="__main__":
    if not __debug__:
        sys.exit("Assertions required")
    with tempfile.TemporaryDirectory(prefix="agentspaces-flows-") as directory:
        exercise(Path(sys.argv[1]).resolve(),Path(directory))
