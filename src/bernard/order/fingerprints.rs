//! Content hashes supplement Git object IDs. They never create new read receipts.
use super::{Inventory, Source, output};
use anyhow::{Result, ensure};
use rusqlite::{OptionalExtension, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

// Map an unchanged interval through a zero-context Git diff. For an insertion
// Git gives the old line *before* the inserted text, including zero at BOF.
fn shifted_start(diff: &str, first: usize, last: usize) -> Option<usize> {
    fn span(s: &str) -> Option<(usize, usize)> {
        let (line, count) = s.split_once(',').unwrap_or((s, "1"));
        Some((line.parse().ok()?, count.parse().ok()?))
    }
    let mut mapped = first;
    for hunk in diff.lines().filter_map(|s| s.strip_prefix("@@ -")) {
        let (old, rest) = hunk.split_once(" +")?;
        let (start, removed) = span(old)?;
        let (_, added) = span(rest.split_once(" @@")?.0)?;
        let next = if removed == 0 {
            start.checked_add(1)?
        } else {
            start
        };
        if next > last {
            break;
        }
        if next.checked_add(removed)? > first {
            return None;
        }
        mapped = mapped.checked_sub(removed)?.checked_add(added)?;
    }
    (mapped != first).then_some(mapped)
}

impl Inventory {
    pub(super) fn remember_range(&self, src: &Source, lines: &[&str]) -> Result<String> {
        // Match order-read: ignore LF versus CRLF, preserve whitespace and line boundaries.
        let digest = format!("{:x}", Sha256::digest(lines.join("\n").as_bytes()));
        self.db.execute(
            "INSERT OR IGNORE INTO range_hashes VALUES(?1,?2,?3,?4)",
            params![src.blob, src.first, src.last, digest],
        )?;
        Ok(digest)
    }

    fn fingerprint(&self, src: &Source) -> Result<Option<String>> {
        ensure!(
            matches!(src.blob.len(), 40 | 64) && src.blob.bytes().all(|c| c.is_ascii_hexdigit()),
            "Invalid evidence object ID"
        );
        if let Some(hash) = self
            .db
            .query_row(
                "SELECT sha256 FROM range_hashes WHERE blob=?1 AND first_line=?2 AND last_line=?3",
                params![src.blob, src.first, src.last],
                |row| row.get(0),
            )
            .optional()?
        {
            return Ok(Some(hash));
        }
        // Old receipts predate range hashes. A shallow clone may lack that object.
        let Ok(bytes) = output(&self.checkout, &["cat-file", "blob", &src.blob]) else {
            return Ok(None);
        };
        if bytes.contains(&0) {
            return Ok(None);
        }
        let Ok(text) = std::str::from_utf8(&bytes) else {
            return Ok(None);
        };
        let count = src.last - src.first + 1;
        let lines: Vec<_> = text.lines().skip(src.first - 1).take(count).collect();
        if lines.len() != count || lines.iter().all(|line| line.trim().is_empty()) {
            return Ok(None);
        }
        self.remember_range(src, &lines).map(Some)
    }

    // Caller must verify the old path, blob and range against a real read receipt.
    pub(super) fn unchanged_range(
        &self,
        old_blob: &str,
        current: &Source,
    ) -> Result<Option<(String, usize)>> {
        let old = Source {
            path: current.path.clone(),
            blob: old_blob.to_owned(),
            first: current.first,
            last: current.last,
        };
        let Some(hash) = self.fingerprint(&old)? else {
            return Ok(None);
        };
        if self.fingerprint(current)?.as_ref() == Some(&hash) {
            return Ok(Some((hash, current.first)));
        }
        // Never search for similar code. Only follow Git's unchanged lines,
        // then compare the exact range hash at the proposed location.
        let Ok(diff) = output(
            &self.checkout,
            &[
                "diff",
                "--no-ext-diff",
                "--no-textconv",
                "--no-color",
                "--no-indent-heuristic",
                "--diff-algorithm=myers",
                "--unified=0",
                "--inter-hunk-context=0",
                old_blob,
                &current.blob,
                "--",
            ],
        ) else {
            return Ok(None);
        };
        let Some(first) =
            shifted_start(&String::from_utf8_lossy(&diff), current.first, current.last)
        else {
            return Ok(None);
        };
        let mapped = Source {
            path: current.path.clone(),
            blob: current.blob.clone(),
            first,
            last: first + (current.last - current.first),
        };
        Ok(self
            .fingerprint(&mapped)?
            .filter(|now| *now == hash)
            .map(|h| (h, first)))
    }

    pub(super) fn reusable_sample(&self, area: &str, only: Option<&str>) -> Result<Option<Value>> {
        // New dependencies or changed project instructions warrant a fresh read.
        if area.starts_with("policy:") {
            return Ok(None);
        }
        let mut query = self.db.prepare(
            "SELECT DISTINCT i.path,i.blob,r.blob,r.first_line,r.last_line
             FROM inventory i JOIN reads r ON r.path=i.path
             WHERE i.revision=?1 AND i.area=?2 AND r.blob<>i.blob AND (?3 IS NULL OR i.path=?3)
             ORDER BY i.path,r.first_line,r.last_line,r.blob",
        )?;
        let mut rows = query.query(params![self.commit, area, only])?;
        while let Some(row) = rows.next()? {
            let path: String = row.get(0)?;
            let old_blob: String = row.get(2)?;
            let first: usize = row.get(3)?;
            let last: usize = row.get(4)?;
            let src = Source {
                path,
                blob: row.get(1)?,
                first,
                last,
            };
            if let Some((hash, mapped)) = self.unchanged_range(&old_blob, &src)? {
                return Ok(Some(
                    json!({"area":area,"path":src.path,"start":first,"end":last,
                           "current_start":mapped,"current_end":mapped+(last-first),"original_blob":old_blob,"current_blob":src.blob,"range_sha256":hash}),
                ));
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::shifted_start;
    #[test]
    fn shifts_only_follow_changes_outside_evidence() {
        assert_eq!(
            shifted_start("@@ -0,0 +1,2 @@\n@@ -3,0 +6 @@\n@@ -8 +11 @@", 4, 7),
            Some(7)
        );
        assert_eq!(shifted_start("@@ -1,2 +0,0 @@", 3, 5), Some(1));
        assert_eq!(shifted_start("@@ -0,0 +1 @@\n@@ -3 +4 @@", 3, 5), None);
        assert_eq!(shifted_start("@@ -0,0 +1 @@\n@@ -4,0 +6 @@", 3, 5), None);
        assert_eq!(shifted_start("@@ -0,0 +1 @@\n@@ -5,0 +7 @@", 3, 5), Some(4));
    }
}
