# Star Plume Sparker

An AI-driven interactive character card & world book generator for SillyTavern, powered by Google Gemini.

This command-line tool helps you rapidly create and refine content for SillyTavern by leveraging the power of the Gemini CLI. You can generate rich, detailed character cards and lorebooks from simple prompts, link them together for contextual consistency, and iteratively polish them until they are perfect.

## Features

- **Create Character Cards**: Generate complete SillyTavern character cards from a single idea.
- **Create Lorebooks**: Generate extensive world information and background stories.
- **Context-Aware Generation**: Use an existing lorebook to guide the creation of a new character, ensuring consistency.
- **Iterative Refinement**: Polish and modify existing character cards and lorebooks with natural language prompts.
- **Interactive & Safe**: Provides interactive confirmation before overwriting files and allows saving to new files.
- **User-Friendly CLI**: Features loading spinners and colored output for a pleasant user experience.

## Installation

### Prerequisites

1.  **Rust**: You need to have the Rust programming language toolchain installed. If you don't have it, you can install it from [rust-lang.org](https://www.rust-lang.org/).
2.  **Gemini CLI**: This tool depends on the Google Gemini CLI. Follow the official instructions to install and authenticate it. You can find the guide here: [Google AI for Developers - Gemini CLI](https://ai.google.dev/docs/gemini_cli).

### Building the Project

1.  Clone this repository:
    ```bash
    git clone <repository_url>
    ```
2.  Navigate to the project directory:
    ```bash
    cd star_plume_sparker
    ```
3.  Build the project in release mode for optimal performance:
    ```bash
    cargo build --release
    ```
    The executable will be located at `target/release/star_plume_sparker`. You can copy this file to a location in your system's PATH to use it globally.

## Usage

The tool has three main commands: `character`, `lorebook`, and `refine`.

### 1. Create a Character Card

Use the `character` command to create a new character card.

```bash
star_plume_sparker character --prompt "A shy elven mage who loves books"
```

**With Lorebook Context:**

To create a character that is consistent with a specific world, use the `--lorebook` (`-l`) flag.

```bash
star_plume_sparker character --prompt "The grumpy dwarven blacksmith" --lorebook ./my_fantasy_world.yml
```

### 2. Create a Lorebook

Use the `lorebook` command to create a new world book from a simple prompt.

```bash
star_plume_sparker lorebook --prompt "A high-fantasy world ruled by ancient dragons"
```

**From an Existing Story:**

Alternatively, you can generate a lorebook by automatically extracting key elements from an existing text file (e.g., a story, a chapter, a setting description). Use the `--story` (`-s`) flag.

```bash
star_plume_sparker lorebook --story ./my_story_chapter_1.txt
```

### 3. Refine Existing Content

Use the `refine` subcommand to modify an existing character card or lorebook.

**Refine a Character Card:**

This will ask for confirmation before overwriting the original file.

```bash
star_plume_sparker refine character --file ./elf_mage.yml --prompt "Make her more outgoing and give her a pet cat"
```

To save the refined version to a new file without confirmation, use the `--output` (`-o`) flag.

```bash
star_plume_sparker refine character --file ./elf_mage.yml --prompt "Change her hair color to silver" --output ./elf_mage_v2.yml
```

**Refine a Lorebook:**

The same logic applies to refining a lorebook.

```bash
star_plume_sparker refine lorebook --file ./my_fantasy_world.yml --prompt "Add a new kingdom of underwater elves"
```

### 4. Pack a Character Card into a PNG

This command packs a character card YAML, a base image, and an optional lorebook YAML into a single, shareable PNG character card.

```bash
star_plume_sparker pack \
    --character ./elf_mage.yml \
    --image ./elf_mage_avatar.png \
    --lorebook ./my_fantasy_world.yml \
    --output ./elf_mage_packed.png
```
