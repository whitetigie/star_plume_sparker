use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct CharacterCard {
    pub name: String,
    pub description: String,
    pub personality: String,
    pub first_mes: String,
    pub mes_example: String,
    pub scenario: String,
    pub system_prompt: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct LorebookEntry {
    pub content: String,
    pub comment: String,
    pub constant: bool,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Lorebook {
    pub entries: Vec<LorebookEntry>,
}
