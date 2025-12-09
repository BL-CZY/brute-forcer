use clap::Parser;

use crate::args::TrialRequest;
use terminal_size::{Height, Width, terminal_size};

pub mod args;

#[tokio::main]
async fn main() {
    let args = args::Args::parse();
    let file = std::fs::read_to_string(&args.file)
        .unwrap_or_else(|e| panic!("Failed to read the request file: {e}"));
    let size = terminal_size();
    let width = if let Some((Width(w), Height(h))) = size {
        println!("Your terminal is {} cols wide and {} lines tall", w, h);
        w
    } else {
        println!("Unable to get terminal size");
        48
    };

    match args.mode {
        args::Mode::Single => {
            let word_list = std::fs::read_to_string(args.word_lists.get(0).unwrap_or_else(|| {
                panic!("At least one word list is required");
            }))
            .unwrap_or_else(|e| panic!("Failed to read word list: {e}"));

            let words: Vec<&str> = word_list
                .trim()
                .split("\n")
                .filter(|w| !w.is_empty())
                .collect();

            process_batch(&file, &words, &args.wildcard, args.batch_size, width).await;
        }
        args::Mode::Pair => {
            if args.word_lists.len()
                != file
                    .as_bytes()
                    .windows(2)
                    .filter(|&w| w == args.wildcard.as_bytes())
                    .count()
            {
                panic!("Pair mode requires equal number of word lists and wildcards");
            }

            let mut word_lists = Vec::new();
            for path in &args.word_lists {
                let content = std::fs::read_to_string(path)
                    .unwrap_or_else(|e| panic!("Failed to read word list: {e}"));
                let words: Vec<String> = content
                    .trim()
                    .split("\n")
                    .filter(|w| !w.is_empty())
                    .map(|s| s.to_string())
                    .collect();
                word_lists.push(words);
            }

            let max_len = word_lists.iter().map(|l| l.len()).max().unwrap_or(0);
            let mut pairs = Vec::new();

            for i in 0..max_len {
                let mut replacements = Vec::new();
                for list in word_lists.iter() {
                    replacements.push((
                        args.wildcard.clone(),
                        list.get(i % list.len()).unwrap().clone(),
                    ));
                }
                pairs.push(replacements);
            }

            process_batch_pairs(&file, &pairs, args.batch_size, width).await;
        }
        args::Mode::Combo => {
            let mut word_lists = Vec::new();
            for path in &args.word_lists {
                let content = std::fs::read_to_string(path)
                    .unwrap_or_else(|e| panic!("Failed to read word list: {e}"));
                let words: Vec<String> = content
                    .trim()
                    .split("\n")
                    .filter(|w| !w.is_empty())
                    .map(|s| s.to_string())
                    .collect();
                word_lists.push(words);
            }

            let combos = generate_combinations(&word_lists, &args.wildcard);
            process_batch_pairs(&file, &combos, args.batch_size, width).await;
        }
    }
}

async fn process_batch(file: &str, words: &[&str], wildcard: &str, batch_size: usize, width: u16) {
    for chunk in words.chunks(batch_size) {
        let mut handles = Vec::new();

        for (idx, word) in chunk.iter().enumerate() {
            let file_populated = file.replace(wildcard, word);
            let id = idx;

            let handle = tokio::spawn(async move {
                let request: TrialRequest = toml::from_str(&file_populated)
                    .unwrap_or_else(|e| panic!("Failed to parse request: {e}"));
                request.do_request(id, width).await;
            });

            handles.push(handle);
        }

        for handle in handles {
            let _ = handle.await;
        }
    }
}

async fn process_batch_pairs(
    file: &str,
    pairs: &[Vec<(String, String)>],
    batch_size: usize,
    width: u16,
) {
    for chunk in pairs.chunks(batch_size) {
        let mut handles = Vec::new();

        for (idx, replacements) in chunk.iter().enumerate() {
            let mut file_populated = file.to_string();
            for (wildcard, word) in replacements {
                file_populated = file_populated.replace(wildcard, word);
            }
            let id = idx;

            let handle = tokio::spawn(async move {
                let request: TrialRequest = toml::from_str(&file_populated)
                    .unwrap_or_else(|e| panic!("Failed to parse request: {e}"));
                request.do_request(id, width).await;
            });

            handles.push(handle);
        }

        for handle in handles {
            let _ = handle.await;
        }
    }
}

fn generate_combinations(
    word_lists: &[Vec<String>],
    wildcard: &String,
) -> Vec<Vec<(String, String)>> {
    if word_lists.is_empty() {
        return vec![vec![]];
    }

    let mut combos = Vec::new();
    generate_combos_helper(word_lists, wildcard, 0, Vec::new(), &mut combos);
    combos
}

fn generate_combos_helper(
    word_lists: &[Vec<String>],
    wildcards: &String,
    depth: usize,
    current: Vec<(String, String)>,
    result: &mut Vec<Vec<(String, String)>>,
) {
    if depth == word_lists.len() {
        result.push(current);
        return;
    }

    for word in &word_lists[depth] {
        let mut next = current.clone();
        next.push((wildcards.clone(), word.clone()));
        generate_combos_helper(word_lists, wildcards, depth + 1, next, result);
    }
}
