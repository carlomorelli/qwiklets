pub struct Config {
    pub num: usize,
    pub file_path: String,
    pub is_head: bool,
}

pub fn head(num: usize, contents: &str) -> Vec<&str> {
    contents
        .lines()
        .take(num)
        .collect()
}

pub fn tail(num: usize, contents: &str) -> Vec<&str> {
    let total = contents.lines().count();
    contents
        .lines()
        .skip(total.saturating_sub(num))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::libheadtail::*;

    const CONTENTS: &str = "\
Rust:
safe, fast, productive.
Pick three.";

    #[test]
    fn head_1_returns_1_line() {
        let lines = head(1, CONTENTS);
        assert_eq!(vec!["Rust:"], lines);
    }

    #[test]
    fn head_5_lines_returns_3_lines() {
        let lines = head(5, CONTENTS);
        assert_eq!(vec!["Rust:", "safe, fast, productive.", "Pick three."], lines);
    }

    #[test]
    fn tail_1_returns_1_line() {
        let lines = tail(1, CONTENTS);
        assert_eq!(vec!["Pick three."], lines);
    }

    #[test]
    fn tail_5_lines_returns_3_lines() {
        let lines = tail(5, CONTENTS);
        assert_eq!(vec!["Rust:", "safe, fast, productive.", "Pick three."], lines);
    }


}