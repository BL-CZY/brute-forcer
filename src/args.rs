use clap::Parser;
use hyper::Method;
use reqwest::Client;
use std::{collections::HashMap, path::PathBuf};

use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct TrialRequest {
    #[serde(rename(serialize = "method"))]
    pub method: String,
    pub url: String,
    pub headers: HashMap<String, String>,
    pub body: String,
}

impl TrialRequest {
    pub async fn do_request(&self, id: usize, size: u16) {
        let client = Client::new();
        let mut message: String = "".into();
        let width = size as usize;

        // Header
        message.push_str(&format!(
            "{}
",
            "=".repeat(width)
        ));
        message.push_str(&format!(
            "Trial #{} - {} {}
",
            id,
            self.method.to_uppercase(),
            self.url
        ));
        message.push_str(&format!(
            "{}
",
            "=".repeat(width)
        ));

        let method = match self.method.to_lowercase().trim() {
            "get" => Method::GET,
            "post" => Method::POST,
            "put" => Method::PUT,
            "patch" => Method::PATCH,
            "delete" => Method::DELETE,
            _ => {
                message.push_str(&format!(
                    "❌ Error: Unrecognized method: {}
",
                    self.method
                ));
                print!("{}", message);
                return;
            }
        };

        let mut builder = client.request(method, &self.url);
        for (key, val) in self.headers.iter() {
            builder = builder.header(key, val);
        }
        builder = builder.body(self.body.clone());

        let request = match builder.build() {
            Ok(req) => req,
            Err(e) => {
                message.push_str(&format!(
                    "❌ Failed to build request: {}
",
                    e
                ));
                print!("{}", message);
                return;
            }
        };

        message.push_str(
            "🚀 Sending request...
",
        );

        match client.execute(request).await {
            Ok(response) => {
                let status = response.status();
                let status_symbol = if status.is_success() { "✅" } else { "⚠️" };

                message.push_str(&format!(
                    "{} Status: {} {}
",
                    status_symbol,
                    status.as_u16(),
                    status.canonical_reason().unwrap_or("")
                ));

                if let Some(content_length) = response.content_length() {
                    message.push_str(&format!(
                        "📦 Content-Length: {} bytes
",
                        content_length
                    ));
                }
            }
            Err(e) => {
                message.push_str(&format!(
                    "❌ Request failed: {}
",
                    e
                ));
            }
        }

        message.push_str(&format!(
            "{}

",
            "-".repeat(width)
        ));
        print!("{}", message);
    }
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum Mode {
    Single,
    Pair,
    Combo,
}

#[derive(Parser, Debug)]
#[command(name = "shiny brute-force thingy")]
#[command(about = "it uses rust", long_about = None)]
pub struct Args {
    #[arg(short, long)]
    pub file: PathBuf,

    #[arg(short, long, num_args = 1, required = true)]
    pub word_lists: Vec<PathBuf>,

    #[arg(short, long, value_enum)]
    pub mode: Mode,

    #[arg(long, default_value = "¥¥")]
    pub wildcard: String,

    #[arg(short, long, default_value = "5")]
    pub batch_size: usize,
}
