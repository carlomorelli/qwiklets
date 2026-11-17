use std::cmp::Ordering;

struct Node<T> {
    char: char,
    value: Option<T>,
    left: Option<Box<Node<T>>>,
    mid: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

impl <T> Node<T> {
    fn new(char: char) -> Self {
        Self { char, value: None, left: None, mid: None, right: None }
    }
}

struct Trie<T> {
    root: Option<Box<Node<T>>>,
    size: usize,
}

impl <T> Trie<T> {

    fn new() -> Self {
        Self { root: None, size: 0 }
    }

    fn size(&self) -> usize {
        self.size
    }

    fn put(&mut self, key: &str, value: T) {
        let node = self.root.take();
        let key_chars: Vec<char> = key.chars().collect();
        self.root = Self::put_node(node, key_chars, Some(value), 0, &mut self.size);
    }

    fn remove(&mut self, key: &str) {
        let node = self.root.take();
        let key_chars: Vec<char> = key.chars().collect();
        self.root = Self::put_node(node, key_chars, None, 0, &mut self.size);
    }




    /*
    Associate internal methods
    */

    fn put_node(node: Option<Box<Node<T>>>, key_chars: Vec<char>, value: Option<T>, index: usize, size: &mut usize) -> Option<Box<Node<T>>> {
        // Get the index-th char from key string, or return immediately the input node optional
        let c = key_chars[index];
        // Unwrap the node optional if present, or create a new node with the decoded char
        let mut boxed = node.unwrap_or_else(|| Box::new(Node::new(c)));
        match c.cmp(&boxed.char) {
            Ordering::Less => {
                boxed.left = Self::put_node(boxed.left, key_chars, value, index, size);
            }
            Ordering::Greater => {
                boxed.right = Self::put_node(boxed.right, key_chars, value, index, size);
            }
            Ordering::Equal => {
                // Not the last char of the key: we should advance in the middle sub-trie
                if index < key_chars.len() - 1 {
                    boxed.mid = Self::put_node(boxed.mid, key_chars, value, index + 1, size);
                } else {
                    let had_value = boxed.value.is_some();
                    let inserting_value = value.is_some();
                    if inserting_value && !had_value {
                        *size += 1;
                    } else if !inserting_value && had_value {
                        *size -= 1;
                    }
                    boxed.value = value;
                }
            }
        }
        Some(boxed)
    }
}

#[cfg(test)]
mod dsa_tests {
    use super::*;

    #[test]
    fn can_add() {
        let mut trie = Trie::new();
        trie.put("foo", 44);
        trie.put("bar", 22);
        assert_eq!(trie.size(), 2);
    }

    #[test]
    fn can_remove() {
        let mut trie = Trie::new();
        trie.put("foo", 44);
        trie.remove("foo");
        assert_eq!(trie.size(), 0);
    }


    #[test]
    fn overwrite_does_not_change_size() {
        let mut trie = Trie::new();
        trie.put("foo", "a");
        trie.put("foo", "b");
        assert_eq!(trie.size(), 1);
    }

    #[test]
    fn deleting_missing_key_does_not_change_size() {
        let mut trie = Trie::new();
        trie.put("foo", "a");
        trie.remove("bar");
        assert_eq!(trie.size(), 1);
    }

    #[test]
    fn unicode_keys_work() {
        let mut trie = Trie::new();
        trie.put("éire", "a");
        assert_eq!(trie.size(), 1);
    }
}