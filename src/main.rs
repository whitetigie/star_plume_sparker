mod error;
mod formats;

// std
use std::fs;
use std::io::BufReader;
use std::process::Command;
use std::time::Duration;

// Crates
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use clap::Parser;
use colored::Colorize;
use dialoguer::Confirm;
use indicatif::{ProgressBar, ProgressStyle};
use png::text_metadata::TEXtChunk;
use serde::{de::DeserializeOwned, Serialize};

// Internal
use error::AppError;
use formats::{CharacterCard, Lorebook};

/// AI-driven interactive character card & world book generator for SillyTavern
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Parser, Debug)]
enum Commands {
    /// Create a new character card
    Character {
        /// The basic prompt for generating the character
        #[arg(short, long)]
        prompt: String,
        /// Path to a lorebook file to provide context
        #[arg(short, long)]
        lorebook: Option<String>,
    },
    /// Create a new lorebook
    Lorebook {
        /// The basic prompt for generating the lorebook
        #[arg(short, long, conflicts_with = "story")]
        prompt: Option<String>,
        /// Path to a story file to extract a lorebook from
        #[arg(short, long, conflicts_with = "prompt")]
        story: Option<String>,
    },
    /// Refine an existing character card or lorebook
    #[command(subcommand)]
    Refine(RefineCommands),
    /// Pack a character card and optional lorebook into a PNG image
    Pack {
        /// Path to the character card YAML file
        #[arg(short, long)]
        character: String,
        /// Path to the base PNG image for the avatar
        #[arg(short, long)]
        image: String,
        /// Path to an optional lorebook YAML file to embed
        #[arg(short, long)]
        lorebook: Option<String>,
        /// Path for the final output PNG file
        #[arg(short, long)]
        output: String,
    },
}

#[derive(Parser, Debug)]
enum RefineCommands {
    /// Refine a character card
    Character {
        /// Path to the character card file to refine
        #[arg(short, long)]
        file: String,
        /// The prompt with instructions for refinement
        #[arg(short, long)]
        prompt: String,
        /// Path to save the new file. If not provided, will ask to overwrite the original file.
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Refine a lorebook
    Lorebook {
        /// Path to the lorebook file to refine
        #[arg(short, long)]
        file: String,
        /// The prompt with instructions for refinement
        #[arg(short, long)]
        prompt: String,
        /// Path to save the new file. If not provided, will ask to overwrite the original file.
        #[arg(short, long)]
        output: Option<String>,
    },
}

const PROMPT_TEMPLATES: &str = include_str!("../GEMINI.md");

fn get_prompt_template(title: &str) -> String {
    let mut content = String::new();
    let mut found = false;
    for line in PROMPT_TEMPLATES.lines() {
        if line.starts_with("## ") && line.trim_end() == format!("## {}", title).trim_end() {
            found = true;
            continue;
        }
        if found && line.starts_with("---") {
            break;
        }
        if found {
            content.push_str(line);
            content.push('\n');
        }
    }
    content
}


fn build_character_prompt(user_prompt: &str, lorebook_content: Option<String>) -> String {
    let context_prompt = if let Some(content) = lorebook_content {
        format!("\nPlease base the character on the following world information (lorebook):\n---\n{}\n---", content)
    } else {
        String::new()
    };

    get_prompt_template("Create Character Card")
        .replace("{user_prompt}", user_prompt)
        .replace("{lorebook_context}", &context_prompt)
}

fn build_lorebook_prompt(user_prompt: &str) -> String {
    get_prompt_template("Create Lorebook").replace("{user_prompt}", user_prompt)
}

fn build_lorebook_from_story_prompt(story_text: &str) -> String {
    get_prompt_template("Create Lorebook From Story").replace("{story_text}", story_text)
}

fn build_character_refinement_prompt(original_card: &str, user_prompt: &str) -> String {
    get_prompt_template("Refine Character Card")
        .replace("{original_card}", original_card)
        .replace("{user_prompt}", user_prompt)
}

fn build_lorebook_refinement_prompt(original_lorebook: &str, user_prompt: &str) -> String {
    get_prompt_template("Refine Lorebook")
        .replace("{original_lorebook}", original_lorebook)
        .replace("{user_prompt}", user_prompt)
}

fn handle_refinement<T, F>(
    file: &str,
    prompt: &str,
    output: &Option<String>,
    build_prompt_fn: F,
    type_name: &str,
) -> Result<(), AppError>
where
    T: DeserializeOwned + Serialize,
    F: Fn(&str, &str) -> String,
{
    println!("{}", format!("Refining {} {} with prompt: {}", type_name, file, prompt).cyan());

    let original_content = fs::read_to_string(file)?;
    let full_prompt = build_prompt_fn(&original_content, prompt);
    let result: T = handle_gemini_request(&full_prompt)?;

    let target_file = output.as_deref().unwrap_or(file);

    let should_write = if output.is_none() {
        Confirm::new()
            .with_prompt(format!("Do you want to overwrite '{}'?", file))
            .interact()
            .unwrap_or(false)
    } else {
        true
    };

    if should_write {
        write_yaml_file(&result, target_file)?;
        println!("{}", format!("{} successfully saved to {}", type_name, target_file).green());
    } else {
        println!("{}", "Refinement cancelled by user.".yellow());
    }
    Ok(())
}


fn handle_gemini_request<T>(full_prompt: &str) -> Result<T, AppError>
where
    T: DeserializeOwned,
{
    let spinner = ProgressBar::new_spinner();
    spinner.set_style(ProgressStyle::default_spinner()
        .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"])
        .template("{spinner:.yellow} {msg}")
        .unwrap());
    spinner.set_message("Calling Gemini API...");

    let task = std::thread::spawn({
        let full_prompt = full_prompt.to_string();
        move || {
            Command::new("gemini")
                .arg("prompt")
                .arg(&full_prompt)
                .output()
        }
    });

    while !task.is_finished() {
        spinner.tick();
        std::thread::sleep(Duration::from_millis(100));
    }
    spinner.finish_with_message("Done!");

    let output = task.join().unwrap()?;

    if output.status.success() {
        let result_str = String::from_utf8_lossy(&output.stdout);
        let parsed_result: T = serde_json::from_str(&result_str)?;
        Ok(parsed_result)
    } else {
        let error = String::from_utf8_lossy(&output.stderr);
        Err(AppError::Gemini(error.to_string()))
    }
}

fn write_yaml_file<T>(data: &T, path: &str) -> Result<(), AppError>
where
    T: Serialize,
{
    let yaml_output = serde_yaml::to_string(data)?;
    fs::write(path, yaml_output)?;
    Ok(())
}


fn run() -> Result<(), AppError> {
    let args = Args::parse();

    match &args.command {
        Commands::Character { prompt, lorebook } => handle_character_command(prompt, lorebook),
        Commands::Lorebook { prompt, story } => handle_lorebook_command(prompt, story),
        Commands::Refine(refine_command) => handle_refine_command(refine_command),
        Commands::Pack { character, image, lorebook, output } => handle_pack_command(character, image, lorebook, output),
    }
}

fn handle_character_command(prompt: &str, lorebook: &Option<String>) -> Result<(), AppError> {
    println!("{}", format!("Generating character card with prompt: {}", prompt).cyan());
    
    let lorebook_content = lorebook.as_ref().map(fs::read_to_string).transpose()?;

    if let Some(path) = lorebook {
        println!("{}", format!("Using lorebook for context: {}", path).yellow());
    }

    let full_prompt = build_character_prompt(prompt, lorebook_content);
    let card: CharacterCard = handle_gemini_request(&full_prompt)?;
    
    println!("{}", format!("Successfully parsed character card for: {}", card.name).green());
    let file_name = format!("{}.yml", card.name.to_lowercase().replace(" ", "_"));
    write_yaml_file(&card, &file_name)?;
    println!("{}", format!("Character card saved to {}", file_name).green());
    Ok(())
}

fn handle_lorebook_command(prompt: &Option<String>, story: &Option<String>) -> Result<(), AppError> {
    if let Some(prompt) = prompt {
        println!("{}", format!("Generating lorebook with prompt: {}", prompt).cyan());
        let full_prompt = build_lorebook_prompt(prompt);
        let lorebook: Lorebook = handle_gemini_request(&full_prompt)?;
        println!("{}", "Successfully parsed lorebook.".green());
        let file_name = format!("{}.yml", prompt.to_lowercase().replace(" ", "_"));
        write_yaml_file(&lorebook, &file_name)?;
        println!("{}", format!("Lorebook saved to {}", file_name).green());
    } else if let Some(story_file) = story {
        println!("{}", format!("Generating lorebook from story file: {}", story_file).cyan());
        let story_content = fs::read_to_string(story_file)?;
        let full_prompt = build_lorebook_from_story_prompt(&story_content);
        let lorebook: Lorebook = handle_gemini_request(&full_prompt)?;
        println!("{}", "Successfully parsed lorebook from story.".green());
        let file_name = format!("{}.yml", story_file.split('.').next().unwrap_or("lorebook"));
        write_yaml_file(&lorebook, &file_name)?;
        println!("{}", format!("Lorebook saved to {}", file_name).green());
    } else {
        return Err(AppError::UserInput("You must provide either a --prompt or a --story file for the lorebook command.".to_string()));
    }
    Ok(())
}

fn handle_pack_command(
    character_file: &str,
    image_file: &str,
    lorebook_file: &Option<String>,
    output_file: &str,
) -> Result<(), AppError> {
    println!("{}", format!("Packing character card {} into {}", character_file, output_file).cyan());

    // 1. Read and parse character card
    let char_yaml_str = fs::read_to_string(character_file)?;
    let mut char_json_value: serde_json::Value = serde_yaml::from_str(&char_yaml_str)?;

    // 2. Read and parse optional lorebook
    if let Some(lorebook_path) = lorebook_file {
        println!("{}", format!("Embedding lorebook: {}", lorebook_path).yellow());
        let lorebook_yaml_str = fs::read_to_string(lorebook_path)?;
        let lorebook_json_value: serde_json::Value = serde_yaml::from_str(&lorebook_yaml_str)?;
        
        if let Some(obj) = char_json_value.as_object_mut() {
            obj.insert("lorebook".to_string(), lorebook_json_value);
        }
    }

    // 3. Serialize final JSON and encode to base64
    let final_json_str = serde_json::to_string(&char_json_value)?;
    let base64_str = BASE64.encode(final_json_str.as_bytes());

    // 4. Read the image using png crate and write new PNG with metadata
    let file_in = fs::File::open(image_file)?;
    let decoder = png::Decoder::new(BufReader::new(file_in));
    let mut reader = decoder.read_info()?;
    let mut buf = vec![0; reader.info().raw_bytes()];
    let info = reader.next_frame(&mut buf)?;
    let bytes = &buf[..info.buffer_size()];

    let file_out = fs::File::create(output_file)?;
    let mut encoder = png::Encoder::new(file_out, info.width, info.height);
    encoder.set_color(info.color_type);
    encoder.set_depth(info.bit_depth);
    
    let mut writer = encoder.write_header()?;
    let text_chunk = TEXtChunk::new("chara", &base64_str);
    writer.write_text_chunk(&text_chunk)?;
    writer.write_image_data(bytes)?;
    
    println!("{}", format!("Successfully packed character card to {}", output_file).green());

    Ok(())
}


fn handle_refine_command(refine_command: &RefineCommands) -> Result<(), AppError> {
    match refine_command {
        RefineCommands::Character { file, prompt, output } => {
            handle_refinement::<CharacterCard, _>(file, prompt, output, build_character_refinement_prompt, "Character card")?;
        }
        RefineCommands::Lorebook { file, prompt, output } => {
            handle_refinement::<Lorebook, _>(file, prompt, output, build_lorebook_refinement_prompt, "Lorebook")?;
        }
    }
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{}", format!("Error: {}", err).red());
        std::process::exit(1);
    }
}
