//! The lines and words both Scala files are made of.

/// The UTF-8 byte order mark, which neither format has.
pub(crate) const BYTE_ORDER_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];

/// A line that is not a comment, and its number in the file, from 1.
#[derive(Clone, Copy)]
pub(crate) struct Line<'a> {
    pub(crate) number: usize,
    pub(crate) bytes: &'a [u8],
}

/// The lines of `input` that are not comments, without their endings.
pub(crate) fn lines(input: &[u8]) -> impl Iterator<Item = Line<'_>> {
    // The line feed that ends the last line starts no line of its own.
    let input = input.strip_suffix(b"\n").unwrap_or(input);
    (!input.is_empty())
        .then(|| input.split(|&byte| byte == b'\n'))
        .into_iter()
        .flatten()
        .zip(1..)
        .map(|(bytes, number)| Line {
            number,
            bytes: bytes.strip_suffix(b"\r").unwrap_or(bytes),
        })
        .filter(|line| !line.bytes.starts_with(b"!"))
}

fn is_space(byte: u8) -> bool {
    byte == b' ' || byte == b'\t'
}

/// `bytes` without the spaces and tabs at either end.
pub(crate) fn trim(mut bytes: &[u8]) -> &[u8] {
    while let [first, rest @ ..] = bytes
        && is_space(*first)
    {
        bytes = rest;
    }
    while let [rest @ .., last] = bytes
        && is_space(*last)
    {
        bytes = rest;
    }
    bytes
}

/// The first word of `bytes` and what follows it, trimmed.
pub(crate) fn split_word(bytes: &[u8]) -> (&[u8], &[u8]) {
    let bytes = trim(bytes);
    let end = bytes
        .iter()
        .position(|&byte| is_space(byte))
        .unwrap_or(bytes.len());
    let (word, rest) = bytes.split_at(end);
    (word, trim(rest))
}

/// The whole number `word` writes in digits alone, if it fits `T`.
pub(crate) fn whole<T: core::str::FromStr>(word: &[u8]) -> Option<T> {
    if !word.iter().all(u8::is_ascii_digit) {
        return None;
    }
    core::str::from_utf8(word).ok()?.parse().ok()
}

/// The number `word` writes in digits and at most one period, if it is finite.
pub(crate) fn decimal(word: &[u8]) -> Option<f64> {
    if !word
        .iter()
        .all(|&byte| byte.is_ascii_digit() || byte == b'.')
    {
        return None;
    }
    // `str::parse` refuses a second period and a period with no digit.
    let value: f64 = core::str::from_utf8(word).ok()?.parse().ok()?;
    value.is_finite().then_some(value)
}
