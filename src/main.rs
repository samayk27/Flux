use std::fs;

fn main() {
    let text = fs::read_to_string("corpus.txt").expect("Failed to read file");
    println!("File content:\n{}", text);
}
