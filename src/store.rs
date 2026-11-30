use base64::{engine::general_purpose::STANDARD, Engine};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub const MAX_INPUT: usize = 200 * 1024 * 1024;

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

pub fn data_path() -> Result<PathBuf> {
    let root = match std::env::var_os("XDG_DATA_HOME") {
        Some(p) if Path::new(&p).is_absolute() => PathBuf::from(p),
        _ => PathBuf::from(std::env::var_os("HOME").ok_or("HOME absent")?).join(".local/share"),
    };
    Ok(root.join("myclips/history.db"))
}

#[derive(Debug, PartialEq, Serialize)]
pub enum Capture {
    Stored,
    Paused,
    Blocked,
    TooLarge,
    Empty,
}

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: i64,
    pub mime: String,
    pub preview: String,
    pub pinned: bool,
    pub size: i64,
}
pub struct Content {
    pub mime: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Serialize)]
pub struct Stats {
    pub count: i64,
    pub bytes: i64,
    pub paused: bool,
    pub blocked: bool,
    pub max_entries: i64,
    pub max_bytes: i64,
    pub heartbeat: i64,
    pub revision: i64,
}
#[derive(Serialize)]
pub struct Restore {
    pub token: i64,
    pub mime: String,
    pub data: String,
    pub expires_at: i64,
}
#[derive(Serialize)]
pub struct Bridge {
    pub paused: bool,
    pub blocked: bool,
    pub restore: Option<Restore>,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let dir = path.parent().ok_or("Chemin de base invalide")?;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
        if path
            .symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink())
        {
            return Err("La base ne doit pas être un lien symbolique".into());
        }
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(path)?;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
        let conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA secure_delete=ON;
            PRAGMA auto_vacuum=FULL;
            CREATE TABLE IF NOT EXISTS entries (
                id INTEGER PRIMARY KEY AUTOINCREMENT, digest TEXT NOT NULL UNIQUE,
                mime TEXT NOT NULL, data BLOB NOT NULL, preview TEXT NOT NULL,
                pinned INTEGER NOT NULL DEFAULT 0, seq INTEGER NOT NULL);
            CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY CHECK(id=1), paused INTEGER NOT NULL DEFAULT 0,
                blocked INTEGER NOT NULL DEFAULT 0, max_entries INTEGER NOT NULL DEFAULT 500,
                max_bytes INTEGER NOT NULL DEFAULT 209715200, heartbeat INTEGER NOT NULL DEFAULT 0,
                revision INTEGER NOT NULL DEFAULT 0, restore_id INTEGER REFERENCES entries(id) ON DELETE SET NULL,
                restore_token INTEGER NOT NULL DEFAULT 0, restore_requested INTEGER NOT NULL DEFAULT 0,
                restored_token INTEGER NOT NULL DEFAULT 0);
            INSERT OR IGNORE INTO settings(id) VALUES(1);")?;
        Ok(Self { conn })
    }

    pub fn capture(&mut self, mime: &str, data: &[u8]) -> Result<Capture> {
        if !matches!(mime, "text/plain" | "image/png" | "image/jpeg") {
            return Err("Format non pris en charge".into());
        }
        if data.is_empty() {
            return Ok(Capture::Empty);
        }
        if data.len() > MAX_INPUT {
            return Ok(Capture::TooLarge);
        }
        let preview = if mime == "text/plain" {
            std::str::from_utf8(data)?
                .chars()
                .take(240)
                .collect::<String>()
        } else {
            "Image".into()
        };
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (paused, max_entries, max_bytes): (bool, i64, i64) = tx.query_row(
            "SELECT paused,max_entries,max_bytes FROM settings WHERE id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        if paused {
            return Ok(Capture::Paused);
        }
        if data.len() as i64 > max_bytes {
            return Ok(Capture::TooLarge);
        }
        let digest = format!("{mime}:{:x}", Sha256::digest(data));
        let exists = tx
            .query_row("SELECT id FROM entries WHERE digest=?1", [&digest], |r| {
                r.get::<_, i64>(0)
            })
            .optional()?;
        if let Some(id) = exists {
            tx.execute(
                "UPDATE entries SET seq=(SELECT revision+1 FROM settings WHERE id=1) WHERE id=?1",
                [id],
            )?;
        } else {
            let (pins, pinned_bytes): (i64, i64) = tx.query_row(
                "SELECT count(*),coalesce(sum(length(data)),0) FROM entries WHERE pinned=1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            if pins >= max_entries || pinned_bytes + data.len() as i64 > max_bytes {
                tx.execute(
                    "UPDATE settings SET blocked=1,revision=revision+1 WHERE id=1",
                    [],
                )?;
                tx.commit()?;
                return Ok(Capture::Blocked);
            }
            tx.execute(
                "INSERT INTO entries(digest,mime,data,preview,seq)
                VALUES(?1,?2,?3,?4,(SELECT revision+1 FROM settings WHERE id=1))",
                params![digest, mime, data, preview],
            )?;
            Self::prune(&tx, max_entries, max_bytes)?;
        }
        tx.execute(
            "UPDATE settings SET blocked=0,revision=revision+1 WHERE id=1",
            [],
        )?;
        tx.commit()?;
        Ok(Capture::Stored)
    }

    fn prune(conn: &Connection, max_entries: i64, max_bytes: i64) -> Result<()> {
        loop {
            let (count, bytes): (i64, i64) = conn.query_row(
                "SELECT count(*),coalesce(sum(length(data)),0) FROM entries",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            if count <= max_entries && bytes <= max_bytes {
                break;
            }
            let deleted = conn.execute("DELETE FROM entries WHERE id=(SELECT id FROM entries WHERE pinned=0 ORDER BY seq,id LIMIT 1)", [])?;
            if deleted == 0 {
                return Err("Les favoris dépassent les limites".into());
            }
        }
        Ok(())
    }

    pub fn list(&self, query: &str, favorites: bool) -> Result<Vec<Item>> {
        let mut stmt = self.conn.prepare("SELECT id,mime,preview,pinned,length(data) FROM entries WHERE (?1=0 OR pinned=1) ORDER BY seq DESC,id DESC")?;
        let rows = stmt.query_map([favorites], |r| {
            let preview: String = r.get(2)?;
            Ok(Item {
                id: r.get(0)?,
                mime: r.get(1)?,
                preview: preview.replace('\0', "\u{fffd}"),
                pinned: r.get(3)?,
                size: r.get(4)?,
            })
        })?;
        let query = query.to_lowercase();
        let mut result = Vec::new();
        for row in rows {
            let item = row?;
            // Search full UTF-8 content, not just the abbreviated preview.
            if query.is_empty()
                || (item.mime == "text/plain"
                    && String::from_utf8(self.content(item.id)?.data)?
                        .to_lowercase()
                        .contains(&query))
            {
                result.push(item);
            }
        }
        Ok(result)
    }

    pub fn content(&self, id: i64) -> Result<Content> {
        Ok(self
            .conn
            .query_row("SELECT mime,data FROM entries WHERE id=?1", [id], |r| {
                Ok(Content {
                    mime: r.get(0)?,
                    data: r.get(1)?,
                })
            })?)
    }

    pub fn stats(&self) -> Result<Stats> {
        Ok(self.conn.query_row("SELECT (SELECT count(*) FROM entries),
            (SELECT coalesce(sum(length(data)),0) FROM entries),paused,blocked,max_entries,max_bytes,heartbeat,revision FROM settings WHERE id=1", [],
            |r| Ok(Stats { count:r.get(0)?,bytes:r.get(1)?,paused:r.get(2)?,blocked:r.get(3)?,max_entries:r.get(4)?,max_bytes:r.get(5)?,heartbeat:r.get(6)?,revision:r.get(7)? }))?)
    }

    pub fn set_paused(&self, paused: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE settings SET paused=?1,revision=revision+1 WHERE id=1",
            [paused],
        )?;
        Ok(())
    }
    pub fn toggle_pause(&mut self) -> Result<()> {
        self.conn.execute(
            "UPDATE settings SET paused=NOT paused,revision=revision+1 WHERE id=1",
            [],
        )?;
        Ok(())
    }
    pub fn toggle_pin(&self, id: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        if tx.execute("UPDATE entries SET pinned=NOT pinned WHERE id=?1", [id])? == 0 {
            return Err("Élément introuvable".into());
        }
        tx.execute(
            "UPDATE settings SET blocked=0,revision=revision+1 WHERE id=1",
            [],
        )?;
        tx.commit()?;
        Ok(())
    }
    pub fn set_limits(&mut self, max_entries: i64, max_bytes: i64) -> Result<()> {
        if !(1..=100_000).contains(&max_entries)
            || !(1..=MAX_INPUT as i64 * 50).contains(&max_bytes)
        {
            return Err("Limites invalides".into());
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (count, bytes): (i64, i64) = tx.query_row(
            "SELECT count(*),coalesce(sum(length(data)),0) FROM entries WHERE pinned=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        if count > max_entries || bytes > max_bytes {
            return Err(
                "Les favoris dépassent ces limites. Retirez des favoris ou augmentez les limites."
                    .into(),
            );
        }
        Self::prune(&tx, max_entries, max_bytes)?;
        tx.execute("UPDATE settings SET max_entries=?1,max_bytes=?2,blocked=0,revision=revision+1 WHERE id=1", params![max_entries,max_bytes])?;
        tx.commit()?;
        Ok(())
    }
    pub fn delete(&self, id: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM entries WHERE id=?1", [id])?;
        tx.execute(
            "UPDATE settings SET blocked=0,revision=revision+1 WHERE id=1",
            [],
        )?;
        tx.commit()?;
        Ok(())
    }
    pub fn clear(&self) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM entries", [])?;
        tx.execute(
            "UPDATE settings SET blocked=0,revision=revision+1 WHERE id=1",
            [],
        )?;
        tx.commit()?;
        Ok(())
    }
    pub fn request_restore(&self, id: i64) -> Result<i64> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("UPDATE settings SET restore_id=?1,restore_token=restore_token+1,restore_requested=?2 WHERE id=1", params![id,now()])?;
        let token = tx.query_row("SELECT restore_token FROM settings WHERE id=1", [], |r| {
            r.get(0)
        })?;
        tx.commit()?;
        Ok(token)
    }
    pub fn restore_confirmed(&self, token: i64) -> Result<bool> {
        Ok(self.conn.query_row(
            "SELECT restored_token=?1 FROM settings WHERE id=1",
            [token],
            |r| r.get(0),
        )?)
    }
    pub fn cancel_restore(&self, token: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE settings SET restore_id=NULL WHERE id=1 AND restore_token=?1",
            [token],
        )?;
        Ok(())
    }
    pub fn ack_restore(&self, token: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE settings SET restore_id=NULL,restored_token=?1 WHERE id=1 AND restore_token=?1 AND restore_id IS NOT NULL",
            [token],
        )?;
        Ok(())
    }
    pub fn bridge(&mut self) -> Result<Bridge> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE settings SET heartbeat=?1 WHERE id=1 AND heartbeat<?1-2",
            [now()],
        )?;
        tx.execute("UPDATE settings SET restore_id=NULL WHERE id=1 AND restore_id IS NOT NULL AND restore_requested<=?1-6", [now()])?;
        let (paused, blocked, id, token, requested): (bool, bool, Option<i64>, i64, i64) = tx.query_row(
            "SELECT paused,blocked,restore_id,restore_token,restore_requested FROM settings WHERE id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;
        let restore = if let Some(id) = id {
            Some(
                tx.query_row("SELECT mime,data FROM entries WHERE id=?1", [id], |r| {
                    let data: Vec<u8> = r.get(1)?;
                    Ok(Restore {
                        token,
                        mime: r.get(0)?,
                        data: STANDARD.encode(data),
                        expires_at: requested + 6,
                    })
                })?,
            )
        } else {
            None
        };
        tx.commit()?;
        Ok(Bridge {
            paused,
            blocked,
            restore,
        })
    }
}
