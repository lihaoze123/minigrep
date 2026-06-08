pub fn init(pattern: &str) -> Vec<usize> {
    let pattern = pattern.as_bytes();
    let n = pattern.len();
    let mut res: Vec<usize> = vec![0; n + 1];

    let mut j = 0usize;
    for i in 1..n {
        while j > 0 && pattern[j] != pattern[i] {
            j = res[j];
        }
        if pattern[j] == pattern[i] {
            j += 1;
        }
        res[i + 1] = j;
    }
    res
}

pub fn get_by_pi(pattern: &str, text: &str, pi: &[usize]) -> Vec<usize> {
    let pattern = pattern.as_bytes();
    let text = text.as_bytes();

    let n = pattern.len();
    let m = text.len();
    if n == 0 {
        return (0..=m).collect();
    }

    let mut j = 0usize;
    let mut res: Vec<usize> = Vec::new();
    for i in 0..m {
        while j > 0 && text[i] != pattern[j] {
            j = pi[j];
        }
        if text[i] == pattern[j] {
            j += 1;
        }
        if j == n {
            res.push(i + 1 - j);
            j = pi[j];
        }
    }
    res
}

pub fn get(pattern: &str, text: &str) -> Vec<usize> {
    let pi = init(pattern);
    get_by_pi(pattern, text, &pi)
}

pub fn contains_by_pi(pattern: &str, text: &str, pi: &[usize]) -> bool {
    let pattern = pattern.as_bytes();
    let text = text.as_bytes();

    let n = pattern.len();
    let m = text.len();
    if n == 0 {
        return true;
    }

    let mut j = 0usize;
    for i in 0..m {
        while j > 0 && text[i] != pattern[j] {
            j = pi[j];
        }
        if text[i] == pattern[j] {
            j += 1;
        }
        if j == n {
            return true;
        }
    }
    false
}

pub fn contains(pattern: &str, text: &str) -> bool {
    let pi = init(pattern);
    contains_by_pi(pattern, text, &pi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init() {
        assert_eq!(init("ababaca"), vec![0, 0, 0, 1, 2, 3, 0, 1]);
    }

    #[test]
    fn test_get() {
        assert_eq!(get("abc", "abc--xabc--abc"), vec![0, 6, 11]);
    }

    #[test]
    fn test_get_not_found() {
        assert_eq!(get("abc", "xxxxxxxx"), Vec::<usize>::new());
        assert_eq!(get("abcd", "abc"), Vec::<usize>::new());
    }

    #[test]
    fn test_single_char() {
        assert_eq!(get("#", "# heading #"), vec![0, 10]);
    }

    #[test]
    fn test_overlap() {
        assert_eq!(get("aa", "aaaa"), vec![0, 1, 2]);
        assert_eq!(get("aba", "ababa"), vec![0, 2]);
    }

    #[test]
    fn test_fallback() {
        assert_eq!(get("ababaca", "abababaca"), vec![2]);
    }

    #[test]
    fn test_empty_pattern() {
        assert_eq!(get("", "abc"), vec![0, 1, 2, 3]);
    }

    #[test]
    fn test_contains() {
        assert!(contains("abc", "xxabcxx"));
        assert!(!contains("abc", "xxxxxx"));

        let pi = init("abc");
        assert!(contains_by_pi("abc", "xxabcxx", &pi));
        assert!(!contains_by_pi("abc", "xxxxxx", &pi));
    }
}
