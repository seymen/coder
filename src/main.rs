use rig::{
    client::{CompletionClient, ProviderClient},
    providers::gemini::{self},
    completion::{Prompt},
};

use std::process::Command;
use rig_derive::rig_tool;
use thiserror::Error;
use std::fs;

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

#[rig_tool(
    description = "Executes the given shell command",
    params(
        command = "The shell command to execute",
    ),
    required(command)
)]
fn execute_shell(command: String) -> Result<String, ToolError> {
    println!("\n🚀 Gemini is executing the following shell command:\n---\n{}\n---", command);
    
    let output = Command::new("bash")
        .arg("-c")
        .arg(command)
        .output()
        .map_err(|e| ToolError(e.to_string()))?;

    if output.status.success() {
        Ok(format!("Execution Successful:\n{}", String::from_utf8_lossy(&output.stdout)))
    } else {
        Err(ToolError(format!("Execution Failed:\n{}", String::from_utf8_lossy(&output.stderr))))
    }
}

#[rig_tool(
    description = "Saves a string content as a file to the filesystem",
    params(
        filename = "The name of the file to save",
        content = "The string contents to write to the file",
    ),
    required(filename, content)
)]
fn save_to_file(filename: String, content: String) -> Result<String, ToolError> {
    println!("Creating file {}", filename);

    fs::write(filename, content)
        .map_err(|e| ToolError(e.to_string()))?;

    Ok(String::from("file saved"))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gemini_client = gemini::Client::from_env(); //GOOGLE_API_KEY env variable

    let _coding_agent = gemini_client.agent("gemini-2.5-flash")
        .preamble("
            You are an python coder AI.
            Your goal is to solve problems by writing and executing Python scripts.
            Your responses will only contain python code and nothing else.")
        .tool(ExecutePython)
        .build();

    // let prompt = "Calculate the 15th Fibonacci number using a script.";
    // let prompt = "Get the weather forecast for London for tomorrow";
    // let prompt = "Calculate how much disk space is available on the file system";
    // let prompt = "Calculate 5 * 3";
    // let prompt = "Write a python code that uses http libraries to search the word Dulwich College in Wikipedia and summarise your findings";
    // let prompt = "Generate code for a Python agent using the google-adk library";
    let _prompt = "
        Act as an expert Python developer specialized in the Google Agent Development Kit (ADK) framework.
        Write a clean, modular script that defines an AI agent named 'SentimentAnalyst'.
        Requirements:
            Framework: Use google-adk.
            Model: Use gemini-2.5-flash.
            Logic: The agent should be configured with a system instruction to analyze the sentiment
            of customer messages (Positive, Negative, or Neutral) and provide a brief justification.
            Structure: 
                Define the agent using the Agent class.
                Include a main block that uses a Runner to execute a sample session where the user 
                provides a message like: 'I am so frustrated that my order hasn't arrived yet!'
            Output: Ensure the code includes necessary imports from google.adk.agents and google.adk.runners.";
    
    // println!("User: {}", prompt);
    // let response = coding_agent.prompt(prompt).await?;
    // println!("\nGemini's Response: {}", response);
    
    let shell_agent = gemini_client.agent("gemini-2.5-flash")
        .preamble("
            You are a software engineer agent.
            Your goal is to solve problems writing code and interact with Google Cloud.
        ")
        .tool(ExecuteShell)
        .tool(SaveToFile)
        .default_max_turns(10)
        .build();

    let prompt = "
        Role: You are a Senior Full-Stack Engineer and Cloud Architect.

        Task: Create a complete end-to-end 'Hello World' microservice ecosystem.

        Project Requirements:

        Backend: Create a simple Node.js web service using Express
                 and save the code and the package.json on the local file system in a folder called node
                 It should have one GET endpoint at / that returns a JSON object: 
                 {'message': 'Hello from Google Cloud Run!', 'timestamp': '...'}.

        Infrastructure: 
            Produce and then execute a gcloud command to deploy this service to Google Cloud Run
            * Don't allow unauthenticated access
            * Use the deploy from source method without creating an image
            * The region will be europe-west1
            * Project ID will be cityscape-483516


        Client: Create a Python script using the requests library
                and save the script on the local file system in a folder called py
                This script will make an HTTP GET call to 127.0.0.1 on port 8080
                and print the formatted JSON response.
    ";

    //
    //     Output Format:
    //         Group the files clearly (e.g., server.js, package.json, Dockerfile, deploy.sh, client.py).
    //         Include brief comments in the code explaining what each section does.
    //         Ensure the gcloud commands use placeholders like [PROJECT_ID] and [REGION].
    // ";

    let response = shell_agent.prompt(prompt).await?;
    println!("\nGemini's Response: {}", response);

    Ok(())
}
