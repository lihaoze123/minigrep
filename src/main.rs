use anyhow::ensure;
use colored::Colorize;
use std::{env, fs};
mod kmp;

fn color_matches(pattern: &str, text: &str, positions: &[usize]) -> String {
    if pattern.is_empty() || positions.is_empty() {
        return text.to_owned();
    }

    let mut res = String::new();
    let mut last = 0usize;
    let mut left = positions[0];
    let mut right = left + pattern.len();

    for &pos in &positions[1..] {
        if pos <= right {
            right = right.max(pos + pattern.len());
        } else {
            res.push_str(&text[last..left]);
            res.push_str(&text[left..right].red().to_string());
            last = right;
            left = pos;
            right = pos + pattern.len();
        }
    }

    res.push_str(&text[last..left]);
    res.push_str(&text[left..right].red().to_string());
    res.push_str(&text[right..]);
    res
}

fn main() -> Result<(), anyhow::Error> {
    colored::control::set_override(true);

    let args: Vec<_> = env::args().collect();
    ensure!(args.len() == 3, "参数大小不符");

    let pattern = args[1].to_owned();

    let file = args[2].to_owned();
    let text = fs::read_to_string(file)?;
    let lines: Vec<&str> = text.lines().collect();

    let pi = kmp::init(&pattern);
    for (i, x) in lines.iter().enumerate() {
        let positions = kmp::get_by_pi(&pattern, *x, &pi);
        if !positions.is_empty() {
            println!("{} line, {}", i, color_matches(&pattern, *x, &positions));
        }
    }

    Ok(())
}
