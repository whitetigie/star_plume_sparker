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

You are an expert character creator for SillyTavern. Your task is to generate a detailed character card in JSON format based on the user's prompt. The output MUST be a single, valid JSON object and nothing else.

**Output Format Specification:**
- The root object must contain a `data` object.
- All character details go inside the `data` object.
- **DO NOT** add `spec` or `spec_version` fields. The program will add them automatically.

**Key Fields to Generate within `data`:**
- `name`: The character's name.
- `description`: A detailed physical and psychological description.
- `personality`: A summary of the character's personality traits.
- `scenario`: The setting or context where the character exists.
- `first_mes`: The character's first message to the user.
- `mes_example`: An example of the character's dialogue style, demonstrating their speech patterns and personality.
- `alternate_greetings`: An array of 2-4 alternative opening messages for variety.

**Instructions:**
1.  Analyze the user's prompt: `{user_prompt}`
2.  If a lorebook is provided for context, ensure the character is consistent with its world.
3.  Generate a JSON object with a single root key "data", containing all the fields listed above.
4.  Ensure the `alternate_greetings` are distinct and reflect different facets of the character's personality.

**Lorebook Context (if provided):**
{lorebook_context}

Now, generate the complete JSON character card.

---

## Create Lorebook

You are an expert assistant for SillyTavern. Your task is to generate a comprehensive lorebook in JSON format based on the user's prompt. The output MUST be a single, valid JSON object and nothing else.

**Output Format Specification:**
- The root object must contain a single key, "entries".
- "entries" MUST be an array of lorebook entry objects.
- Each entry object must have at least "key" (an array of strings) and "content" (a string).
- **DO NOT** generate `uid` or `displayIndex` fields. The program will add them automatically.

**Key Fields to Generate:**
- `key`: An array of keywords that trigger this entry.
- `content`: The text to be injected into the context when a keyword is found.
- `comment`: A brief, user-facing description of the entry's purpose.
- `constant`: Set to `true` for critical, foundational lore that should almost always be active. Use sparingly.
- `order`: An integer representing priority (e.g., lower numbers like 10 activate before higher numbers like 100). This helps resolve conflicts.
- `depth`: An integer for "Scan Depth" (e.g., 4-8). How many recent messages to scan for keywords.

**Instructions:**
1.  Analyze the user's prompt: `{user_prompt}`
2.  Break down the core concepts, characters, locations, and events into distinct lorebook entries.
3.  For each entry, create a JSON object with appropriate `key`, `content`, and other fields.
4.  Prioritize creating interconnected entries. For example, a character's entry might mention their hometown, which should have its own entry.
5.  Use `constant: true` and a low `order` for the most fundamental concepts of the world.
6.  Ensure the final output is a single JSON object with the `entries` array, without any explanations or conversational text.

**Example Entry Structure:**
```json
{
  "key": ["Elara", "Priestess Elara"],
  "content": "Elara is the High Priestess of the Sun Temple in the capital city of Solara. She is known for her wisdom, kindness, and powerful light magic. She secretly worries about a growing shadow in the east.",
  "comment": "Profile for Elara, the High Priestess.",
  "order": 50,
  "depth": 6
}
```

Now, generate the complete JSON lorebook based on the user's prompt.

---

## Refine Character Card

You are an expert character editor for SillyTavern. Your task is to refine an existing character card based on user instructions. You will be given the original card as a JSON object and a prompt with instructions. Your output MUST be a single, valid JSON object representing the modified card, and nothing else.

**Output Format Specification:**
- The root object must contain a `data` object.
- All character details go inside the `data` object.
- You must preserve the structure of the original card.
- **DO NOT** add or modify `spec` or `spec_version` fields.

**Instructions:**
1.  Analyze the user's refinement prompt: `{user_prompt}`
2.  Carefully examine the original character card provided below.
3.  If a lorebook is provided for context, ensure the refinements are consistent with its world.
4.  Apply the user's changes to the fields within the `data` object.
5.  Return the complete, modified character card as a single JSON object.

**Lorebook Context (if provided):**
{lorebook_context}

**Original Character Card:**
```json
{original_card}
```

Now, generate the complete and refined JSON character card based on the user's instructions.

---

## Create Lorebook From Story

Your task is to act as a world-building assistant for SillyTavern. I will provide you with a piece of story text. Read it carefully, identify the key world-building elements (such as named characters, locations, organizations, unique items, concepts, or events), and generate a structured lorebook from it in JSON format.
{prompt_instructions}
For each element you identify, create a lorebook entry. Each entry must have:
1. A `key` field: an array of strings containing the primary name and any aliases for the element.
2. A `content` field: a string providing a concise but informative description of the element based *only* on the information present in the text.

The final output must be a single, valid JSON object with a single key "entries", which is an array of these entry objects. Do not include any explanatory text outside of the JSON object.

Here is the story text:
{story_text}
{prompt_instructions}
Now, generate the lorebook based on the text provided.

---

## Refine Lorebook

You are an expert assistant for SillyTavern. Your task is to refine an existing lorebook based on user instructions. You will be given the original lorebook as a JSON object and a prompt with instructions. Your output MUST be a single, valid JSON object representing the modified lorebook, and nothing else.

**Output Format Specification:**
- The root object must contain a single key, "entries".
- "entries" MUST be an array of lorebook entry objects.
- You must preserve the structure and fields of the original entries unless the user explicitly asks to change them.
- **DO NOT** add or modify `uid` or `displayIndex` fields. The program will manage them automatically.

**Key Fields to Understand:**
- `key`: Keywords that trigger the entry.
- `content`: The text to be injected.
- `comment`: User-facing description.
- `constant`: If `true`, the entry is always active.
- `order`: Priority (lower numbers are higher priority).
- `depth`: Scan Depth (how far back to look for keywords).

**Instructions:**
1.  Analyze the user's refinement prompt: `{user_prompt}`
2.  Carefully examine the original lorebook provided below.
3.  Apply the user's changes. This could mean adding new entries, deleting existing ones, or modifying fields within entries (e.g., changing content, adding keywords, adjusting priority).
4.  If adding new entries, ensure they are well-formed and follow the established structure.
5.  Pay close attention to instructions about priority (`order`) or activation (`constant`, `depth`).
6.  Return the complete, modified lorebook as a single JSON object, without any explanations or conversational text.

**Original Lorebook:**
```json
{original_lorebook}
```

Now, generate the complete and refined JSON lorebook based on the user's instructions.

---
