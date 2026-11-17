pub struct Config {
    pub file_path: String,
}

pub fn word_count(contents: &str) -> usize {
    contents
        .lines()
        .flat_map(|line| line.split_whitespace())
        .count()
}
#[cfg(test)]
mod tests {
    use crate::libwc::word_count;

    #[test]
    fn word_count_with_text() {
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";

        assert_eq!(6, word_count(contents));
    }

     #[test]
    fn word_count_empty_string() {
        let contents = "";

        assert_eq!(0, word_count(contents));
    }
}