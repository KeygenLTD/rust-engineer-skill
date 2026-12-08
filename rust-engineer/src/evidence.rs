//! Gerçek test özetlerini değerlendirir; boş başarıyı kanıt saymaz.
//! Bağımlılık: Rust standart kütüphanesi.
//! Özel denetçiler açık PASS <açıklama> satırı üretmelidir.

pub fn passed(output: &str) -> bool {
    let mut positive = false;
    for line in output.lines().map(str::trim) {
        if line.starts_with("FAIL ") || line.starts_with("test result: FAILED.") {
            return false;
        }
        if let Some(rest) = line.strip_prefix("test result: ok. ") {
            if let Some((count, _)) = rest.split_once(" passed;") {
                positive |= count.parse::<usize>().is_ok_and(|n| n > 0);
            }
        } else if line.strip_prefix("PASS ").is_some_and(|s| !s.trim().is_empty()) {
            positive = true;
        }
    }
    positive
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_empty_zero_and_mixed_failures() {
        assert!(!passed(""));
        assert!(!passed("test result: ok. 0 passed; 0 failed; 5 ignored"));
        assert!(!passed("PASS assertion\nFAIL counterexample"));
        assert!(!passed("test result: ok. 2 passed; 0 failed\ntest result: FAILED. 1 passed; 1 failed"));
        assert!(passed("test result: ok. 2 passed; 0 failed; 0 ignored"));
        assert!(passed("PASS exhaustive property evaluated"));
    }
}
