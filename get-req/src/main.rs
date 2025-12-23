// Import the error_chain macro for simplified error handling
use error_chain::error_chain;
// Import Read trait to use read_to_string method on Response
use std::io::Read;

// Define custom error types that can handle both IO and HTTP errors
error_chain!{
    foreign_links {
        IO(std::io::Error);           // Handle standard IO errors
        HttpRequest(reqwest::Error);  // Handle HTTP request errors
    }
}

fn main() -> Result<()> {
   // Make a blocking GET request to the URL and unwrap the Result
   // The ? operator propagates any error up the call stack
   let mut res = reqwest::blocking::get("http://httpbin.org/get")?;
   
   // Create an empty string to store the response body
   let mut body = String::new();
   
   // Read the entire response body into the string
   res.read_to_string(&mut body)?;

   // Print the HTTP status code
   println!("Status: {}", res.status());
   
   // Print the response headers in a pretty format
   println!("Headers: \n{:#?}", res.headers());
   
   // Print the response body
   println!("Body: {}", body);
   
   // Return Ok to indicate successful execution
   Ok(())
}