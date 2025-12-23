use serde::{Serialize, Deserialize};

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

    let article = Article {
        article: String::from("how to work with JSON and rust"),
        author: String::from("Shubham"),
        paragraph: vec![
            Paragraph { name: String::from("Introduction to JSON") },
            Paragraph { name: String::from("Using Serde in Rust") },
            Paragraph { name: String::from("Advanced JSON Handling") },
        ],
    };

    let json = serde_json::to_string_pretty(&article).unwrap();
    println!("Serialized JSON:\n{}", json);
}