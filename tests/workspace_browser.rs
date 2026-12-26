use anyhow::Result;
use bernard::Bernard;
use std::time::Instant;
use tempfile::tempdir;

#[test]
fn large_tree_pages_are_bounded_and_reach_old_and_archived_agents() -> Result<()> {
    let d = tempdir()?;
    let b = Bernard::init(d.path())?;
    let db = rusqlite::Connection::open(d.path().join("state.sqlite3"))?;
    // SQLite fixture only. One very large task, a long parent chain, and a broad workspace.
    db.execute_batch("BEGIN;
        CREATE TEMP TABLE ids(n INTEGER PRIMARY KEY);
        INSERT INTO ids WITH RECURSIVE gen(n) AS (VALUES(1) UNION ALL SELECT n+1 FROM gen WHERE n<20000) SELECT n FROM gen;
        INSERT INTO spaces(id,slug,title,created_at,ready_at)
          SELECT 's'||n,'space-'||n,'Space',n,n FROM ids WHERE n<=1000;
        INSERT INTO tasks(id,space_id,slug,title,kind,created_at,ready_at)
          SELECT 't'||n,CASE WHEN n<=1000 THEN 's1' ELSE 's'||(1+n%1000) END,'task-'||n,'Task','delivery',n,n FROM ids WHERE n<=10000;
        INSERT INTO agents(id,task_id,role,created_at,ready_at)
          SELECT printf('%08x',n),CASE WHEN n<=10000 THEN 't1' ELSE 't'||(n-10000) END,'developer',n,n FROM ids;
        INSERT INTO runs(id,agent_id,sequence,retry_key_hash,initial_activity,started_at,ready_at,status,last_activity_at,last_activity_source,last_activity_summary)
          SELECT 'r'||n,printf('%08x',n),1,'k'||n,'Start',n,n,'completed',n,'caller_reported','Done' FROM ids;
        UPDATE agents SET current_run_id=(SELECT id FROM runs WHERE agent_id=agents.id);
        UPDATE agents SET parent_agent_id=printf('%08x',cast(substr(current_run_id,2) as integer)-1)
          WHERE id IN (SELECT printf('%08x',n) FROM ids WHERE n BETWEEN 2 AND 1000);
        UPDATE agents SET archived_at=30000 WHERE id='00000001';
        COMMIT;")?;
    let start = Instant::now();
    b.browse(|v| {
        let recent = v.spaces(0, 5)?;
        assert_eq!(recent.rows.len(), 5);
        assert!(recent.more);
        assert_eq!(recent.rows[0].id, "s1");
        assert_eq!(v.spaces(975, 25)?.rows.len(), 25);
        assert_eq!(v.tasks(None, 9975, 25)?.rows.len(), 25);
        assert!(v.tasks(Some("s1"), 500, 25)?.more);
        let first = v.agents(Some("t1"), 0, 25)?;
        assert!(first.more);
        assert_eq!(first.rows.len(), 25);
        let last = v.agents(Some("t1"), 9975, 25)?;
        assert!(!last.more);
        assert_eq!(last.rows.len(), 25);
        assert_eq!(last.rows.last().unwrap().agent_id, "00000002");
        let global = v.agents(None, 19975, 25)?;
        assert!(!global.more);
        assert_eq!(global.rows.last().unwrap().status, "archived");
        assert!(v.agents(None, 0, usize::MAX).is_err());
        eprintln!("Large fixture, eight page queries {:?}", start.elapsed());
        Ok(())
    })?;
    assert!(b.inspect_agent("00000001")?.is_none());
    assert_eq!(b.historical_agent("00000001")?.status, "archived");
    Ok(())
}
