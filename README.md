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

The tool has two main commands: `character` and `lorebook`.

### 1. Character Cards

Use the `character` command to create a new character card or refine an existing one.

**Create a New Character Card:**

Provide a `--prompt` (`-p`) to generate a card from scratch.

```bash
star_plume_sparker character --prompt "A shy elven mage who loves books"
```

To create a character that is consistent with a specific world, add the `--lorebook` (`-l`) flag.

```bash
star_plume_sparker character --prompt "The grumpy dwarven blacksmith" --lorebook ./my_fantasy_world.json
```

**Refine an Existing Character Card:**

To refine an existing card, provide the original file path using the `--base` (`-b`) flag, along with a `--prompt` (`-p`) containing your instructions. To ensure the refinement is consistent with your world's lore, you can also provide a `--lorebook` (`-l`).

```bash
star_plume_sparker character \\
    --base ./elf_mage.json \\
    --prompt "Teach her a new fire spell" \\
    --lorebook ./my_fantasy_world.json
```

This will ask for confirmation before overwriting the original file. 
- To skip this confirmation, add the `--force` (`-f`) flag.
- To save the refined version to a new file, use the `--output` (`-o`) flag.

```bash
star_plume_sparker character --base ./elf_mage.json --prompt "Change her hair color to silver" --output ./elf_mage_v2.json
```

### 2. Lorebooks

The same logic applies to creating and refining lorebooks.

**Create a New Lorebook:**

- From a prompt:
  ```bash
  star_plume_sparker lorebook --prompt "A high-fantasy world ruled by ancient dragons"
  ```
- From a story file:
  ```bash
  star_plume_sparker lorebook --story ./my_story_chapter_1.txt
  ```

**Refine an Existing Lorebook:**

Use the `--base` (`-b`) flag to specify the lorebook to refine.

```bash
star_plume_sparker lorebook --base ./my_fantasy_world.json --prompt "Add a new kingdom of underwater elves"
```
