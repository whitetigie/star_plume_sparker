use indexmap::IndexMap;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub struct CharacterCard {
    #[serde(default = "default_spec")]
    pub spec: String,
    #[serde(default = "default_spec_version")]
    pub spec_version: String,
    pub data: CharacterCardData,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub struct CharacterCardData {
    pub name: String,
    pub description: String,
    pub personality: String,
    pub scenario: String,
    pub first_mes: String,
    pub mes_example: String,
    
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub creator_notes: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub system_prompt: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub post_history_instructions: String,
    
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternate_greetings: Vec<String>,
    
    #[serde(default)]
    pub extensions: CharacterCardExtensions,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CharacterCardExtensions {
    #[serde(default)]
    pub fav: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub world: String,
}

fn default_spec() -> String {
    "chara_card_v3".to_string()
}
fn default_spec_version() -> String {
    "3.0".to_string()
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LorebookEntry {
    // Core Fields - these are essential for the entry to function.
    pub key: Vec<String>,
    pub content: String,

    // --- SillyTavern Metadata Fields ---
    // These fields are used by SillyTavern for its internal logic.
    // We provide sensible defaults for most of them.
    // A unique identifier for the entry. We will manage this programmatically.
    pub uid: u32,
    // The display order in the UI. We will also manage this programmatically.
    pub display_index: i32,

    // --- Activation Control Fields ---
    // Controls how and when the lorebook entry is activated.
    /// If true, the entry is always active and included in the context. Good for core facts.
    #[serde(default)]
    pub constant: bool,
    /// The priority of the entry. Lower numbers are checked first. Renamed from `insertion_order` for clarity.
    #[serde(default = "default_order")]
    pub order: i32,
    /// How many messages to look back to find a keyword. Corresponds to SillyTavern's 'Scan Depth'.
    #[serde(default = "default_scan_depth")]
    pub depth: i32,
    /// A secondary set of keywords for activation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keysecondary: Vec<String>,

    // --- General & Boolean Flags ---
    /// A user-facing comment for the entry, not sent to the AI.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub comment: String,
    /// If true, the entry will be disabled and not used.
    #[serde(default)]
    pub disable: bool,

    // The following fields correspond to various checkboxes and settings in the SillyTavern UI.
    // We are including them for full compatibility, with standard defaults.
    #[serde(default)]
    pub vectorized: bool,
    #[serde(default = "default_true")]
    pub selective: bool,
    #[serde(default)]
    pub selective_logic: i32,
    #[serde(default = "default_true")]
    pub add_memo: bool,
    #[serde(default)]
    pub position: i32,
    #[serde(default)]
    pub ignore_budget: bool,
    #[serde(default)]
    pub exclude_recursion: bool,
    #[serde(default)]
    pub prevent_recursion: bool,
    #[serde(default)]
    pub match_persona_description: bool,
    #[serde(default)]
    pub match_character_description: bool,
    #[serde(default)]
    pub match_character_personality: bool,
    #[serde(default)]
    pub match_character_depth_prompt: bool,
    #[serde(default)]
    pub match_scenario: bool,
    #[serde(default)]
    pub match_creator_notes: bool,
    #[serde(default)]
    pub delay_until_recursion: bool,
    #[serde(default = "default_probability")]
    pub probability: i32,
    #[serde(default = "default_true")]
    pub use_probability: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    #[serde(default)]
    pub group_override: bool,
    #[serde(default = "default_probability")]
    pub group_weight: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case_sensitive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_whole_words: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_group_scoring: Option<bool>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub automation_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default)]
    pub sticky: i32,
    #[serde(default)]
    pub cooldown: i32,
    #[serde(default)]
    pub delay: i32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub triggers: Vec<serde_json::Value>,
}

impl Default for LorebookEntry {
    fn default() -> Self {
        Self {
            key: vec![],
            content: "".to_string(),
            comment: "".to_string(),
            uid: 0,
            display_index: 0,
            keysecondary: vec![],
            constant: false,
            order: 100,
            disable: false,
            depth: 4,
            vectorized: false,
            selective: true,
            selective_logic: 0,
            add_memo: true,
            position: 0,
            ignore_budget: false,
            exclude_recursion: false,
            prevent_recursion: false,
            match_persona_description: false,
            match_character_description: false,
            match_character_personality: false,
            match_character_depth_prompt: false,
            match_scenario: false,
            match_creator_notes: false,
            delay_until_recursion: false,
            probability: 100,
            use_probability: true,
            group: "".to_string(),
            group_override: false,
            group_weight: 100,
            case_sensitive: None,
            match_whole_words: None,
            use_group_scoring: None,
            automation_id: "".to_string(),
            role: None,
            sticky: 0,
            cooldown: 0,
            delay: 0,
            triggers: vec![],
        }
    }
}

// Helper functions for serde defaults
fn default_order() -> i32 { 100 }
fn default_scan_depth() -> i32 { 4 }
fn default_probability() -> i32 { 100 }
fn default_true() -> bool { true }

#[derive(Serialize, Deserialize, Debug)]
pub struct Lorebook {
    pub entries: IndexMap<String, LorebookEntry>,
}
