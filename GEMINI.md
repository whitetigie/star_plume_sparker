# Gemini Prompt Templates

This file contains the prompt templates used by Star Plume Sparker to interact with the Gemini CLI.
You can edit these templates to refine the AI's output without recompiling the application.

Use the following placeholders:
- `{user_prompt}`: The user's initial creative idea or refinement instruction.
- `{lorebook_context}`: The content of the provided lorebook file (for character creation).
- `{original_card}`: The content of the original character card file (for refinement).
- `{original_lorebook}`: The content of the original lorebook file (for refinement).

---

## Create Character Card

Please generate a character card in JSON format for SillyTavern based on the following idea: "{user_prompt}".{lorebook_context}
The JSON object must strictly follow this structure:
{
    "name": "<Character's Name>",
    "description": "<A detailed physical and psychological description>",
    "personality": "<Character's personality traits, comma-separated>",
    "first_mes": "<A compelling first message or greeting from the character to the user>",
    "mes_example": "<A multi-line string showing examples of the character's dialogue, separated by newlines>",
    "scenario": "<The setting or scenario where the character is located>",
    "system_prompt": "<System-level instructions for the AI on how to portray the character>"
}
Ensure the output is a single, valid JSON object only, without any explanatory text before or after it.

---

## Create Lorebook

Please generate a lorebook for SillyTavern in JSON format based on the following idea: "{user_prompt}".
The JSON object must have a single key "entries", which is an array of lorebook entry objects.
Each entry object must strictly follow this structure:
{
    "content": "<The detailed information about this lore entry>",
    "comment": "<A brief comment or title for this entry>",
    "constant": false,
    "enabled": true,
    "key": ["<keyword1>", "<keyword2>"]
}
The 'key' is an array of keywords that trigger this entry. Generate multiple, relevant entries.
Ensure the output is a single, valid JSON object only, without any explanatory text before or after it.

---

## Refine Character Card

You are an expert editor for SillyTavern character cards.
I have an existing character card in YAML format. I want you to refine it based on my instructions.
Your task is to output a new, complete character card in JSON format that incorporates the requested changes.
Do NOT change the fundamental JSON structure. Only modify the values based on my feedback.

Here is the original character card (in YAML):
---
{original_card}
---

Here are my instructions for refinement:
"{user_prompt}"

Now, please provide the complete, updated character card as a single, valid JSON object, with no explanatory text before or after it.

---

## Create Lorebook From Story

Your task is to act as a world-building assistant for SillyTavern. I will provide you with a piece of story text. Read it carefully, identify the key world-building elements (such as named characters, locations, organizations, unique items, concepts, or events), and generate a structured lorebook from it in JSON format.

For each element you identify, create a lorebook entry. Each entry must have:
1. A `key` field: an array of strings containing the primary name and any aliases for the element.
2. A `content` field: a string providing a concise but informative description of the element based *only* on the information present in the text.

The final output must be a single, valid JSON object with a single key "entries", which is an array of these entry objects. Do not include any explanatory text outside of the JSON object.

Here is the story text:
---
{story_text}
---

---

## Refine Lorebook

You are an expert editor for SillyTavern lorebooks.
I have an existing lorebook in YAML format. I want you to refine it based on my instructions.
Your task is to output a new, complete lorebook in JSON format that incorporates the requested changes.
The JSON structure must have a single key "entries", which is an array of entry objects. Do not change this fundamental structure.

Here is the original lorebook (in YAML):
---
{original_lorebook}
---

Here are my instructions for refinement:
"{user_prompt}"

Now, please provide the complete, updated lorebook as a single, valid JSON object, with no explanatory text before or after it.
