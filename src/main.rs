use rig::{
    client::{CompletionClient, ProviderClient},
    providers::gemini::{self},
    completion::{Prompt},
};

use std::process::Command;
use rig_derive::rig_tool;
use thiserror::Error;

#[derive(Error, Debug)]
#[error("{0}")]
struct ToolError(String);

#[rig_tool(
    description = "Executes Python code to solve a task",
    params(
        code = "The complete python script to be executed",
    ),
    required(code)
)]
fn execute_python(code: String) -> Result<String, ToolError> {
    println!("\n🚀 Gemini is deploying the following code:\n---\n{}\n---", code);
    
    // Execute the generated Python code
    let output = Command::new("python3")
        .arg("-c")
        .arg(code)
        .output()
        .map_err(|e| ToolError(e.to_string()))?;

    if output.status.success() {
        Ok(format!("Execution Successful:\n{}", String::from_utf8_lossy(&output.stdout)))
    } else {
        Err(ToolError(format!("Execution Failed:\n{}", String::from_utf8_lossy(&output.stderr))))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gemini_client = gemini::Client::from_env(); //GOOGLE_API_KEY env variable

    let agent = gemini_client.agent("gemini-2.5-flash")
        .preamble("You are a DevOps AI. Your goal is to solve problems by writing and executing Python scripts.")
        .tool(ExecutePython)
        .build();

    // let prompt = "Calculate the 15th Fibonacci number using a script.";
    // let prompt = "Get the weather forecast for London for tomorrow";
    let prompt = "Calculate how much disk space is available on the file system";
    // let prompt = "Calculate 5 * 3";
    // let prompt = "Write a python code that uses http libraries to search the word Dulwich College in Wikipedia and summarise your findings";
    
    println!("User: {}", prompt);
    let response = agent.prompt(prompt).await?;
    println!("\nGemini's Response: {}", response);

    Ok(())
}
