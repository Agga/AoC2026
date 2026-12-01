/// Every integer in `s`, with a `-` directly in front counting as a sign
/// unless it follows a digit (so `3-4` is 3 and 4, but `x=-4` is -4).
pub fn ints(s: &str) -> Vec<i64> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        let negative = bytes[i] == b'-'
            && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)
            && (i == 0 || !bytes[i - 1].is_ascii_digit());
        if negative {
            i += 1;
        }
        if bytes[i].is_ascii_digit() {
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            out.push(s[start..i].parse().unwrap());
        } else {
            i = start + 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_signed_integers() {
        assert_eq!(ints("p=0,4 v=3,-3"), vec![0, 4, 3, -3]);
        assert_eq!(ints("10-20 -5"), vec![10, 20, -5]);
        assert_eq!(ints("no numbers - here"), Vec::<i64>::new());
    }
}
