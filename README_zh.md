# Star Plume Sparker (星羽火花)

一个由 Google Gemini 驱动的，为 SillyTavern 设计的交互式 AI 角色卡 & 世界书生成器。

这款命令行工具能帮助您利用 Gemini CLI 的强大能力，为 SillyTavern 快速创建和完善内容。您可以通过简单的提示词，生成内容丰富、细节详尽的角色卡和世界书，将它们关联起来以确保设定的连贯性，并通过迭代式的对话不断打磨，直至完美。

## 功能特性

- **创建角色卡**: 从一个简单的想法，生成一张完整的 SillyTavern 角色卡。
- **创建世界书**: 生成包含广泛世界信息和背景故事的世界书。
- **上下文感知生成**: 在创建角色时，可以引用一本已存在的世界书作为背景参考，以确保设定的一致性。
- **迭代式打磨**: 使用自然语言指令，对已有的角色卡和世界书进行修改和完善。
- **交互式 & 安全操作**: 在覆盖文件前会进行交互式确认，也允许将结果保存为新文件。
- **用户友好的命令行界面**: 拥有加载动画和彩色输出，提供流畅的使用体验。

## 安装指南

### 前置要求

1.  **Rust**: 您需要安装 Rust 编程语言的工具链。如果尚未安装，可以访问 [rust-lang.org](https://www.rust-lang.org/) 进行安装。
2.  **Gemini CLI**: 本工具依赖 Google Gemini CLI。请遵循其官方指南进行安装和身份验证。您可以在这里找到相关文档：[Google AI for Developers - Gemini CLI](https://ai.google.dev/docs/gemini_cli)。

### 构建项目

1.  克隆本仓库：
    ```bash
    git clone <repository_url>
    ```
2.  进入项目目录：
    ```bash
    cd star_plume_sparker
    ```
3.  以发布模式构建项目以获得最佳性能：
    ```bash
    cargo build --release
    ```
    生成的可执行文件将位于 `target/release/star_plume_sparker`。您可以将此文件复制到您系统 PATH 环境变量下的任意目录，以便在全局方便地调用它。

## 使用方法

本工具主要有两个命令：`character` (角色) 和 `lorebook` (世界书)。

### 1. 角色卡

使用 `character` 命令来创建一张新的角色卡，或打磨一张已有的角色卡。

**创建新角色卡:**

通过 `--prompt` (`-p`) 参数提供一个想法，即可从零开始生成。

```bash
star_plume_sparker character --prompt "一个害羞的、喜欢读书的精灵法师"
```

如果想创建一个与特定世界观背景一致的角色，请添加 `--lorebook` (`-l`) 参数。

```bash
star_plume_sparker character --prompt "一个性格暴躁的矮人铁匠" --lorebook ./我的奇幻世界.json
```

**打磨已有角色卡:**

要打磨一张已有的角色卡，请使用 `--base` (`-b`) 参数指定原始文件路径，并用 `--prompt` (`-p`) 参数提供您的修改指令。为了确保打磨后的角色卡与您的世界观保持一致，您还可以同时提供 `--lorebook` (`-l`) 参数。

```bash
star_plume_sparker character \\
    --base ./精灵法师.json \\
    --prompt "教她一个新的火系法术" \\
    --lorebook ./我的奇幻世界.json
```

执行此命令后，程序会请求确认是否覆盖原文件。
- 如果想跳过确认，请添加 `--force` (`-f`) 标志。
- 如果想将修改后的版本保存为新文件，请使用 `--output` (`-o`) 参数。

```bash
star_plume_sparker character --base ./精灵法师.json --prompt "把她的发色改成银色" --output ./精灵法师_v2.json
```

### 2. 世界书

同样的逻辑也适用于创建和打磨世界书。

**创建新世界书:**

- 从提示词创建:
  ```bash
  star_plume_sparker lorebook --prompt "一个由远古巨龙统治的高魔奇幻世界"
  ```
- 从故事文本中提取:
  ```bash
  star_plume_sparker lorebook --story ./我的故事第一章.txt
  ```

**打磨已有世界书:**

使用 `--base` (`-b`) 参数来指定您想打磨的世界书。

```bash
star_plume_sparker lorebook --base ./我的奇幻世界.json --prompt "增加一个水下精灵王国"
```
