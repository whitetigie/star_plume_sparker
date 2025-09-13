mod error;
mod formats;

// std
use std::env;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Duration;

// Crates
use clap::Parser;
use colored::Colorize;
use dialoguer::Confirm;
use indicatif::{ProgressBar, ProgressStyle};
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
    /// Create or refine a character card
    Character {
        /// The basic prompt for generating or refining the character
        #[arg(short, long)]
        prompt: String,
        /// Path to a lorebook file to provide context
        #[arg(short, long)]
        lorebook: Option<String>,
        /// Path to a base character card to refine (switches to refinement mode)
        #[arg(short, long)]
        base: Option<String>,
        /// Path to save the new file. If not provided, will ask to overwrite the base file.
        #[arg(short, long)]
        output: Option<String>,
        /// Force overwrite without confirmation (refinement mode only)
        #[arg(short, long)]
        force: bool,
    },
    /// Create or refine a lorebook
    Lorebook {
        /// The prompt for generating or refining the lorebook
        #[arg(short, long, conflicts_with = "story")]
        prompt: Option<String>,
        /// Path to a story file to create a lorebook from (creation only)
        #[arg(short, long, conflicts_with = "base")]
        story: Option<String>,
        /// Path to a base lorebook to refine (switches to refinement mode)
        #[arg(short, long, conflicts_with = "story")]
        base: Option<String>,
        /// Path to save the new file. If not provided, will ask to overwrite the base file.
        #[arg(short, long)]
        output: Option<String>,
        /// Force overwrite without confirmation (refinement mode only)
        #[arg(short, long)]
        force: bool,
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

fn build_lorebook_from_story_prompt(story_text: &str, user_prompt: Option<&str>) -> String {
    let prompt_instructions = if let Some(prompt) = user_prompt {
        format!("\nPlease follow these additional instructions carefully:\n---\n{}\n---", prompt)
    } else {
        String::new()
    };

    get_prompt_template("Create Lorebook From Story")
        .replace("{story_text}", story_text)
        .replace("{prompt_instructions}", &prompt_instructions)
}

fn build_character_refinement_prompt(original_card: &str, user_prompt: &str, lorebook_content: Option<String>) -> String {
    let context_prompt = if let Some(content) = lorebook_content {
        format!("\nPlease base the character refinement on the following world information (lorebook):\n---\n{}\n---", content)
    } else {
        String::new()
    };

    get_prompt_template("Refine Character Card")
        .replace("{original_card}", original_card)
        .replace("{user_prompt}", user_prompt)
        .replace("{lorebook_context}", &context_prompt)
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
    force: bool,
    build_prompt_fn: F,
    type_name: &str,
) -> Result<(), AppError>
where
    T: DeserializeOwned + Serialize + 'static,
    F: Fn(&str, &str) -> String,
{
    println!("{}", format!("Refining {} {} with prompt: {}", type_name, file, prompt).cyan());

    let original_content = fs::read_to_string(file)?;
    let full_prompt = build_prompt_fn(&original_content, prompt);
    let result: T = handle_gemini_request(&full_prompt)?;

    let target_file = output.as_deref().unwrap_or(file);

    let should_write = if output.is_some() || force {
        true
    } else {
        Confirm::new()
            .with_prompt(format!("Do you want to overwrite '{}'?", file))
            .interact()
            .unwrap_or(false)
    };

    if should_write {
        write_json_file(&result, target_file)?;
        println!("{}", format!("{} successfully saved to {}", type_name, target_file).green());
    } else {
        println!("{}", "Refinement cancelled by user.".yellow());
    }
    Ok(())
}


fn handle_gemini_request<T>(full_prompt: &str) -> Result<T, AppError>
where
    T: DeserializeOwned + 'static,
{
    let spinner = ProgressBar::new_spinner();
    spinner.set_style(ProgressStyle::default_spinner()
        .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"])
        .template("{spinner:.yellow} {msg}")
        .unwrap());
    spinner.set_message("Calling Gemini API...");

    let task = std::thread::spawn({
        let full_prompt = full_prompt.to_string();
        move || -> std::io::Result<_> {
            let mut command = if cfg!(target_os = "windows") {
                let mut cmd = Command::new("cmd");
                cmd.args(&["/C", "gemini", "text"]);
                cmd
            } else {
                let mut cmd = Command::new("gemini");
                cmd.arg("text");
                cmd
            };

            if let Ok(current_dir) = env::current_dir() {
                command.current_dir(current_dir);
            }

            let mut child = command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;

            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(full_prompt.as_bytes())?;
            }
            
            child.wait_with_output()
        }
    });

    while !task.is_finished() {
        spinner.tick();
        std::thread::sleep(Duration::from_millis(100));
    }
    spinner.finish_with_message("Done!");

    let output = task.join().unwrap()?;
    let stdout_str = String::from_utf8_lossy(&output.stdout);
    let stderr_str = String::from_utf8_lossy(&output.stderr);

    if !output.status.success() {
        let err_msg = format!("Gemini CLI exited with a non-zero status code. Stderr: {}", stderr_str);
        log_gemini_error(full_prompt, &stdout_str, &stderr_str, &err_msg);
        return Err(AppError::Gemini(err_msg));
    }

    if stdout_str.is_empty() {
        let err_msg = "Gemini CLI returned a success code but produced no output.";
        log_gemini_error(full_prompt, &stdout_str, &stderr_str, &err_msg);
        return Err(AppError::UserInput(err_msg.to_string()));
    }

    if let (Some(start), Some(end)) = (stdout_str.find('{'), stdout_str.rfind('}')) {
        let json_str = &stdout_str[start..=end];

        // This is a special handling case for Lorebook responses.
        // The AI generates an array of entries, but SillyTavern expects an object
        // with numeric string keys. We will manually transform the JSON before deserializing.
        if json_str.contains(r#""entries":"#) && std::any::TypeId::of::<T>() == std::any::TypeId::of::<Lorebook>() {
            let mut json_value: serde_json::Value = match serde_json::from_str(json_str) {
                Ok(v) => v,
                Err(e) => {
                    log_gemini_error(full_prompt, &stdout_str, &stderr_str, &e);
                    return Err(e.into());
                }
            };
            
            if let Some(entries_value) = json_value.get_mut("entries") {
                // Step 1: Extract all entries into a single, mutable vector, regardless of original format (array or object).
                let mut entries_vec: Vec<serde_json::Value> = if let Some(entries_array) = entries_value.as_array_mut() {
                    entries_array.drain(..).collect()
                } else if let Some(entries_obj) = entries_value.as_object_mut() {
                    let values = entries_obj.values_mut().map(serde_json::Value::take).collect();
                    entries_obj.clear();
                    values
                } else {
                    vec![]
                };

                if !entries_vec.is_empty() {
                    // Step 2: Sort the vector based on the 'order' field.
                    entries_vec.sort_by_key(|v| {
                        v.get("order")
                            .and_then(|order_val| order_val.as_i64())
                            .unwrap_or(100) // Default order from LorebookEntry
                    });

                    // Step 3: Rebuild the entries map with sorted data, injecting correct uid and displayIndex.
                    let new_entries_map: serde_json::Map<String, serde_json::Value> = entries_vec
                        .into_iter()
                        .enumerate()
                        .map(|(i, mut v)| {
                            if let Some(obj) = v.as_object_mut() {
                                obj.insert("uid".to_string(), serde_json::Value::from(i as u32));
                                obj.insert("displayIndex".to_string(), serde_json::Value::from(i as i32));
                            }
                            (i.to_string(), v)
                        })
                        .collect();
                    
                    // Step 4: Replace the old 'entries' with the new, sorted, and indexed map.
                    if let Some(obj) = json_value.as_object_mut() {
                        obj.insert("entries".to_string(), serde_json::Value::Object(new_entries_map));
                    }
                }
            }

            match serde_json::from_value(json_value) {
                Ok(parsed_result) => return Ok(parsed_result),
                Err(e) => {
                    log_gemini_error(full_prompt, &stdout_str, &stderr_str, &e);
                    return Err(e.into());
                }
            }
        }


        match serde_json::from_str(json_str) {
            Ok(parsed_result) => Ok(parsed_result),
            Err(e) => {
                log_gemini_error(full_prompt, &stdout_str, &stderr_str, &e);
                Err(e.into())
            }
        }
    } else {
        let msg = "Could not find a valid JSON object in Gemini's output.";
        log_gemini_error(full_prompt, &stdout_str, &stderr_str, &msg);
        Err(AppError::UserInput(msg.to_string()))
    }
}

fn log_gemini_error<E: std::fmt::Display>(prompt: &str, stdout: &str, stderr: &str, error: &E) {
    use std::io::Write;
    let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    let log_message = format!(
        "--- Log Entry: {} ---\n\n[PROMPT SENT TO GEMINI]:\n{}\n\n[RAW STDOUT FROM GEMINI]:\n{}\n\n[RAW STDERR FROM GEMINI]:\n{}\n\n[ERROR]:\n{}\n\n\n",
        timestamp, prompt, stdout, stderr, error
    );

    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("gemini_debug_log.txt")
        .expect("Failed to open or create log file.");

    file.write_all(log_message.as_bytes())
        .expect("Failed to write to log file.");
    
    println!("{}", "\nAn error occurred while parsing Gemini's output. A detailed log has been saved to gemini_debug_log.txt".red());
}


fn write_json_file<T>(data: &T, path: &str) -> Result<(), AppError>
where
    T: Serialize,
{
    let json_output = serde_json::to_string_pretty(data)?;
    fs::write(path, json_output)?;
    Ok(())
}


fn run() -> Result<(), AppError> {
    let args = Args::parse();

    match &args.command {
        Commands::Character { prompt, lorebook, base, output, force } => {
            if let Some(base_file) = base {
                // Refinement Mode
                let lorebook_content = lorebook.as_ref().map(fs::read_to_string).transpose()?;
                if let Some(path) = lorebook {
                    println!("{}", format!("Using lorebook for context: {}", path).yellow());
                }

                let build_prompt_closure = |original_card: &str, user_prompt: &str| {
                    build_character_refinement_prompt(original_card, user_prompt, lorebook_content.clone())
                };

                handle_refinement::<CharacterCard, _>(
                    base_file,
                    prompt,
                    output,
                    *force,
                    build_prompt_closure,
                    "Character card",
                )?;
            } else {
                // Creation Mode
                println!("{}", format!("Generating character card with prompt: {}", prompt).cyan());
                let lorebook_content = lorebook.as_ref().map(fs::read_to_string).transpose()?;
                if let Some(path) = lorebook {
                    println!("{}", format!("Using lorebook for context: {}", path).yellow());
                }

                let full_prompt = build_character_prompt(prompt, lorebook_content);
                let card: CharacterCard = handle_gemini_request(&full_prompt)?;
                
                println!("{}", format!("Successfully parsed character card for: {}", card.data.name).green());
                let file_name = format!("{}.json", card.data.name.to_lowercase().replace(" ", "_"));
                write_json_file(&card, &file_name)?;
                println!("{}", format!("Character card saved to {}", file_name).green());
            }
        }
        Commands::Lorebook { prompt, story, base, output, force } => {
            if let Some(base_file) = base {
                // Refinement Mode
                if let Some(p) = prompt {
                    handle_refinement::<Lorebook, _>(
                        base_file,
                        p,
                        output,
                        *force,
                        build_lorebook_refinement_prompt,
                        "Lorebook",
                    )?;
                } else {
                    return Err(AppError::UserInput("A --prompt with instructions is required for refinement.".to_string()));
                }
            } else {
                // Creation Mode
                if let Some(story_file) = story {
                    println!("{}", format!("Generating lorebook from story file: {}", story_file).cyan());
                    if let Some(p) = prompt {
                        println!("{}", format!("With additional instructions: {}", p).yellow());
                    }

                    let story_content = fs::read_to_string(story_file)?;
                    let full_prompt = build_lorebook_from_story_prompt(&story_content, prompt.as_deref());
                    let lorebook: Lorebook = handle_gemini_request(&full_prompt)?;
                    
                    println!("{}", "Successfully parsed lorebook from story.".green());
                    let file_name = format!("{}_lorebook.json", story_file.split('.').next().unwrap_or("lorebook"));
                    write_json_file(&lorebook, &file_name)?;
                    println!("{}", format!("Lorebook saved to {}", file_name).green());

                } else if let Some(p) = prompt {
                    println!("{}", format!("Generating lorebook with prompt: {}", p).cyan());
                    let full_prompt = build_lorebook_prompt(p);
                    let lorebook: Lorebook = handle_gemini_request(&full_prompt)?;
                    println!("{}", "Successfully parsed lorebook.".green());
                    let file_name = format!("{}.json", p.to_lowercase().replace(" ", "_"));
                    write_json_file(&lorebook, &file_name)?;
                    println!("{}", format!("Lorebook saved to {}", file_name).green());
                } else {
                    return Err(AppError::UserInput("For creation, you must provide either a --prompt or a --story file.".to_string()));
                }
            }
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
