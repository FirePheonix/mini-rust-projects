// Import tokio for async runtime
use tokio;
use std::time::Duration;
use error_chain::error_chain;

// Define custom error types using error_chain
// This allows us to handle multiple error types in a unified way
error_chain! {
    foreign_links {
        Reqwest(reqwest::Error);    // Handle HTTP request errors
        Tokio(tokio::task::JoinError); // Handle task join errors
    }
}

// The #[tokio::main] macro transforms the async main function
// into a synchronous main function that starts the tokio runtime
#[tokio::main]
async fn main() -> Result<()> {
    println!("Starting async operations...\n");
    
    // Example 1: Basic async function call
    let result = fetch_data().await;
    println!("Fetched data: {}\n", result);
    
    // Example 2: Running multiple async tasks concurrently
    println!("Running concurrent tasks...");
    let task1 = async_task("Task 1", 2);
    let task2 = async_task("Task 2", 1);
    let task3 = async_task("Task 3", 3);
    
    // tokio::join! runs all tasks concurrently and waits for all to complete
    let (r1, r2, r3) = tokio::join!(task1, task2, task3);
    println!("Results: {}, {}, {}\n", r1, r2, r3);
    
    // Example 3: Spawning background tasks
    println!("Spawning background tasks...");
    let handle1 = tokio::spawn(async {
        tokio::time::sleep(Duration::from_secs(1)).await;
        "Background task 1 completed"
    });
    
    let handle2 = tokio::spawn(async {
        tokio::time::sleep(Duration::from_secs(2)).await;
        "Background task 2 completed"
    });
    
    // Wait for spawned tasks to complete using .await on the JoinHandle
    // Using ? operator to propagate errors through error-chain
    let result1 = handle1.await?;
    let result2 = handle2.await?;
    println!("{}", result1);
    println!("{}\n", result2);
    
    // Example 4: Making an HTTP request (async operation)
    // Using ? operator to propagate errors - they're automatically converted to our Error type
    let text = fetch_from_api().await?;
    println!("API Response (first 200 chars):\n{}\n", &text[..200.min(text.len())]);
    
    println!("All async operations completed!");
    
    // Return Ok to indicate successful execution
    Ok(())
}

// An async function that simulates fetching data
// async keyword makes this function return a Future
async fn fetch_data() -> String {
    // Simulate async work by sleeping (non-blocking)
    tokio::time::sleep(Duration::from_secs(1)).await;
    "Data from async operation".to_string()
}

// An async function that takes parameters
// It demonstrates concurrent execution when called with tokio::join!
async fn async_task(name: &str, duration: u64) -> String {
    println!("{} started", name);
    
    // tokio::time::sleep is an async function that doesn't block the thread
    // The .await keyword suspends this function until the sleep completes
    tokio::time::sleep(Duration::from_secs(duration)).await;
    
    let result = format!("{} completed after {}s", name, duration);
    println!("{}", result);
    result
}

// Async function that makes an HTTP request
// Returns Result using error-chain's Result type
// This allows automatic conversion of reqwest::Error to our Error type
async fn fetch_from_api() -> Result<String> {
    println!("Making HTTP request...");
    
    // reqwest::get returns a Future that must be awaited
    let response = reqwest::get("https://httpbin.org/get").await?;
    
    // .text() also returns a Future that must be awaited
    let body = response.text().await?;
    
    Ok(body)
}
