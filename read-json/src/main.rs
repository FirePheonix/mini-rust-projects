use serde::{Deserialize,Serialize};

#[derive(Serialize, Deserialize)]
struct Paragraph {
    name: String
}

#[derive(Serialize, Deserialize)]
struct Article{
    article: String,
    author: String,
    paragraph: Vec<Paragraph>
}

fn main() {
    let data = r#"
    {
        "article": "Understanding Rust",
        "author": "Shubham",
        "paragraph": [
            { "name": "Introduction to Rust" },
            { "name": "Ownership and Borrowing" },
            { "name": "Concurrency in Rust" }
        ]
    }"#;

    let parsed: Article = read_json_typed(data);
    println!("\n\n The name fo the first paragraph is : {}", parsed.paragraph[0].name);
}

fn read_json_typed(raw_json: &str) -> Article {
    let parsed: Article = serde_json::from_str(raw_json).unwrap();
    parsed //or return parsed
}