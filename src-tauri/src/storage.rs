use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender, SyncSender};
use std::sync::Mutex;
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::Local;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::hid::{DeviceInfo, ProcessedPacket};
use crate::parser::{CableInfo, ParsedPdo, SourceInfo};

const SCHEMA_VERSION: &str = "1";
const BATCH_COMMIT_SIZE: usize = 50;
const BATCH_COMMIT_INTERVAL: Duration = Duration::from_millis(500);

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

fn format_local_iso(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|dt| dt.with_timezone(&Local).to_rfc3339())
        .unwrap_or_else(|| Local::now().to_rfc3339())
}

fn format_local_title(ms: i64, device_name: &str) -> String {
    let ts = chrono::DateTime::from_timestamp_millis(ms)
        .map(|dt| dt.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_else(|| Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
    let name = if device_name.trim().is_empty() {
        "WITRN K2"
    } else {
        device_name
    };
    format!("{} · {}", ts, name)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbInfo {
    pub path: String,
    pub size_bytes: u64,
    pub session_count: i64,
    pub sample_count: i64,
    pub packet_count: i64,
    pub event_count: i64,
    pub active_session_id: Option<i64>,
    pub active_session_uid: Option<String>,
    pub schema_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: i64,
    pub session_uid: String,
    pub title: String,
    pub device_name: String,
    pub device_vid: Option<u16>,
    pub device_pid: Option<u16>,
    pub device_serial: String,
    pub started_at: String,
    pub started_at_ms: i64,
    pub ended_at: Option<String>,
    pub ended_at_ms: Option<i64>,
    pub status: String,
    pub recording_mode: String,
    pub app_version: String,
    pub spec_rev: String,
    pub active_pdo: String,
    pub cable_json: Option<String>,
    pub source_json: Option<String>,
    pub pdos_json: Option<String>,
    pub sample_count: i64,
    pub packet_count: i64,
    pub max_voltage: f64,
    pub max_current: f64,
    pub max_power: f64,
    pub avg_power: f64,
    pub energy_wh: f64,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElectricalSampleInput {
    pub voltage: f64,
    pub current: f64,
    pub power: f64,
    pub raw_voltage: Option<f64>,
    pub raw_current: Option<f64>,
    pub raw_power: Option<f64>,
    pub cc1: f64,
    pub cc2: f64,
    pub d_plus: f64,
    pub d_minus: f64,
    pub active_pdo: Option<String>,
    pub recording_state: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElectricalSampleRow {
    pub id: i64,
    pub session_id: i64,
    pub seq: i64,
    pub recorded_at_ms: i64,
    pub elapsed_ms: i64,
    pub voltage: f64,
    pub current: f64,
    pub power: f64,
    pub raw_voltage: Option<f64>,
    pub raw_current: Option<f64>,
    pub raw_power: Option<f64>,
    pub cc1: f64,
    pub cc2: f64,
    pub d_plus: f64,
    pub d_minus: f64,
    pub active_pdo: String,
    pub recording_state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdPacketRow {
    pub id: i64,
    pub session_id: i64,
    pub packet_index: u32,
    pub recorded_at_ms: i64,
    pub rel_time: String,
    pub name: String,
    pub sop: String,
    pub power_role: String,
    pub data_role: String,
    pub spec_rev: String,
    pub summary: String,
    pub raw_hex: String,
    pub detail_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionEventRow {
    pub id: i64,
    pub session_id: i64,
    pub recorded_at_ms: i64,
    pub event_type: String,
    pub payload_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionExportBundle {
    pub schema_version: String,
    pub exported_at: String,
    pub session: SessionSummary,
    pub events: Vec<SessionEventRow>,
    pub samples: Vec<ElectricalSampleRow>,
    pub packets: Vec<PdPacketRow>,
}

struct SessionStats {
    session_id: i64,
    start_ms: i64,
    sample_count: i64,
    packet_count: i64,
    max_voltage: f64,
    max_current: f64,
    max_power: f64,
    sum_power: f64,
    energy_wh: f64,
    last_sample_ms: Option<i64>,
}

enum DbCommand {
    StartSession {
        device: DeviceInfo,
        recording_mode: String,
        ack: SyncSender<Result<(i64, String), String>>,
    },
    EndSession {
        session_id: i64,
        reason: String,
        ack: Option<SyncSender<()>>,
    },
    RecordSample {
        session_id: i64,
        seq: i64,
        recorded_at_ms: i64,
        sample: ElectricalSampleInput,
    },
    RecordPacket {
        session_id: i64,
        recorded_at_ms: i64,
        packet: Box<ProcessedPacket>,
    },
    RecordEvent {
        session_id: i64,
        recorded_at_ms: i64,
        event_type: String,
        payload_json: String,
    },
    UpdateSnapshot {
        session_id: i64,
        spec_rev: Option<String>,
        active_pdo: Option<String>,
        cable: Box<Option<CableInfo>>,
        source: Box<Option<SourceInfo>>,
        pdos: Option<Vec<ParsedPdo>>,
    },
    SetRecordingMode {
        session_id: i64,
        recording_mode: String,
    },
    Flush(SyncSender<()>),
    Shutdown(SyncSender<()>),
}

pub struct DbState {
    db_path: PathBuf,
    tx: Sender<DbCommand>,
    active_session: Mutex<Option<(i64, String)>>,
    sample_seq: AtomicU64,
    writer_join: Mutex<Option<JoinHandle<()>>>,
}

impl DbState {
    pub fn open(db_path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create DB dir: {}", e))?;
            }
        }

        // 初始化 schema
        let init_conn = open_connection(&db_path)?;
        init_schema(&init_conn)?;
        // 将上次未正常退出的 recording 会话标记为 interrupted（保留可追溯性）
        let _ = init_conn.execute(
            "UPDATE sessions SET status = 'interrupted' WHERE status = 'recording'",
            [],
        );
        drop(init_conn);

        let (tx, rx) = mpsc::channel::<DbCommand>();
        let writer_path = db_path.clone();
        let join = thread::Builder::new()
            .name("k2-sqlite-writer".into())
            .spawn(move || db_writer_loop(writer_path, rx))
            .map_err(|e| format!("Failed to spawn DB writer thread: {}", e))?;

        Ok(Self {
            db_path,
            tx,
            active_session: Mutex::new(None),
            sample_seq: AtomicU64::new(0),
            writer_join: Mutex::new(Some(join)),
        })
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    pub fn active_session(&self) -> Option<(i64, String)> {
        self.active_session
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn start_session(
        &self,
        device: &DeviceInfo,
        recording_mode: &str,
    ) -> Result<(i64, String), String> {
        // 如果之前还有未关闭的会话，先结束
        if let Some((prev_id, _)) = self.active_session() {
            self.end_session_internal(prev_id, "reconnected", false);
        }

        let (ack_tx, ack_rx) = mpsc::sync_channel(1);
        self.tx
            .send(DbCommand::StartSession {
                device: device.clone(),
                recording_mode: recording_mode.to_string(),
                ack: ack_tx,
            })
            .map_err(|_| "DB writer channel closed".to_string())?;

        let result = ack_rx
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| "DB start_session timed out".to_string())??;

        *self.active_session.lock().unwrap_or_else(|e| e.into_inner()) = Some(result.clone());
        self.sample_seq.store(0, Ordering::Relaxed);
        Ok(result)
    }

    pub fn end_active_session(&self, reason: &str) {
        let prev = self
            .active_session
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        if let Some((session_id, _)) = prev {
            self.end_session_internal(session_id, reason, true);
        }
    }

    fn end_session_internal(&self, session_id: i64, reason: &str, wait: bool) {
        let (ack_tx, ack_rx) = if wait {
            let (t, r) = mpsc::sync_channel(1);
            (Some(t), Some(r))
        } else {
            (None, None)
        };
        let _ = self.tx.send(DbCommand::EndSession {
            session_id,
            reason: reason.to_string(),
            ack: ack_tx,
        });
        if let Some(rx) = ack_rx {
            let _ = rx.recv_timeout(Duration::from_secs(5));
        }
    }

    pub fn record_electrical_sample(&self, sample: ElectricalSampleInput) -> bool {
        let Some((session_id, _)) = self.active_session() else {
            return false;
        };
        let seq = self.sample_seq.fetch_add(1, Ordering::Relaxed) as i64 + 1;
        self.tx
            .send(DbCommand::RecordSample {
                session_id,
                seq,
                recorded_at_ms: now_ms(),
                sample,
            })
            .is_ok()
    }

    pub fn record_packet(&self, packet: ProcessedPacket) {
        let Some((session_id, _)) = self.active_session() else {
            return;
        };
        let _ = self.tx.send(DbCommand::RecordPacket {
            session_id,
            recorded_at_ms: now_ms(),
            packet: Box::new(packet),
        });
    }

    pub fn record_event(&self, event_type: &str, payload_json: String) {
        let Some((session_id, _)) = self.active_session() else {
            return;
        };
        let _ = self.tx.send(DbCommand::RecordEvent {
            session_id,
            recorded_at_ms: now_ms(),
            event_type: event_type.to_string(),
            payload_json,
        });
    }

    pub fn update_snapshot(
        &self,
        spec_rev: Option<String>,
        active_pdo: Option<String>,
        cable: Option<CableInfo>,
        source: Option<SourceInfo>,
        pdos: Option<Vec<ParsedPdo>>,
    ) {
        let Some((session_id, _)) = self.active_session() else {
            return;
        };
        let _ = self.tx.send(DbCommand::UpdateSnapshot {
            session_id,
            spec_rev,
            active_pdo,
            cable: Box::new(cable),
            source: Box::new(source),
            pdos,
        });
    }

    pub fn set_recording_mode(&self, recording_mode: &str) {
        let Some((session_id, _)) = self.active_session() else {
            return;
        };
        let _ = self.tx.send(DbCommand::SetRecordingMode {
            session_id,
            recording_mode: recording_mode.to_string(),
        });
    }

    pub fn flush(&self) {
        let (ack_tx, ack_rx) = mpsc::sync_channel(1);
        if self.tx.send(DbCommand::Flush(ack_tx)).is_ok() {
            let _ = ack_rx.recv_timeout(Duration::from_secs(5));
        }
    }

    pub fn shutdown(&self) {
        self.end_active_session("app_exit");
        let (ack_tx, ack_rx) = mpsc::sync_channel(1);
        if self.tx.send(DbCommand::Shutdown(ack_tx)).is_ok() {
            let _ = ack_rx.recv_timeout(Duration::from_secs(5));
        }
        if let Some(join) = self
            .writer_join
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            let _ = join.join();
        }
    }

    // === 查询与导出 ===

    pub fn get_info(&self) -> Result<DbInfo, String> {
        self.flush();
        let conn = open_connection(&self.db_path)?;
        let size_bytes = std::fs::metadata(&self.db_path)
            .map(|m| m.len())
            .unwrap_or(0);
        let session_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM sessions", [], |r| r.get(0))
            .map_err(err_str)?;
        let sample_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM electrical_samples", [], |r| r.get(0))
            .map_err(err_str)?;
        let packet_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM pd_packets", [], |r| r.get(0))
            .map_err(err_str)?;
        let event_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM session_events", [], |r| r.get(0))
            .map_err(err_str)?;
        let active = self.active_session();
        Ok(DbInfo {
            path: self.db_path.to_string_lossy().to_string(),
            size_bytes,
            session_count,
            sample_count,
            packet_count,
            event_count,
            active_session_id: active.as_ref().map(|(id, _)| *id),
            active_session_uid: active.map(|(_, uid)| uid),
            schema_version: SCHEMA_VERSION.to_string(),
        })
    }

    pub fn list_sessions(
        &self,
        limit: Option<i64>,
        offset: Option<i64>,
        search: Option<String>,
    ) -> Result<Vec<SessionSummary>, String> {
        self.flush();
        let conn = open_connection(&self.db_path)?;
        let lim = limit.unwrap_or(100).clamp(1, 500);
        let off = offset.unwrap_or(0).max(0);
        let kw = search.unwrap_or_default().trim().to_string();

        let mut rows = Vec::new();
        if kw.is_empty() {
            let mut stmt = conn
                .prepare(
                    "SELECT id, session_uid, title, device_name, device_vid, device_pid, device_serial,
                            started_at, started_at_ms, ended_at, ended_at_ms, status, recording_mode,
                            app_version, spec_rev, active_pdo, cable_json, source_json, pdos_json,
                            sample_count, packet_count, max_voltage, max_current, max_power, avg_power,
                            energy_wh, notes
                     FROM sessions
                     ORDER BY started_at_ms DESC, id DESC
                     LIMIT ?1 OFFSET ?2",
                )
                .map_err(err_str)?;
            let mapped = stmt
                .query_map(params![lim, off], map_session_row)
                .map_err(err_str)?;
            for item in mapped {
                rows.push(item.map_err(err_str)?);
            }
        } else {
            let pattern = format!("%{}%", kw);
            let mut stmt = conn
                .prepare(
                    "SELECT id, session_uid, title, device_name, device_vid, device_pid, device_serial,
                            started_at, started_at_ms, ended_at, ended_at_ms, status, recording_mode,
                            app_version, spec_rev, active_pdo, cable_json, source_json, pdos_json,
                            sample_count, packet_count, max_voltage, max_current, max_power, avg_power,
                            energy_wh, notes
                     FROM sessions
                     WHERE title LIKE ?1
                        OR notes LIKE ?1
                        OR active_pdo LIKE ?1
                        OR session_uid LIKE ?1
                        OR device_name LIKE ?1
                        OR COALESCE(cable_json, '') LIKE ?1
                        OR COALESCE(source_json, '') LIKE ?1
                     ORDER BY started_at_ms DESC, id DESC
                     LIMIT ?2 OFFSET ?3",
                )
                .map_err(err_str)?;
            let mapped = stmt
                .query_map(params![pattern, lim, off], map_session_row)
                .map_err(err_str)?;
            for item in mapped {
                rows.push(item.map_err(err_str)?);
            }
        }
        Ok(rows)
    }

    pub fn get_session(&self, session_id: i64) -> Result<SessionSummary, String> {
        self.flush();
        let conn = open_connection(&self.db_path)?;
        conn.query_row(
            "SELECT id, session_uid, title, device_name, device_vid, device_pid, device_serial,
                    started_at, started_at_ms, ended_at, ended_at_ms, status, recording_mode,
                    app_version, spec_rev, active_pdo, cable_json, source_json, pdos_json,
                    sample_count, packet_count, max_voltage, max_current, max_power, avg_power,
                    energy_wh, notes
             FROM sessions WHERE id = ?1",
            params![session_id],
            map_session_row,
        )
        .optional()
        .map_err(err_str)?
        .ok_or_else(|| format!("Session {} not found", session_id))
    }

    pub fn load_session_samples(
        &self,
        session_id: i64,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<ElectricalSampleRow>, String> {
        self.flush();
        let conn = open_connection(&self.db_path)?;
        let mut out = Vec::new();
        if let Some(lim) = limit {
            let lim = lim.clamp(1, 100_000);
            let off = offset.unwrap_or(0).max(0);
            let mut stmt = conn
                .prepare(
                    "SELECT id, session_id, seq, recorded_at_ms, elapsed_ms,
                            voltage, current, power, raw_voltage, raw_current, raw_power,
                            cc1, cc2, d_plus, d_minus, active_pdo, recording_state
                     FROM electrical_samples
                     WHERE session_id = ?1
                     ORDER BY seq ASC
                     LIMIT ?2 OFFSET ?3",
                )
                .map_err(err_str)?;
            let mapped = stmt
                .query_map(params![session_id, lim, off], map_sample_row)
                .map_err(err_str)?;
            for item in mapped {
                out.push(item.map_err(err_str)?);
            }
        } else {
            let mut stmt = conn
                .prepare(
                    "SELECT id, session_id, seq, recorded_at_ms, elapsed_ms,
                            voltage, current, power, raw_voltage, raw_current, raw_power,
                            cc1, cc2, d_plus, d_minus, active_pdo, recording_state
                     FROM electrical_samples
                     WHERE session_id = ?1
                     ORDER BY seq ASC",
                )
                .map_err(err_str)?;
            let mapped = stmt
                .query_map(params![session_id], map_sample_row)
                .map_err(err_str)?;
            for item in mapped {
                out.push(item.map_err(err_str)?);
            }
        }
        Ok(out)
    }

    pub fn load_session_packets(
        &self,
        session_id: i64,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<PdPacketRow>, String> {
        self.flush();
        let conn = open_connection(&self.db_path)?;
        let mut out = Vec::new();
        if let Some(lim) = limit {
            let lim = lim.clamp(1, 50_000);
            let off = offset.unwrap_or(0).max(0);
            let mut stmt = conn
                .prepare(
                    "SELECT id, session_id, packet_index, recorded_at_ms, rel_time,
                            name, sop, power_role, data_role, spec_rev, summary, raw_hex, detail_json
                     FROM pd_packets
                     WHERE session_id = ?1
                     ORDER BY packet_index ASC
                     LIMIT ?2 OFFSET ?3",
                )
                .map_err(err_str)?;
            let mapped = stmt
                .query_map(params![session_id, lim, off], map_packet_row)
                .map_err(err_str)?;
            for item in mapped {
                out.push(item.map_err(err_str)?);
            }
        } else {
            let mut stmt = conn
                .prepare(
                    "SELECT id, session_id, packet_index, recorded_at_ms, rel_time,
                            name, sop, power_role, data_role, spec_rev, summary, raw_hex, detail_json
                     FROM pd_packets
                     WHERE session_id = ?1
                     ORDER BY packet_index ASC",
                )
                .map_err(err_str)?;
            let mapped = stmt
                .query_map(params![session_id], map_packet_row)
                .map_err(err_str)?;
            for item in mapped {
                out.push(item.map_err(err_str)?);
            }
        }
        Ok(out)
    }

    pub fn load_session_events(&self, session_id: i64) -> Result<Vec<SessionEventRow>, String> {
        self.flush();
        let conn = open_connection(&self.db_path)?;
        let mut stmt = conn
            .prepare(
                "SELECT id, session_id, recorded_at_ms, event_type, payload_json
                 FROM session_events
                 WHERE session_id = ?1
                 ORDER BY recorded_at_ms ASC, id ASC",
            )
            .map_err(err_str)?;
        let mapped = stmt
            .query_map(params![session_id], |r| {
                Ok(SessionEventRow {
                    id: r.get(0)?,
                    session_id: r.get(1)?,
                    recorded_at_ms: r.get(2)?,
                    event_type: r.get(3)?,
                    payload_json: r.get(4)?,
                })
            })
            .map_err(err_str)?;
        let mut out = Vec::new();
        for item in mapped {
            out.push(item.map_err(err_str)?);
        }
        Ok(out)
    }

    pub fn update_session(
        &self,
        session_id: i64,
        title: Option<String>,
        notes: Option<String>,
    ) -> Result<(), String> {
        self.flush();
        let conn = open_connection(&self.db_path)?;
        if let Some(t) = title {
            let trimmed = t.trim();
            if !trimmed.is_empty() {
                conn.execute(
                    "UPDATE sessions SET title = ?1 WHERE id = ?2",
                    params![trimmed, session_id],
                )
                .map_err(err_str)?;
            }
        }
        if let Some(n) = notes {
            conn.execute(
                "UPDATE sessions SET notes = ?1 WHERE id = ?2",
                params![n, session_id],
            )
            .map_err(err_str)?;
            let _ = conn.execute(
                "INSERT INTO session_events (session_id, recorded_at_ms, event_type, payload_json)
                 VALUES (?1, ?2, 'note_updated', ?3)",
                params![
                    session_id,
                    now_ms(),
                    serde_json::json!({ "length": n.len() }).to_string()
                ],
            );
        }
        Ok(())
    }

    pub fn delete_session(&self, session_id: i64) -> Result<(), String> {
        if let Some((active_id, _)) = self.active_session() {
            if active_id == session_id {
                return Err("不能删除当前正在录制的会话，请先断开设备".into());
            }
        }
        self.flush();
        let conn = open_connection(&self.db_path)?;
        let affected = conn
            .execute("DELETE FROM sessions WHERE id = ?1", params![session_id])
            .map_err(err_str)?;
        if affected == 0 {
            return Err(format!("Session {} not found", session_id));
        }
        Ok(())
    }

    pub fn export_session_csv(
        &self,
        session_id: i64,
        kind: &str,
        dest_path: &str,
    ) -> Result<(), String> {
        let session = self.get_session(session_id)?;
        let content = match kind {
            "electrical" => {
                let samples = self.load_session_samples(session_id, None, None)?;
                build_traceable_electrical_csv(&session, &samples)
            }
            "packets" => {
                let packets = self.load_session_packets(session_id, None, None)?;
                build_traceable_packets_csv(&session, &packets)
            }
            _ => return Err(format!("Unknown export kind: {}", kind)),
        };
        write_file_safely(dest_path, &content)
    }

    pub fn export_session_json(&self, session_id: i64, dest_path: &str) -> Result<(), String> {
        let session = self.get_session(session_id)?;
        let events = self.load_session_events(session_id)?;
        let samples = self.load_session_samples(session_id, None, None)?;
        let packets = self.load_session_packets(session_id, None, None)?;
        let bundle = SessionExportBundle {
            schema_version: SCHEMA_VERSION.to_string(),
            exported_at: format_local_iso(now_ms()),
            session,
            events,
            samples,
            packets,
        };
        let content = serde_json::to_string_pretty(&bundle).map_err(err_str)?;
        write_file_safely(dest_path, &content)
    }

    pub fn backup_database(&self, dest_path: &str) -> Result<(), String> {
        let trimmed = dest_path.trim();
        if trimmed.is_empty() {
            return Err("Backup path is empty".into());
        }
        let target = Path::new(trimmed);
        let same_path = match (std::fs::canonicalize(&self.db_path), std::fs::canonicalize(target)) {
            (Ok(src), Ok(dst)) => src == dst,
            _ => target == self.db_path.as_path(),
        };
        if same_path {
            return Err("Backup destination cannot be the active database file".into());
        }
        let parent = target.parent().filter(|p| !p.as_os_str().is_empty());
        if let Some(p) = parent {
            if !p.exists() {
                std::fs::create_dir_all(p).map_err(err_str)?;
            }
        }
        let tmp_name = format!(
            ".{}.{}.tmp",
            target
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("k2-backup"),
            Uuid::new_v4().simple()
        );
        let tmp_path = match parent {
            Some(p) => p.join(tmp_name),
            None => PathBuf::from(tmp_name),
        };
        let tmp_str = tmp_path.to_string_lossy().to_string();

        self.flush();
        let conn = open_connection(&self.db_path)?;
        if let Err(e) = conn.execute("VACUUM INTO ?1", params![tmp_str]) {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(format!("SQLite backup failed: {}", e));
        }
        drop(conn);
        if let Err(e) = std::fs::rename(&tmp_path, target) {
            if target.exists() {
                let bak_name = format!(
                    ".{}.{}.bak",
                    target
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("k2-backup"),
                    Uuid::new_v4().simple()
                );
                let bak_path = match parent {
                    Some(p) => p.join(bak_name),
                    None => PathBuf::from(bak_name),
                };
                std::fs::rename(target, &bak_path).map_err(|be| {
                    let _ = std::fs::remove_file(&tmp_path);
                    format!("SQLite backup prepare failed: {}", be)
                })?;
                if let Err(e2) = std::fs::rename(&tmp_path, target) {
                    let _ = std::fs::rename(&bak_path, target);
                    let _ = std::fs::remove_file(&tmp_path);
                    return Err(format!("SQLite backup rename failed: {}", e2));
                }
                let _ = std::fs::remove_file(&bak_path);
            } else {
                let _ = std::fs::remove_file(&tmp_path);
                return Err(format!("SQLite backup rename failed: {}", e));
            }
        }
        Ok(())
    }
}

fn open_connection(path: &Path) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| format!("SQLite open failed: {}", e))?;
    conn.execute_batch(
        "PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;",
    )
    .map_err(|e| format!("SQLite pragma failed: {}", e))?;
    Ok(conn)
}

fn init_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch("PRAGMA journal_mode = WAL;")
        .map_err(|e| format!("SQLite WAL pragma failed: {}", e))?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS sessions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_uid TEXT NOT NULL UNIQUE,
            title TEXT NOT NULL,
            device_name TEXT NOT NULL DEFAULT 'WITRN K2',
            device_vid INTEGER,
            device_pid INTEGER,
            device_serial TEXT NOT NULL DEFAULT '',
            device_path TEXT NOT NULL DEFAULT '',
            started_at TEXT NOT NULL,
            started_at_ms INTEGER NOT NULL,
            ended_at TEXT,
            ended_at_ms INTEGER,
            status TEXT NOT NULL DEFAULT 'recording',
            recording_mode TEXT NOT NULL DEFAULT 'auto',
            app_version TEXT NOT NULL DEFAULT '',
            spec_rev TEXT NOT NULL DEFAULT '--',
            active_pdo TEXT NOT NULL DEFAULT '--',
            cable_json TEXT,
            source_json TEXT,
            pdos_json TEXT,
            sample_count INTEGER NOT NULL DEFAULT 0,
            packet_count INTEGER NOT NULL DEFAULT 0,
            max_voltage REAL NOT NULL DEFAULT 0,
            max_current REAL NOT NULL DEFAULT 0,
            max_power REAL NOT NULL DEFAULT 0,
            avg_power REAL NOT NULL DEFAULT 0,
            energy_wh REAL NOT NULL DEFAULT 0,
            notes TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS electrical_samples (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
            seq INTEGER NOT NULL,
            recorded_at_ms INTEGER NOT NULL,
            elapsed_ms INTEGER NOT NULL,
            voltage REAL NOT NULL,
            current REAL NOT NULL,
            power REAL NOT NULL,
            raw_voltage REAL,
            raw_current REAL,
            raw_power REAL,
            cc1 REAL NOT NULL DEFAULT 0,
            cc2 REAL NOT NULL DEFAULT 0,
            d_plus REAL NOT NULL DEFAULT 0,
            d_minus REAL NOT NULL DEFAULT 0,
            active_pdo TEXT NOT NULL DEFAULT '--',
            recording_state TEXT NOT NULL DEFAULT 'recording'
        );

        CREATE INDEX IF NOT EXISTS idx_samples_session_seq
            ON electrical_samples(session_id, seq);
        CREATE INDEX IF NOT EXISTS idx_samples_session_time
            ON electrical_samples(session_id, recorded_at_ms);

        CREATE TABLE IF NOT EXISTS pd_packets (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
            packet_index INTEGER NOT NULL,
            recorded_at_ms INTEGER NOT NULL,
            rel_time TEXT NOT NULL,
            name TEXT NOT NULL,
            sop TEXT NOT NULL,
            power_role TEXT NOT NULL DEFAULT '',
            data_role TEXT NOT NULL DEFAULT '',
            spec_rev TEXT NOT NULL DEFAULT '',
            summary TEXT NOT NULL DEFAULT '',
            raw_hex TEXT NOT NULL,
            detail_json TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_packets_session_name
            ON pd_packets(session_id, name);

        CREATE TABLE IF NOT EXISTS session_events (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
            recorded_at_ms INTEGER NOT NULL,
            event_type TEXT NOT NULL,
            payload_json TEXT NOT NULL DEFAULT '{}'
        );

        CREATE INDEX IF NOT EXISTS idx_events_session_time
            ON session_events(session_id, recorded_at_ms);",
    )
    .map_err(|e| format!("SQLite schema init failed: {}", e))?;

    conn.execute(
        "INSERT OR REPLACE INTO schema_meta (key, value) VALUES ('schema_version', ?1)",
        params![SCHEMA_VERSION],
    )
    .map_err(err_str)?;

    // 确保 (session_id, packet_index) 唯一索引（兼容已存在的旧数据库，去重后重建唯一索引）
    let has_unique_pkt_idx: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'index' AND name = 'idx_packets_session_idx'
               AND sql LIKE 'CREATE UNIQUE INDEX%'",
            [],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
        > 0;
    if !has_unique_pkt_idx {
        conn.execute_batch(
            "DELETE FROM pd_packets
             WHERE id NOT IN (
                 SELECT MIN(id) FROM pd_packets GROUP BY session_id, packet_index
             );
             DROP INDEX IF EXISTS idx_packets_session_idx;
             CREATE UNIQUE INDEX IF NOT EXISTS idx_packets_session_idx
                 ON pd_packets(session_id, packet_index);",
        )
        .map_err(|e| format!("SQLite pd_packets unique index migration failed: {}", e))?;
    }
    Ok(())
}

fn db_writer_loop(db_path: PathBuf, rx: mpsc::Receiver<DbCommand>) {
    let conn = match open_connection(&db_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[k2-sqlite] failed to open writer connection: {}", e);
            return;
        }
    };
    let mut pending: Vec<DbCommand> = Vec::with_capacity(BATCH_COMMIT_SIZE);
    let mut stats: Option<SessionStats> = None;

    loop {
        match rx.recv_timeout(BATCH_COMMIT_INTERVAL) {
            Ok(cmd) => match cmd {
                DbCommand::StartSession {
                    device,
                    recording_mode,
                    ack,
                } => {
                    flush_pending(&conn, &mut pending, &mut stats);
                    let res = create_session_row(&conn, &device, &recording_mode);
                    if let Ok((sid, _)) = &res {
                        stats = Some(SessionStats {
                            session_id: *sid,
                            start_ms: now_ms(),
                            sample_count: 0,
                            packet_count: 0,
                            max_voltage: 0.0,
                            max_current: 0.0,
                            max_power: 0.0,
                            sum_power: 0.0,
                            energy_wh: 0.0,
                            last_sample_ms: None,
                        });
                    }
                    let _ = ack.send(res);
                }
                DbCommand::EndSession {
                    session_id,
                    reason,
                    ack,
                } => {
                    flush_pending(&conn, &mut pending, &mut stats);
                    finalize_session_row(&conn, session_id, &reason);
                    if stats.as_ref().is_some_and(|s| s.session_id == session_id) {
                        stats = None;
                    }
                    if let Some(tx) = ack {
                        let _ = tx.send(());
                    }
                }
                DbCommand::Flush(ack) => {
                    flush_pending(&conn, &mut pending, &mut stats);
                    let _ = ack.send(());
                }
                DbCommand::Shutdown(ack) => {
                    flush_pending(&conn, &mut pending, &mut stats);
                    let _ = ack.send(());
                    break;
                }
                other => {
                    pending.push(other);
                    if pending.len() >= BATCH_COMMIT_SIZE {
                        flush_pending(&conn, &mut pending, &mut stats);
                    }
                }
            },
            Err(RecvTimeoutError::Timeout) => {
                if !pending.is_empty() {
                    flush_pending(&conn, &mut pending, &mut stats);
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                flush_pending(&conn, &mut pending, &mut stats);
                break;
            }
        }
    }
}

fn create_session_row(
    conn: &Connection,
    device: &DeviceInfo,
    recording_mode: &str,
) -> Result<(i64, String), String> {
    let uid = Uuid::new_v4().to_string();
    let ms = now_ms();
    let started_at = format_local_iso(ms);
    let title = format_local_title(ms, &device.product_name);
    let app_version = env!("CARGO_PKG_VERSION");

    conn.execute(
        "INSERT INTO sessions (
            session_uid, title, device_name, device_vid, device_pid, device_serial, device_path,
            started_at, started_at_ms, status, recording_mode, app_version
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'recording', ?10, ?11)",
        params![
            uid,
            title,
            device.product_name,
            device.vendor_id,
            device.product_id,
            device.serial_number,
            device.path,
            started_at,
            ms,
            recording_mode,
            app_version,
        ],
    )
    .map_err(err_str)?;

    let session_id = conn.last_insert_rowid();
    let payload = serde_json::json!({
        "device_name": device.product_name,
        "vid": format!("0x{:04X}", device.vendor_id),
        "pid": format!("0x{:04X}", device.product_id),
        "serial": device.serial_number,
        "recording_mode": recording_mode,
    })
    .to_string();
    let _ = conn.execute(
        "INSERT INTO session_events (session_id, recorded_at_ms, event_type, payload_json)
         VALUES (?1, ?2, 'session_start', ?3)",
        params![session_id, ms, payload],
    );

    Ok((session_id, uid))
}

fn finalize_session_row(conn: &Connection, session_id: i64, reason: &str) {
    let ms = now_ms();
    let ended_at = format_local_iso(ms);
    let _ = conn.execute(
        "UPDATE sessions
         SET status = 'completed', ended_at = ?1, ended_at_ms = ?2
         WHERE id = ?3",
        params![ended_at, ms, session_id],
    );
    let payload = serde_json::json!({ "reason": reason }).to_string();
    let _ = conn.execute(
        "INSERT INTO session_events (session_id, recorded_at_ms, event_type, payload_json)
         VALUES (?1, ?2, 'session_end', ?3)",
        params![session_id, ms, payload],
    );
}

fn flush_pending(conn: &Connection, pending: &mut Vec<DbCommand>, stats: &mut Option<SessionStats>) {
    if pending.is_empty() {
        return;
    }
    let tx = match conn.unchecked_transaction() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("[k2-sqlite] begin transaction failed: {}", e);
            pending.clear();
            return;
        }
    };

    let mut dirty_stats = false;

    for cmd in pending.drain(..) {
        match cmd {
            DbCommand::RecordSample {
                session_id,
                seq,
                recorded_at_ms,
                sample,
            } => {
                let start_ms = stats
                    .as_ref()
                    .filter(|s| s.session_id == session_id)
                    .map(|s| s.start_ms)
                    .unwrap_or(recorded_at_ms);
                let elapsed_ms = (recorded_at_ms - start_ms).max(0);
                let v = finite_f64(sample.voltage);
                let c = finite_f64(sample.current);
                let p = finite_f64(sample.power);
                let rv = sample.raw_voltage.map(finite_f64);
                let rc = sample.raw_current.map(finite_f64);
                let rp = sample.raw_power.map(finite_f64);
                let cc1 = finite_f64(sample.cc1);
                let cc2 = finite_f64(sample.cc2);
                let dp = finite_f64(sample.d_plus);
                let dm = finite_f64(sample.d_minus);
                let pdo = sample.active_pdo.unwrap_or_else(|| "--".into());
                let rec_state = sample
                    .recording_state
                    .unwrap_or_else(|| "recording".into());

                let _ = tx.execute(
                    "INSERT INTO electrical_samples (
                        session_id, seq, recorded_at_ms, elapsed_ms,
                        voltage, current, power, raw_voltage, raw_current, raw_power,
                        cc1, cc2, d_plus, d_minus, active_pdo, recording_state
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
                    params![
                        session_id, seq, recorded_at_ms, elapsed_ms,
                        v, c, p, rv, rc, rp, cc1, cc2, dp, dm, pdo, rec_state
                    ],
                );

                if let Some(st) = stats.as_mut().filter(|s| s.session_id == session_id) {
                    if let Some(prev_ms) = st.last_sample_ms {
                        let dt_ms = (recorded_at_ms - prev_ms).clamp(0, 60_000);
                        st.energy_wh += p * (dt_ms as f64 / 3_600_000.0);
                    }
                    st.last_sample_ms = Some(recorded_at_ms);
                    st.sample_count += 1;
                    if v > st.max_voltage {
                        st.max_voltage = v;
                    }
                    if c > st.max_current {
                        st.max_current = c;
                    }
                    if p > st.max_power {
                        st.max_power = p;
                    }
                    st.sum_power += p;
                    dirty_stats = true;
                }
            }
            DbCommand::RecordPacket {
                session_id,
                recorded_at_ms,
                packet,
            } => {
                let (power_role, data_role, spec_rev) = packet
                    .detail
                    .as_ref()
                    .and_then(|d| d.header.as_ref())
                    .map(|h| {
                        (
                            h.power_role.clone(),
                            h.data_role.clone(),
                            h.spec_rev.clone(),
                        )
                    })
                    .unwrap_or_default();
                let detail_json = packet
                    .detail
                    .as_ref()
                    .and_then(|d| serde_json::to_string(d).ok());

                let inserted = tx.execute(
                    "INSERT OR IGNORE INTO pd_packets (
                        session_id, packet_index, recorded_at_ms, rel_time,
                        name, sop, power_role, data_role, spec_rev, summary, raw_hex, detail_json
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                    params![
                        session_id,
                        packet.index,
                        recorded_at_ms,
                        packet.time,
                        packet.name,
                        packet.sop,
                        power_role,
                        data_role,
                        spec_rev,
                        packet.summary,
                        packet.raw,
                        detail_json
                    ],
                );

                if matches!(inserted, Ok(n) if n > 0) {
                    if let Some(st) = stats.as_mut().filter(|s| s.session_id == session_id) {
                        st.packet_count += 1;
                        dirty_stats = true;
                    }
                }
            }
            DbCommand::RecordEvent {
                session_id,
                recorded_at_ms,
                event_type,
                payload_json,
            } => {
                let _ = tx.execute(
                    "INSERT INTO session_events (session_id, recorded_at_ms, event_type, payload_json)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![session_id, recorded_at_ms, event_type, payload_json],
                );
            }
            DbCommand::UpdateSnapshot {
                session_id,
                spec_rev,
                active_pdo,
                cable,
                source,
                pdos,
            } => {
                if let Some(sr) = spec_rev {
                    let _ = tx.execute(
                        "UPDATE sessions SET spec_rev = ?1 WHERE id = ?2",
                        params![sr, session_id],
                    );
                }
                if let Some(ap) = active_pdo {
                    let _ = tx.execute(
                        "UPDATE sessions SET active_pdo = ?1 WHERE id = ?2",
                        params![ap, session_id],
                    );
                }
                if let Some(c) = *cable {
                    if let Ok(json) = serde_json::to_string(&c) {
                        let _ = tx.execute(
                            "UPDATE sessions SET cable_json = ?1 WHERE id = ?2",
                            params![json, session_id],
                        );
                    }
                }
                if let Some(s) = *source {
                    if let Ok(json) = serde_json::to_string(&s) {
                        let _ = tx.execute(
                            "UPDATE sessions SET source_json = ?1 WHERE id = ?2",
                            params![json, session_id],
                        );
                    }
                }
                if let Some(list) = pdos {
                    if let Ok(json) = serde_json::to_string(&list) {
                        let _ = tx.execute(
                            "UPDATE sessions SET pdos_json = ?1 WHERE id = ?2",
                            params![json, session_id],
                        );
                    }
                }
            }
            DbCommand::SetRecordingMode {
                session_id,
                recording_mode,
            } => {
                let _ = tx.execute(
                    "UPDATE sessions SET recording_mode = ?1 WHERE id = ?2",
                    params![recording_mode, session_id],
                );
            }
            DbCommand::StartSession { .. }
            | DbCommand::EndSession { .. }
            | DbCommand::Flush(_)
            | DbCommand::Shutdown(_) => {}
        }
    }

    if dirty_stats {
        if let Some(st) = stats.as_ref() {
            let avg_power = if st.sample_count > 0 {
                st.sum_power / st.sample_count as f64
            } else {
                0.0
            };
            let _ = tx.execute(
                "UPDATE sessions
                 SET sample_count = ?1,
                     packet_count = ?2,
                     max_voltage = ?3,
                     max_current = ?4,
                     max_power = ?5,
                     avg_power = ?6,
                     energy_wh = ?7
                 WHERE id = ?8",
                params![
                    st.sample_count,
                    st.packet_count,
                    st.max_voltage,
                    st.max_current,
                    st.max_power,
                    avg_power,
                    st.energy_wh,
                    st.session_id
                ],
            );
        }
    }

    if let Err(e) = tx.commit() {
        eprintln!("[k2-sqlite] commit failed: {}", e);
    }
}

fn map_session_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<SessionSummary> {
    Ok(SessionSummary {
        id: r.get(0)?,
        session_uid: r.get(1)?,
        title: r.get(2)?,
        device_name: r.get(3)?,
        device_vid: r.get(4)?,
        device_pid: r.get(5)?,
        device_serial: r.get(6)?,
        started_at: r.get(7)?,
        started_at_ms: r.get(8)?,
        ended_at: r.get(9)?,
        ended_at_ms: r.get(10)?,
        status: r.get(11)?,
        recording_mode: r.get(12)?,
        app_version: r.get(13)?,
        spec_rev: r.get(14)?,
        active_pdo: r.get(15)?,
        cable_json: r.get(16)?,
        source_json: r.get(17)?,
        pdos_json: r.get(18)?,
        sample_count: r.get(19)?,
        packet_count: r.get(20)?,
        max_voltage: r.get(21)?,
        max_current: r.get(22)?,
        max_power: r.get(23)?,
        avg_power: r.get(24)?,
        energy_wh: r.get(25)?,
        notes: r.get(26)?,
    })
}

fn map_sample_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<ElectricalSampleRow> {
    Ok(ElectricalSampleRow {
        id: r.get(0)?,
        session_id: r.get(1)?,
        seq: r.get(2)?,
        recorded_at_ms: r.get(3)?,
        elapsed_ms: r.get(4)?,
        voltage: r.get(5)?,
        current: r.get(6)?,
        power: r.get(7)?,
        raw_voltage: r.get(8)?,
        raw_current: r.get(9)?,
        raw_power: r.get(10)?,
        cc1: r.get(11)?,
        cc2: r.get(12)?,
        d_plus: r.get(13)?,
        d_minus: r.get(14)?,
        active_pdo: r.get(15)?,
        recording_state: r.get(16)?,
    })
}

fn map_packet_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<PdPacketRow> {
    Ok(PdPacketRow {
        id: r.get(0)?,
        session_id: r.get(1)?,
        packet_index: r.get(2)?,
        recorded_at_ms: r.get(3)?,
        rel_time: r.get(4)?,
        name: r.get(5)?,
        sop: r.get(6)?,
        power_role: r.get(7)?,
        data_role: r.get(8)?,
        spec_rev: r.get(9)?,
        summary: r.get(10)?,
        raw_hex: r.get(11)?,
        detail_json: r.get(12)?,
    })
}

fn build_traceable_electrical_csv(
    session: &SessionSummary,
    samples: &[ElectricalSampleRow],
) -> String {
    let mut lines = Vec::with_capacity(samples.len() + 12);
    let total_ms = samples.last().map(|s| s.elapsed_ms).unwrap_or(0);
    let total_sec = (total_ms / 1000).max(0);
    let th = total_sec / 3600;
    let tm = (total_sec % 3600) / 60;
    let ts = total_sec % 60;

    lines.push(format!("SUM,{}", samples.len()));
    lines.push(format!("TotalTime,=\"{}.{:02}:{:02}.000\"", th, tm, ts));
    lines.push("SampTime(ms),1000".into());
    lines.push(format!("DateTime,{}", session.started_at));
    lines.push(format!("SessionUID,{}", session.session_uid));
    lines.push(format!("Device,{}", csv_escape(&session.device_name)));
    lines.push(format!("ActivePDO,{}", csv_escape(&session.active_pdo)));
    lines.push(format!("SpecRev,{}", csv_escape(&session.spec_rev)));
    lines.push(String::new());
    lines.push(
        "Time(D.hh:mm:ss.ms),Voltage(V),Current(A),Power(W),RawVoltage(V),RawCurrent(A),CC1(V),CC2(V),D+(V),D-(V),ActivePDO,State,Timestamp(ms)"
            .into(),
    );

    for s in samples {
        let sec = s.elapsed_ms / 1000;
        let ms = s.elapsed_ms % 1000;
        let h = sec / 3600;
        let m = (sec % 3600) / 60;
        let sc = sec % 60;
        let time = format!("={}.{:02}:{:02}.{:03}", h, m, sc, ms);
        lines.push(format!(
            "{},{:.4},{:.4},{:.4},{:.4},{:.4},{:.2},{:.2},{:.3},{:.3},{},{},{}",
            time,
            s.voltage,
            -s.current,
            s.power,
            s.raw_voltage.unwrap_or(s.voltage),
            s.raw_current.unwrap_or(s.current),
            s.cc1,
            s.cc2,
            s.d_plus,
            s.d_minus,
            csv_escape(&s.active_pdo),
            csv_escape(&s.recording_state),
            s.recorded_at_ms
        ));
    }
    lines.join("\n")
}

fn build_traceable_packets_csv(session: &SessionSummary, packets: &[PdPacketRow]) -> String {
    let mut lines = Vec::with_capacity(packets.len() + 6);
    lines.push(format!("# SessionUID,{}", session.session_uid));
    lines.push(format!("# StartedAt,{}", session.started_at));
    lines.push(format!("# Device,{}", csv_escape(&session.device_name)));
    lines.push("序号,时间,Raw,SOP,消息类型,电源角色,数据角色,PD版本,时间戳(ms)".into());
    for p in packets {
        lines.push(format!(
            "{},{},{},{},{},{},{},{},{}",
            p.packet_index,
            p.rel_time,
            p.raw_hex,
            csv_escape(&p.sop),
            csv_escape(&p.name),
            csv_escape(&p.power_role),
            csv_escape(&p.data_role),
            csv_escape(&p.spec_rev),
            p.recorded_at_ms
        ));
    }
    lines.join("\n")
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn write_file_safely(path_str: &str, content: &str) -> Result<(), String> {
    let trimmed = path_str.trim();
    if trimmed.is_empty() {
        return Err("Export path is empty".into());
    }
    let out_path = Path::new(trimmed);
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            std::fs::create_dir_all(parent).map_err(err_str)?;
        }
    }
    std::fs::write(out_path, content).map_err(err_str)
}

fn finite_f64(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

fn err_str<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::ParsedPdPacket;

    #[test]
    fn sqlite_session_traceability_roundtrip() {
        let dir = std::env::temp_dir().join(format!("k2_sqlite_test_{}", Uuid::new_v4()));
        let db_path = dir.join("test.db");
        let db = DbState::open(db_path.clone()).expect("open sqlite db");

        let dev = DeviceInfo {
            vendor_id: 0x0716,
            product_id: 0x5060,
            product_name: "WITRN K2".into(),
            manufacturer: "WITRN".into(),
            serial_number: "SN12345".into(),
            path: "hid://test".into(),
            connected: true,
        };

        let (sid, uid) = db.start_session(&dev, "auto").expect("start session");
        assert!(sid > 0);
        assert!(!uid.is_empty());

        db.record_electrical_sample(ElectricalSampleInput {
            voltage: 20.0,
            current: 3.0,
            power: 60.0,
            raw_voltage: Some(20.05),
            raw_current: Some(3.01),
            raw_power: Some(60.35),
            cc1: 1.7,
            cc2: 0.0,
            d_plus: 0.0,
            d_minus: 0.0,
            active_pdo: Some("Fixed 20V 3A".into()),
            recording_state: Some("recording".into()),
        });
        std::thread::sleep(Duration::from_millis(50));
        db.record_electrical_sample(ElectricalSampleInput {
            voltage: 20.0,
            current: 2.0,
            power: 40.0,
            raw_voltage: Some(20.0),
            raw_current: Some(2.0),
            raw_power: Some(40.0),
            cc1: 1.7,
            cc2: 0.0,
            d_plus: 0.0,
            d_minus: 0.0,
            active_pdo: Some("Fixed 20V 3A".into()),
            recording_state: Some("recording".into()),
        });

        db.record_packet(ProcessedPacket {
            index: 1,
            time: "00:00.010".into(),
            name: "Source_Capabilities".into(),
            raw: "FE08E061112C910108".into(),
            sop: "SOP".into(),
            summary: "[1] Fixed 5.00 3.00".into(),
            detail: Some(ParsedPdPacket {
                message_name: "Source_Capabilities".into(),
                sop: "SOP".into(),
                header: None,
                pdos: vec![],
                vdm: None,
                fields: vec![],
                summary: "[1] Fixed 5.00 3.00".into(),
                raw_hex: "FE08E061112C910108".into(),
                payload_length: 8,
            }),
        });

        db.update_snapshot(
            Some("PD 3.x".into()),
            Some("Fixed 20V 3A".into()),
            None,
            None,
            None,
        );
        db.end_active_session("test_done");
        db.flush();

        let summary = db.get_session(sid).expect("get session");
        assert_eq!(summary.status, "completed");
        assert_eq!(summary.sample_count, 2);
        assert_eq!(summary.packet_count, 1);
        assert_eq!(summary.active_pdo, "Fixed 20V 3A");
        assert_eq!(summary.spec_rev, "PD 3.x");
        assert!(summary.energy_wh > 0.0);

        let samples = db.load_session_samples(sid, None, None).expect("samples");
        assert_eq!(samples.len(), 2);
        let packets = db.load_session_packets(sid, None, None).expect("packets");
        assert_eq!(packets.len(), 1);
        let events = db.load_session_events(sid).expect("events");
        assert!(events.len() >= 2);

        db.update_session(sid, Some("测试充电记录".into()), Some("备注内容".into()))
            .expect("update session");
        let updated = db.list_sessions(Some(10), Some(0), Some("备注".into())).expect("search");
        assert_eq!(updated.len(), 1);
        assert_eq!(updated[0].title, "测试充电记录");

        let csv_path = dir.join("elec.csv");
        db.export_session_csv(sid, "electrical", csv_path.to_str().unwrap())
            .expect("export csv");
        let csv_content = std::fs::read_to_string(&csv_path).unwrap();
        assert!(csv_content.contains(&uid));

        let json_path = dir.join("bundle.json");
        db.export_session_json(sid, json_path.to_str().unwrap())
            .expect("export json");
        let json_content = std::fs::read_to_string(&json_path).unwrap();
        assert!(json_content.contains("测试充电记录"));

        let backup_path = dir.join("backup.db");
        db.backup_database(backup_path.to_str().unwrap()).expect("backup");
        assert!(backup_path.exists());

        db.delete_session(sid).expect("delete session");
        let info = db.get_info().expect("db info");
        assert_eq!(info.session_count, 0);
        assert_eq!(info.sample_count, 0);
        assert_eq!(info.packet_count, 0);
        assert_eq!(info.event_count, 0);

        db.shutdown();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pd_packets_dedup_and_backfill_preserve_order_and_count() {
        let dir = std::env::temp_dir().join(format!("k2_sqlite_dedup_{}", Uuid::new_v4()));
        let db_path = dir.join("test.db");

        // 模拟旧库（无唯一索引且含重复记录），验证迁移安全
        {
            std::fs::create_dir_all(&dir).expect("create temp dir");
            let conn = open_connection(&db_path).expect("open raw db");
            conn.execute_batch(
                "CREATE TABLE sessions (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    session_uid TEXT NOT NULL UNIQUE,
                    title TEXT NOT NULL,
                    device_name TEXT NOT NULL DEFAULT 'WITRN K2',
                    device_vid INTEGER,
                    device_pid INTEGER,
                    device_serial TEXT NOT NULL DEFAULT '',
                    device_path TEXT NOT NULL DEFAULT '',
                    started_at TEXT NOT NULL,
                    started_at_ms INTEGER NOT NULL,
                    ended_at TEXT,
                    ended_at_ms INTEGER,
                    status TEXT NOT NULL DEFAULT 'recording',
                    recording_mode TEXT NOT NULL DEFAULT 'auto',
                    app_version TEXT NOT NULL DEFAULT '',
                    spec_rev TEXT NOT NULL DEFAULT '--',
                    active_pdo TEXT NOT NULL DEFAULT '--',
                    cable_json TEXT,
                    source_json TEXT,
                    pdos_json TEXT,
                    sample_count INTEGER NOT NULL DEFAULT 0,
                    packet_count INTEGER NOT NULL DEFAULT 0,
                    max_voltage REAL NOT NULL DEFAULT 0,
                    max_current REAL NOT NULL DEFAULT 0,
                    max_power REAL NOT NULL DEFAULT 0,
                    avg_power REAL NOT NULL DEFAULT 0,
                    energy_wh REAL NOT NULL DEFAULT 0,
                    notes TEXT NOT NULL DEFAULT ''
                );
                CREATE TABLE pd_packets (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                    packet_index INTEGER NOT NULL,
                    recorded_at_ms INTEGER NOT NULL,
                    rel_time TEXT NOT NULL,
                    name TEXT NOT NULL,
                    sop TEXT NOT NULL,
                    power_role TEXT NOT NULL DEFAULT '',
                    data_role TEXT NOT NULL DEFAULT '',
                    spec_rev TEXT NOT NULL DEFAULT '',
                    summary TEXT NOT NULL DEFAULT '',
                    raw_hex TEXT NOT NULL,
                    detail_json TEXT
                );
                CREATE INDEX idx_packets_session_idx ON pd_packets(session_id, packet_index);
                INSERT INTO sessions (session_uid, title, started_at, started_at_ms)
                    VALUES ('legacy-uid', 'legacy', '2026-01-01T00:00:00Z', 1);
                INSERT INTO pd_packets (session_id, packet_index, recorded_at_ms, rel_time, name, sop, raw_hex)
                    VALUES (1, 1, 10, '00:00.010', 'First', 'SOP', 'AA'),
                           (1, 1, 11, '00:00.011', 'DuplicateFirst', 'SOP', 'BB');",
            )
            .expect("seed legacy db");
        }

        let db = DbState::open(db_path).expect("open migrated sqlite db");
        let legacy_pkts = db.load_session_packets(1, None, None).expect("legacy packets");
        assert_eq!(legacy_pkts.len(), 1);
        assert_eq!(legacy_pkts[0].name, "First");

        let dev = DeviceInfo {
            vendor_id: 0x0716,
            product_id: 0x5060,
            product_name: "WITRN K2".into(),
            manufacturer: "WITRN".into(),
            serial_number: "SN-DEDUP".into(),
            path: "hid://dedup".into(),
            connected: true,
        };
        let (sid, _) = db.start_session(&dev, "auto").expect("start session");

        let make_pkt = |index: u32, name: &str| ProcessedPacket {
            index,
            time: format!("00:00.{:03}", index),
            name: name.into(),
            raw: format!("FE{:02X}E0", index),
            sop: "SOP".into(),
            summary: name.into(),
            detail: None,
        };

        // 回填乱序 + 重复包
        let mut buffered = vec![
            make_pkt(3, "PS_RDY"),
            make_pkt(1, "Source_Capabilities"),
            make_pkt(2, "Request"),
        ];
        buffered.sort_by_key(|p| p.index);
        for pkt in buffered {
            db.record_packet(pkt);
        }
        // 模拟与实时 HID 线程并发重复写入相同 packet_index
        db.record_packet(make_pkt(1, "Source_Capabilities_Dup"));
        db.record_packet(make_pkt(2, "Request_Dup"));
        db.record_packet(make_pkt(4, "Accept"));
        db.flush();

        let summary = db.get_session(sid).expect("get session");
        assert_eq!(summary.packet_count, 4);

        let rows = db.load_session_packets(sid, None, None).expect("load packets");
        let indices: Vec<u32> = rows.iter().map(|r| r.packet_index).collect();
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(indices, vec![1, 2, 3, 4]);
        assert_eq!(names, vec!["Source_Capabilities", "Request", "PS_RDY", "Accept"]);

        db.shutdown();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
