use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Running chat-api");

    let request_body = json!({
      "model": "qwen3:4b",
      "messages": [
        {
          "role": "user",
          "content": "Say hello in one short sentence"
        }
      ]
    });

    println!("{}", serde_json::to_string_pretty(&request_body)?);

    Ok(())
}
