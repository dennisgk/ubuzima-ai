pub mod inference;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}
pub fn display_time(utc: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(utc)
        .map(|t| {
            t.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M %:z")
                .to_string()
        })
        .unwrap_or_else(|_| "Invalid timestamp".into())
}
#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
pub enum Language {
    #[default]
    English,
    French,
    Kinyarwanda,
}
impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "eng_Latn",
            Self::French => "fra_Latn",
            Self::Kinyarwanda => "kin_Latn",
        }
    }
    pub fn text<'a>(self, en: &'a str, fr: &'a str, rw: &'a str) -> &'a str {
        match self {
            Self::English => en,
            Self::French => fr,
            Self::Kinyarwanda => rw,
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Form {
    pub id: String,
    pub answers: [String; 11],
    pub finalized: bool,
    pub updated: String,
}
impl Form {
    pub fn new() -> Self {
        Self {
            id: format!("form-{}", chrono::Utc::now().timestamp_micros()),
            updated: now(),
            ..Default::default()
        }
    }
    pub fn answered_count(&self) -> usize {
        self.answers.iter().filter(|s| !s.trim().is_empty()).count()
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.answers.iter().any(|a| a.len() > 16000) {
            return Err("Answer too long".into());
        }
        for (i, options) in [
            (1, vec!["today", "days", "weeks", "longer"]),
            (6, vec!["yes", "no", "unsure"]),
            (
                8,
                vec!["constant", "intermittent", "worsening", "improving"],
            ),
        ] {
            if !self.answers[i].is_empty() && !options.contains(&self.answers[i].as_str()) {
                return Err("Invalid option".into());
            }
        }
        if !self.answers[7].is_empty() && !self.answers[7].parse::<u8>().is_ok_and(|x| x <= 10) {
            return Err("Invalid severity".into());
        }
        Ok(())
    }
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Message {
    pub role: String,
    pub text: String,
    pub timestamp: String,
    pub form: Option<String>,
    #[serde(default)]
    pub source_language: Language,
    #[serde(default)]
    pub translations: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub images: Vec<String>,
    #[serde(default)]
    pub actions: Vec<SuggestedAction>,
}
impl Message {
    pub fn new(role: &str, text: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            text: text.into(),
            timestamp: now(),
            form: None,
            source_language: Language::English,
            translations: Default::default(),
            images: vec![],
            actions: vec![],
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub title_pending: bool,
    pub demo: bool,
    pub messages: Vec<Message>,
}
impl Conversation {
    pub fn new() -> Self {
        Self {
            id: format!("chat-{}", chrono::Utc::now().timestamp_micros()),
            title: "New conversation".into(),
            title_pending: true,
            demo: false,
            messages: vec![],
        }
    }
}
impl Default for Conversation {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct State {
    pub language: Language,
    pub chats: Vec<Conversation>,
    pub forms: Vec<Form>,
    pub images: Vec<Analysis>,
    #[serde(default)]
    pub drafts: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub speech_results: Vec<serde_json::Value>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Analysis {
    pub id: String,
    pub path: String,
    pub hash: String,
    pub model: String,
    pub output: Option<serde_json::Value>,
    pub status: String,
    pub timestamp: String,
}
pub struct Store {
    conn: Connection,
    pub root: PathBuf,
}
impl Store {
    pub fn open(root: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        std::fs::create_dir_all(root.join("media"))?;
        let conn = Connection::open(root.join("ubuzima.sqlite3"))?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; CREATE TABLE IF NOT EXISTS migrations(version INTEGER PRIMARY KEY); INSERT OR IGNORE INTO migrations VALUES(1); CREATE TABLE IF NOT EXISTS state(id INTEGER PRIMARY KEY CHECK(id=1), payload TEXT NOT NULL, updated TEXT NOT NULL); CREATE TABLE IF NOT EXISTS records(id TEXT PRIMARY KEY, kind TEXT NOT NULL, payload TEXT NOT NULL, updated TEXT NOT NULL); CREATE TABLE IF NOT EXISTS attachments(hash TEXT PRIMARY KEY,path TEXT NOT NULL,bytes INTEGER NOT NULL);")?;
        Ok(Self {
            conn,
            root: root.into(),
        })
    }
    pub fn load(&self) -> Result<State, Box<dyn std::error::Error>> {
        use rusqlite::OptionalExtension;
        let json: Option<String> = self
            .conn
            .query_row("SELECT payload FROM state WHERE id=1", [], |r| r.get(0))
            .optional()?;
        let mut state: State = match json {
            Some(s) => serde_json::from_str(&s)?,
            None => State::default(),
        };
        for chat in &mut state.chats {
            if let Some(title) = chat.title.strip_suffix(" (fallback)") {
                chat.title = title.to_string();
                chat.title_pending = true;
            }
        }
        Ok(state)
    }
    pub fn save(&mut self, state: &State) -> Result<(), Box<dyn std::error::Error>> {
        for f in &state.forms {
            f.validate()?;
        }
        let tx = self.conn.transaction()?;
        tx.execute("INSERT INTO state VALUES(1,?1,?2) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload,updated=excluded.updated",params![serde_json::to_string(state)?,now()])?;
        tx.execute("DELETE FROM records", [])?;
        for f in &state.forms {
            tx.execute(
                "INSERT INTO records VALUES(?1,'form',?2,?3)",
                params![f.id, serde_json::to_string(f)?, f.updated],
            )?;
        }
        for c in &state.chats {
            tx.execute(
                "INSERT INTO records VALUES(?1,'conversation',?2,?3)",
                params![c.id, serde_json::to_string(c)?, now()],
            )?;
        }
        for a in &state.images {
            tx.execute(
                "INSERT INTO records VALUES(?1,'analysis',?2,?3)",
                params![a.id, serde_json::to_string(a)?, a.timestamp],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
    pub fn import_bytes(
        &self,
        bytes: &[u8],
        extension: &str,
    ) -> Result<(String, String), Box<dyn std::error::Error>> {
        if bytes.len() > 25 * 1024 * 1024 {
            return Err("File exceeds 25 MB".into());
        }
        if !["png", "wav"].contains(&extension) {
            return Err("Unsupported normalized media format".into());
        }
        let hash = format!("{:x}", Sha256::digest(bytes));
        let relative = format!("media/{hash}.{extension}");
        std::fs::write(self.root.join(&relative), bytes)?;
        self.conn.execute(
            "INSERT OR IGNORE INTO attachments VALUES(?1,?2,?3)",
            params![hash, relative, bytes.len()],
        )?;
        Ok((relative, hash))
    }
    pub fn export(&self, state: &State) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let p = self.root.join("export.json");
        std::fs::write(&p, serde_json::to_vec_pretty(state)?)?;
        Ok(p)
    }
    pub fn resolve_media(&self, relative: &str) -> Result<PathBuf, String> {
        if !relative.starts_with("media/")
            || relative.contains("..")
            || relative.contains('\\')
            || Path::new(relative).is_absolute()
        {
            return Err("Unsafe media path".into());
        }
        Ok(self.root.join(relative))
    }
}
pub trait MessagingTransport {
    fn reply(&self, input: &str) -> Message;
}
pub struct DemoTransport;
impl MessagingTransport for DemoTransport {
    fn reply(&self, input: &str) -> Message {
        let body = if input.to_lowercase().contains("form") {
            "The form is stored in this local demonstration thread."
        } else {
            "You can review your health story or attach a saved form here. This demonstration cannot arrange care."
        };
        Message::new(
            "demo",
            format!(
                "Demo / simulated CHW; no actual health worker is receiving or responding. {body}"
            ),
        )
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Action {
    OpenForm,
    OpenImageAnalysis,
    OpenMessages,
    UrgentNotice,
    OpenRecord,
    ShareWithCHW,
}
pub fn validate_action(value: &str, consent: bool) -> Result<Action, String> {
    let a: Action =
        serde_json::from_str(&format!("\"{value}\"")).map_err(|_| "Action not allowed")?;
    if a == Action::ShareWithCHW && !consent {
        return Err("Confirmation required".into());
    }
    Ok(a)
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SuggestedAction {
    pub action: Action,
    pub label: String,
    pub record_id: Option<String>,
}
pub fn parse_action_calls(raw: &str) -> (String, Vec<SuggestedAction>) {
    if let Ok(envelope) = serde_json::from_str::<serde_json::Value>(raw)
        && let Some(calls) = envelope["tool_calls"].as_array()
    {
        let wrapped = calls
            .iter()
            .map(|call| format!("<tool_call>{call}</tool_call>"))
            .collect::<String>();
        let (_, actions) = parse_action_calls(&wrapped);
        return (envelope["text"].as_str().unwrap_or("").to_string(), actions);
    }
    let mut text = String::new();
    let mut rest = raw;
    let mut actions = vec![];
    while let Some(start) = rest.find("<tool_call>") {
        text.push_str(&rest[..start]);
        let after = &rest[start + 11..];
        let Some(end) = after.find("</tool_call>") else {
            rest = "";
            break;
        };
        if let Ok(call) = serde_json::from_str::<serde_json::Value>(after[..end].trim())
            && call["name"] == "offer_action"
            && let Some(name) = call["arguments"]["action"].as_str()
            && let Ok(action) = validate_action(name, false)
            && actions.len() < 3
        {
            let label = call["arguments"]["label"]
                .as_str()
                .unwrap_or("")
                .trim()
                .chars()
                .take(60)
                .collect::<String>();
            let record_id = call["arguments"]["record_id"]
                .as_str()
                .map(|s| s.chars().take(128).collect());
            if !label.is_empty()
                && !actions
                    .iter()
                    .any(|a: &SuggestedAction| a.action == action && a.record_id == record_id)
            {
                actions.push(SuggestedAction {
                    action,
                    label,
                    record_id,
                });
            }
        }
        rest = &after[end + 12..];
    }
    text.push_str(rest);
    (text.trim().to_string(), actions)
}
/// Decode only the root JSON text field while the model is still generating.
pub fn partial_action_text(raw: &str) -> Option<String> {
    let mut depth = 0i32;
    let mut start = None;
    let mut escaped = false;
    for (index, ch) in raw.char_indices() {
        if let Some(begin) = start {
            if escaped {
                escaped = false;
                continue;
            }
            if ch == '\\' {
                escaped = true;
                continue;
            }
            if ch == '"' {
                start = None;
                if depth == 1 && &raw[begin + 1..index] == "text" {
                    let after = raw[index + 1..]
                        .trim_start()
                        .strip_prefix(':')?
                        .trim_start();
                    if !after.starts_with('"') {
                        return None;
                    }
                    let mut slash = false;
                    for (n, c) in after.char_indices().skip(1) {
                        if slash {
                            slash = false;
                        } else if c == '\\' {
                            slash = true;
                        } else if c == '"' {
                            return serde_json::from_str(&after[..=n]).ok();
                        }
                    }
                    for trim in 0..=12 {
                        let end = after.len().saturating_sub(trim);
                        if let Some(prefix) = after.get(..end)
                            && let Ok(text) = serde_json::from_str::<String>(&format!("{prefix}\""))
                        {
                            return Some(text);
                        }
                    }
                    return None;
                }
            }
        } else {
            match ch {
                '{' | '[' => depth += 1,
                '}' | ']' => depth -= 1,
                '"' => start = Some(index),
                _ => {}
            }
        }
    }
    None
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImageQuality {
    pub usable: bool,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Finding {
    pub finding: String,
    pub location: Option<String>,
    pub description: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    #[serde(default)]
    pub preliminary_advice: String,
    pub body_region: Option<String>,
    pub image_quality: ImageQuality,
    pub primary_visual_category: String,
    pub visible_findings: Vec<Finding>,
    pub uncertainties: Vec<String>,
}
pub fn parse_observation(raw: &str) -> Result<Observation, String> {
    if raw.len() > 32000 {
        return Err("Model output exceeds schema size limit".into());
    }
    let text = raw
        .trim()
        .strip_prefix("```json")
        .unwrap_or(raw.trim())
        .trim();
    let text = text.strip_suffix("```").unwrap_or(text).trim();
    let value: Observation = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if ![
        "wound",
        "rash",
        "lesion",
        "swelling",
        "discoloration",
        "oral",
        "other",
        "normal",
        "uncertain",
    ]
    .contains(&value.primary_visual_category.as_str())
        || value.visible_findings.len() > 64
    {
        return Err("Invalid visual category or excessive findings".into());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optional_form_and_zero() {
        let mut f = Form::new();
        assert_eq!(f.answered_count(), 0);
        f.answers[7] = "0".into();
        assert_eq!(f.answered_count(), 1);
        assert!(f.validate().is_ok());
        f.answers[7] = "11".into();
        assert!(f.validate().is_err());
    }
    #[test]
    fn actions_are_allowlisted() {
        assert!(validate_action("OpenForm", false).is_ok());
        assert!(validate_action("ShareWithCHW", false).is_err());
        assert!(validate_action("file:///secret", true).is_err());
        let (text, buttons) = parse_action_calls(
            r#"{"tool_calls":[{"name":"offer_action","arguments":{"action":"OpenForm","label":"Fill out form","record_id":null}},{"name":"offer_action","arguments":{"action":"ShareWithCHW","label":"Send","record_id":null}},{"name":"run_command","arguments":{"action":"OpenRecord","label":"Command"}}],"text":"Tell me more."}"#,
        );
        assert_eq!(text, "Tell me more.");
        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0].action, Action::OpenForm);
        assert_eq!(
            partial_action_text(r#"{"tool_calls":[],"text":"Hello"#),
            Some("Hello".into())
        );
        assert_eq!(
            partial_action_text(r#"{"tool_calls":[],"text":"Line\nnext\u00e9"#),
            Some("Line\nnexté".into())
        );
        assert_eq!(
            partial_action_text(
                r#"{"tool_calls":[{"name":"offer_action","arguments":{"label":"text"}}]"#
            ),
            None
        );
    }
    #[test]
    fn persistence_round_trip() {
        let root = std::env::temp_dir().join(format!(
            "ubuzima-test-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        let mut db = Store::open(&root).unwrap();
        let mut s = State {
            language: Language::French,
            ..Default::default()
        };
        let mut f = Form::new();
        f.answers[7] = "0".into();
        s.forms.push(f);
        let mut legacy = Conversation::new();
        legacy.title = "Saved title (fallback)".into();
        legacy.title_pending = false;
        s.chats.push(legacy);
        db.save(&s).unwrap();
        let loaded = db.load().unwrap();
        assert_eq!(loaded.language, Language::French);
        assert_eq!(loaded.chats[0].title, "Saved title");
        assert!(loaded.chats[0].title_pending);
        assert_eq!(loaded.forms[0].answered_count(), 1);
        assert!(db.resolve_media("media/../../secret").is_err());
        drop(db);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn demo_is_explicit() {
        assert!(
            DemoTransport
                .reply("hello")
                .text
                .contains("no actual health worker")
        );
    }
}
