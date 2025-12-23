use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, self, Write};
use serde::{Deserialize, Serialize};
use std::env;
use reqwest;

// Structs for OpenAI API request/response
#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    max_tokens: u32,
}

#[derive(Serialize, Deserialize, Clone)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

// Make async main function using tokio
#[tokio::main]
async fn main() {
    // Load environment variables from .env file
    dotenv::dotenv().ok();

    // Get API keys from environment
    let api_key = env::var("OPENAI_API_KEY")
        .expect("OPENAI_API_KEY not set in .env");
    
    println!("Reading last 10 user queries from output.txt...");

    // Read the last 10 user queries from output.txt
    let file = File::open("output.txt").expect("Failed to open output.txt");
    let reader = BufReader::new(file);
    let mut user_queries = Vec::new();

    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        if line.starts_with("User:") {
            user_queries.push(line.replace("User: ", ""));
        }
    }

    // Keep only the last 10 queries
    let last_10_queries: Vec<String> = user_queries.into_iter().rev().take(10).collect();

    // Ask user for input
    println!("\nUser:");
    let mut user_input = String::new();
    io::stdin()
        .read_line(&mut user_input)
        .expect("Failed to read input");

    let user_input = user_input.trim().to_string();

    // Combine user input with the last 10 queries
    let mut context = last_10_queries;
    context.insert(0, user_input.clone()); // Add the current user input at the beginning
    let combined_context = context.join("\n");

    println!("Sending the following context to GPT:\n{}", combined_context);

    // Call OpenAI API with the combined context
    let gpt_response = match call_openai(&api_key, &combined_context).await {
        Ok(response) => response,
        Err(e) => {
            eprintln!("Error calling OpenAI API: {}", e);
            return;
        }
    };

    // Print GPT response
    println!("\nGPT:");
    println!("{}", gpt_response);

    // Append the conversation to output.txt
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("output.txt")
        .expect("Failed to open file");

    writeln!(file, "User: {}", user_input).expect("Failed to write user input");
    writeln!(file, "GPT: {}\n", gpt_response).expect("Failed to write GPT response");
}

// Function to call OpenAI API
async fn call_openai(api_key: &str, user_message: &str) -> Result<String, Box<dyn std::error::Error>> {
    // Build the request payload
    let request_body = ChatRequest {
        model: "gpt-3.5-turbo".to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: user_message.to_string(),
        }],
        max_tokens: 150,
    };
    
    // Create HTTP client
    let client = reqwest::Client::new();
    
    // Make POST request to OpenAI API
    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await?;
    
    // Check if request was successful
    if !response.status().is_success() {
        let error_text = response.text().await?;
        return Err(format!("API request failed: {}", error_text).into());
    }
    
    // Parse the response
    let chat_response: ChatResponse = response.json().await?;
    
    // Extract the message content
    let message = chat_response
        .choices
        .first()
        .ok_or("No response from API")?
        .message
        .content
        .clone();
    
    Ok(message)
}

