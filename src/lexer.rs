use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Word(String),
    Keyword(Keyword),
    String(String),
    Number(String),
    Period,
    Comma,
    Exclamation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    March,
    Pace,
    Paces,
    And,
    ToFind,
    FromThere,
    The,
    Lies,
    North,
    South,
    East,
    West,
    LandOnThe,
    ShoreOf,
    BeginYourSearch,
    XMarksTheSpot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for LexError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}:{}: error: {}",
            self.line, self.column, self.message
        )
    }
}

const KEYWORDS: [(&str, Keyword); 16] = [
    ("and begin your search", Keyword::BeginYourSearch),
    ("X marks the spot", Keyword::XMarksTheSpot),
    ("Land on the", Keyword::LandOnThe),
    ("shore of", Keyword::ShoreOf),
    ("to find", Keyword::ToFind),
    ("from there", Keyword::FromThere),
    ("March", Keyword::March),
    ("paces", Keyword::Paces),
    ("pace", Keyword::Pace),
    ("and", Keyword::And),
    ("the", Keyword::The),
    ("lies", Keyword::Lies),
    ("north", Keyword::North),
    ("south", Keyword::South),
    ("east", Keyword::East),
    ("west", Keyword::West),
];

struct Cursor<'a> {
    bytes: &'a [u8],
    index: usize,
    line: usize,
    column: usize,
}

impl<'a> Cursor<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            bytes: source.as_bytes(),
            index: 0,
            line: 1,
            column: 1,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.index).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.index + offset).copied()
    }

    fn advance(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        if byte == b'\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        self.index += 1;
        Some(byte)
    }

    fn consume_single_whitespace(&mut self) -> Result<(), LexError> {
        let line = self.line;
        let column = self.column;
        match self.peek() {
            Some(b' ' | b'\n') => {
                self.advance();
            }
            Some(b'\r') if self.peek_at(1) == Some(b'\n') => {
                self.advance();
                self.advance();
            }
            _ => {
                return Err(LexError {
                    line,
                    column,
                    message: "expected a single space or newline between tokens".to_owned(),
                });
            }
        }

        if self.peek().is_some_and(|b| b.is_ascii_whitespace()) {
            return Err(LexError {
                line: self.line,
                column: self.column,
                message: "expected a single space or newline between tokens".to_owned(),
            });
        }

        Ok(())
    }

    fn keyword_at(&self) -> Option<(Keyword, usize, usize, usize)> {
        KEYWORDS.iter().find_map(|(literal, kind)| {
            let mut offset = 0;
            let mut line = self.line;
            let mut column = self.column;

            for expected in literal.bytes() {
                if expected == b' ' {
                    match self.peek_at(offset) {
                        Some(b' ') => {
                            offset += 1;
                            column += 1;
                        }
                        Some(b'\n') => {
                            offset += 1;
                            line += 1;
                            column = 1;
                        }
                        Some(b'\r') if self.peek_at(offset + 1) == Some(b'\n') => {
                            offset += 2;
                            line += 1;
                            column = 1;
                        }
                        _ => return None,
                    }
                } else {
                    if self.peek_at(offset) != Some(expected) {
                        return None;
                    }
                    offset += 1;
                    column += 1;
                }
            }

            if self
                .peek_at(offset)
                .is_some_and(|byte| byte.is_ascii_alphanumeric())
            {
                return None;
            }

            Some((*kind, self.index + offset, line, column))
        })
    }
}

pub fn lex(source: &str) -> Result<Vec<Token>, LexError> {
    let mut cursor = Cursor::new(source);
    let mut tokens = Vec::new();
    let mut sentence_tokens = Vec::new();
    let mut saw_folklore = false;
    let mut at_sentence_start = true;
    let mut at_word_boundary = true;
    let mut deferred_error: Option<LexError> = None;

    while cursor.peek().is_some_and(|b| b.is_ascii_whitespace()) {
        cursor.advance();
    }

    while let Some(byte) = cursor.peek() {
        if deferred_error.is_some() {
            match recover_to_sentence_end(&mut cursor, &mut saw_folklore, &mut at_word_boundary)? {
                Some(terminator) => {
                    if saw_folklore {
                        if terminator != b'.' {
                            return Err(LexError {
                                line: cursor.line,
                                column: cursor.column - 1,
                                message: "folklore comments must end with a period".to_owned(),
                            });
                        }
                        sentence_tokens.clear();
                        deferred_error = None;
                        saw_folklore = false;
                        at_sentence_start = true;
                        at_word_boundary = true;
                        continue;
                    }
                    return Err(deferred_error.unwrap());
                }
                None => return Err(deferred_error.unwrap()),
            }
        }

        if byte.is_ascii_whitespace() {
            if cursor.bytes[cursor.index..]
                .iter()
                .all(u8::is_ascii_whitespace)
            {
                while cursor.peek().is_some_and(|b| b.is_ascii_whitespace()) {
                    cursor.advance();
                }
                break;
            }
            if let Err(err) = cursor.consume_single_whitespace() {
                deferred_error = Some(err);
            }
            at_word_boundary = true;
            continue;
        }

        if at_sentence_start {
            if byte != b'"' && !byte.is_ascii_uppercase() {
                return Err(LexError {
                    line: cursor.line,
                    column: cursor.column,
                    message: "sentences must start with an uppercase letter".to_owned(),
                });
            }
            at_sentence_start = false;
        }

        let start_line = cursor.line;
        let start_column = cursor.column;

        if let Some((keyword, end_index, end_line, end_column)) = cursor.keyword_at() {
            cursor.index = end_index;
            cursor.line = end_line;
            cursor.column = end_column;
            sentence_tokens.push(Token {
                kind: TokenKind::Keyword(keyword),
                line: start_line,
                column: start_column,
                end_line,
                end_column,
            });
            at_word_boundary = false;
            if needs_delimiter(cursor.peek()) {
                deferred_error = Some(LexError {
                    line: cursor.line,
                    column: cursor.column,
                    message: "expected whitespace between tokens".to_owned(),
                });
            }
            continue;
        }

        if byte == b'"' {
            cursor.advance();
            let start = cursor.index;
            while let Some(ch) = cursor.peek() {
                if ch == b'"' {
                    break;
                }
                cursor.advance();
            }
            if cursor.peek().is_none() {
                return Err(LexError {
                    line: start_line,
                    column: start_column,
                    message: "unterminated string literal".to_owned(),
                });
            }
            if cursor.index == start {
                deferred_error = Some(LexError {
                    line: start_line,
                    column: start_column,
                    message: "string literal cannot be empty".to_owned(),
                });
                cursor.advance();
                at_word_boundary = false;
                continue;
            }
            let value = std::str::from_utf8(&cursor.bytes[start..cursor.index])
                .unwrap()
                .to_owned();
            cursor.advance();
            sentence_tokens.push(Token {
                kind: TokenKind::String(value),
                line: start_line,
                column: start_column,
                end_line: cursor.line,
                end_column: cursor.column,
            });
            at_word_boundary = false;
            if needs_delimiter(cursor.peek()) {
                deferred_error = Some(LexError {
                    line: cursor.line,
                    column: cursor.column,
                    message: "expected whitespace between tokens".to_owned(),
                });
            }
            continue;
        }

        if byte.is_ascii_digit() {
            let start = cursor.index;
            while cursor.peek().is_some_and(|b| b.is_ascii_digit()) {
                cursor.advance();
            }
            if cursor.bytes[start] == b'0' && cursor.index > start + 1 {
                deferred_error = Some(LexError {
                    line: start_line,
                    column: start_column,
                    message: "integer literals cannot have leading zeroes".to_owned(),
                });
                at_word_boundary = false;
                continue;
            }
            let value = std::str::from_utf8(&cursor.bytes[start..cursor.index])
                .unwrap()
                .to_owned();
            sentence_tokens.push(Token {
                kind: TokenKind::Number(value),
                line: start_line,
                column: start_column,
                end_line: cursor.line,
                end_column: cursor.column,
            });
            at_word_boundary = false;
            if needs_delimiter(cursor.peek()) {
                deferred_error = Some(LexError {
                    line: cursor.line,
                    column: cursor.column,
                    message: "expected whitespace between tokens".to_owned(),
                });
            }
            continue;
        }

        if byte.is_ascii_alphabetic() {
            let start = cursor.index;
            while cursor.peek().is_some_and(|b| b.is_ascii_alphabetic()) {
                cursor.advance();
            }
            let slice = &cursor.bytes[start..cursor.index];
            let next = cursor.peek();
            let is_right_bounded = next.is_none()
                || next.is_some_and(|b| b.is_ascii_whitespace() || matches!(b, b'.' | b'!'));

            if at_word_boundary
                && is_right_bounded
                && (slice.eq_ignore_ascii_case(b"tell") || slice.eq_ignore_ascii_case(b"tells"))
            {
                saw_folklore = true;
            }

            let value = std::str::from_utf8(slice).unwrap().to_owned();
            sentence_tokens.push(Token {
                kind: TokenKind::Word(value),
                line: start_line,
                column: start_column,
                end_line: cursor.line,
                end_column: cursor.column,
            });
            at_word_boundary = false;
            if needs_delimiter(next) {
                deferred_error = Some(LexError {
                    line: cursor.line,
                    column: cursor.column,
                    message: "expected whitespace between tokens".to_owned(),
                });
            }
            continue;
        }

        match byte {
            b'.' | b'!' => {
                cursor.advance();
                if saw_folklore {
                    if byte != b'.' {
                        return Err(LexError {
                            line: start_line,
                            column: start_column,
                            message: "folklore comments must end with a period".to_owned(),
                        });
                    }
                    sentence_tokens.clear();
                } else {
                    let kind = if byte == b'.' {
                        TokenKind::Period
                    } else {
                        TokenKind::Exclamation
                    };
                    sentence_tokens.push(Token {
                        kind,
                        line: start_line,
                        column: start_column,
                        end_line: start_line,
                        end_column: start_column + 1,
                    });
                    tokens.append(&mut sentence_tokens);
                }
                saw_folklore = false;
                at_sentence_start = true;
                at_word_boundary = true;
            }
            b',' => {
                cursor.advance();
                sentence_tokens.push(Token {
                    kind: TokenKind::Comma,
                    line: start_line,
                    column: start_column,
                    end_line: start_line,
                    end_column: start_column + 1,
                });
                at_word_boundary = false;
                if needs_delimiter(cursor.peek()) {
                    deferred_error = Some(LexError {
                        line: cursor.line,
                        column: cursor.column,
                        message: "expected whitespace between tokens".to_owned(),
                    });
                }
            }
            _ => {
                deferred_error = Some(LexError {
                    line: start_line,
                    column: start_column,
                    message: format!("unexpected character {:?}", byte as char),
                });
                cursor.advance();
                at_word_boundary = false;
            }
        }
    }

    if let Some(err) = deferred_error {
        return Err(err);
    }

    if saw_folklore {
        return Err(LexError {
            line: cursor.line,
            column: cursor.column,
            message: "folklore comments must end with a period".to_owned(),
        });
    }

    tokens.append(&mut sentence_tokens);
    Ok(tokens)
}

fn recover_to_sentence_end(
    cursor: &mut Cursor<'_>,
    saw_folklore: &mut bool,
    at_word_boundary: &mut bool,
) -> Result<Option<u8>, LexError> {
    while let Some(byte) = cursor.peek() {
        if byte == b'"' {
            let quote_line = cursor.line;
            let quote_col = cursor.column;
            cursor.advance();
            while let Some(ch) = cursor.peek() {
                if ch == b'"' {
                    break;
                }
                cursor.advance();
            }
            if cursor.peek().is_none() {
                return Err(LexError {
                    line: quote_line,
                    column: quote_col,
                    message: "unterminated string literal".to_owned(),
                });
            }
            cursor.advance();
            *at_word_boundary = false;
            continue;
        }

        if matches!(byte, b'.' | b'!') {
            cursor.advance();
            return Ok(Some(byte));
        }

        if byte.is_ascii_whitespace() {
            cursor.advance();
            *at_word_boundary = true;
            continue;
        }

        if *at_word_boundary {
            for marker in [b"tells".as_slice(), b"tell".as_slice()] {
                let end = cursor.index + marker.len();
                if end <= cursor.bytes.len()
                    && cursor.bytes[cursor.index..end].eq_ignore_ascii_case(marker)
                {
                    let after = cursor.bytes.get(end).copied();
                    if after.is_none()
                        || after
                            .is_some_and(|b| b.is_ascii_whitespace() || matches!(b, b'.' | b'!'))
                    {
                        *saw_folklore = true;
                        break;
                    }
                }
            }
        }

        cursor.advance();
        *at_word_boundary = false;
    }

    Ok(None)
}

fn needs_delimiter(next: Option<u8>) -> bool {
    next.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'"')
}

#[cfg(test)]
mod tests {
    use super::{KEYWORDS, Keyword, TokenKind, lex};

    #[test]
    fn tokenizes_words_strings_numbers_and_punctuation() {
        let tokens = lex(r#"March 12 paces east "Isla."."#).unwrap();
        assert_eq!(
            tokens.iter().map(|token| &token.kind).collect::<Vec<_>>(),
            vec![
                &TokenKind::Keyword(Keyword::March),
                &TokenKind::Number("12".to_owned()),
                &TokenKind::Keyword(Keyword::Paces),
                &TokenKind::Keyword(Keyword::East),
                &TokenKind::String("Isla.".to_owned()),
                &TokenKind::Period,
            ]
        );
        assert_eq!(
            (
                tokens[0].line,
                tokens[0].column,
                tokens[0].end_line,
                tokens[0].end_column
            ),
            (1, 1, 1, 6)
        );
        assert_eq!(
            (
                tokens[4].line,
                tokens[4].column,
                tokens[4].end_line,
                tokens[4].end_column
            ),
            (1, 21, 1, 28)
        );
    }

    #[test]
    fn tokenizes_single_and_multiword_keywords() {
        let tokens = lex(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east and 2 paces north to find \"Hill\" from there\n\
             the \"Tree\" lies 1 pace west.\n\
             X marks the spot!",
        )
        .unwrap();
        let keywords = tokens
            .iter()
            .filter_map(|token| match token.kind {
                TokenKind::Keyword(keyword) => Some(keyword),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            keywords,
            vec![
                Keyword::LandOnThe,
                Keyword::West,
                Keyword::ShoreOf,
                Keyword::BeginYourSearch,
                Keyword::March,
                Keyword::Pace,
                Keyword::East,
                Keyword::And,
                Keyword::Paces,
                Keyword::North,
                Keyword::ToFind,
                Keyword::FromThere,
                Keyword::The,
                Keyword::Lies,
                Keyword::Pace,
                Keyword::West,
                Keyword::XMarksTheSpot,
            ]
        );
    }

    #[test]
    fn allows_single_newline_wrapping_in_keywords_and_strings() {
        let tokens =
            lex("Land on\nthe west shore of \"Hidden\nCove\" and begin your search.").unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Keyword(Keyword::LandOnThe));
        assert_eq!(
            (
                tokens[0].line,
                tokens[0].column,
                tokens[0].end_line,
                tokens[0].end_column
            ),
            (1, 1, 2, 4)
        );

        let string = tokens
            .iter()
            .find(|token| matches!(token.kind, TokenKind::String(_)))
            .unwrap();
        assert_eq!(string.kind, TokenKind::String("Hidden\nCove".to_owned()));
        assert_eq!(
            (
                string.line,
                string.column,
                string.end_line,
                string.end_column
            ),
            (2, 19, 3, 6)
        );
    }

    #[test]
    fn enforces_single_space_or_newline_between_tokens() {
        assert!(lex("\n  March 1 pace east.").is_ok());

        for invalid in [
            "March  1 pace east.",
            "March\t1 pace east.",
            "March 1 pace east.\n\nX marks the spot!",
            "Land  on the west shore of \"Isla\" and begin your search.",
        ] {
            let error = lex(invalid).unwrap_err();
            assert_eq!(
                error.message,
                "expected a single space or newline between tokens"
            );
        }
    }

    #[test]
    fn requires_whitespace_after_commas_and_allows_trailing_whitespace() {
        let error =
            lex("\"Lone Palm\" lies 2 paces north,\"Skull Rock\" lies 1 pace south.").unwrap_err();
        assert_eq!(error.message, "expected whitespace between tokens");

        assert!(lex("\"Lone Palm\" lies 2 paces north, \"Skull Rock\" lies 1 pace south.").is_ok());
        assert!(
            lex("\"Lone Palm\" lies 2 paces north,\n\"Skull Rock\" lies 1 pace south.").is_ok()
        );
        assert!(lex("March 1 pace east.\n\n\t").is_ok());
        assert_eq!(
            lex("The captain tells a tale\n\n\t").unwrap_err().message,
            "folklore comments must end with a period"
        );
    }

    #[test]
    fn enforces_uppercase_or_quote_at_sentence_start() {
        assert!(lex(r#""Tree" lies 1 pace north."#).unwrap().len() == 6);

        for invalid in [
            "march 1 pace east.",
            "March 1 pace east. x marks the spot!",
            "X marks the spot! march 1 pace east.",
            "tell, ignored.",
        ] {
            let error = lex(invalid).unwrap_err();
            assert_eq!(
                error.message,
                "sentences must start with an uppercase letter"
            );
        }
    }

    #[test]
    fn strips_folklore_comments_and_redeems_errors_inside_them() {
        let tokens = lex("Retell this.\n\
             The captain's log:   tells of 007 treasures.\n\
             Land on the west shore of \"Tell's Isle\" and begin your search.\n\
             TELL ignored.")
        .unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Word("Retell".to_owned()));
        assert!(tokens.iter().any(|token| {
            token.kind == TokenKind::String("Tell's Isle".to_owned()) && token.line == 3
        }));
        assert!(
            !tokens
                .iter()
                .any(|token| token.line == 2 || token.line == 4)
        );
    }

    #[test]
    fn preserves_non_comment_sentences_on_the_same_line() {
        let tokens = lex("March. The captain tells a tale. Coast.").unwrap();
        assert_eq!(
            tokens.iter().map(|token| &token.kind).collect::<Vec<_>>(),
            vec![
                &TokenKind::Keyword(Keyword::March),
                &TokenKind::Period,
                &TokenKind::Word("Coast".to_owned()),
                &TokenKind::Period,
            ]
        );
    }

    #[test]
    fn rejects_folklore_comments_without_a_period() {
        for invalid in [
            "Tell ignored",
            "Tell ignored!",
            "X marks the spot! Tells a tale!",
        ] {
            let error = lex(invalid).unwrap_err();
            assert_eq!(error.message, "folklore comments must end with a period");
        }
    }

    #[test]
    fn reports_empty_and_unterminated_strings() {
        assert_eq!(
            lex(r#""""#).unwrap_err().message,
            "string literal cannot be empty"
        );
        assert_eq!(
            lex(r#"""tell."#).unwrap_err().message,
            "string literal cannot be empty"
        );
        assert_eq!(
            lex("\"unfinished").unwrap_err().message,
            "unterminated string literal"
        );

        let in_comment = lex("The captain tells \"unfinished.").unwrap_err();
        assert_eq!((in_comment.line, in_comment.column), (1, 19));
        assert_eq!(in_comment.message, "unterminated string literal");
    }

    #[test]
    fn rejects_leading_zeroes_and_allows_arbitrary_length_numbers() {
        for invalid in ["00", "01", "0123"] {
            let error = lex(&format!("March {invalid} paces east.")).unwrap_err();
            assert_eq!(error.column, 7);
            assert_eq!(error.message, "integer literals cannot have leading zeroes");
        }

        assert!(
            lex("March 0 paces east.")
                .unwrap()
                .iter()
                .any(|token| token.kind == TokenKind::Number("0".to_owned()))
        );

        let digits = "9".repeat(200);
        let tokens = lex(&format!("March {digits} paces east.")).unwrap();
        assert!(
            tokens
                .iter()
                .any(|token| token.kind == TokenKind::Number(digits.clone()))
        );
    }

    #[test]
    fn requires_whitespace_between_adjacent_tokens() {
        for invalid in [
            "March1 pace east",
            "March 1pace east",
            r#"March 1 pace east"X""#,
            "Land on\nthe\"X\"",
        ] {
            let error = lex(invalid).unwrap_err();
            assert_eq!(error.message, "expected whitespace between tokens");
        }
    }

    #[test]
    fn longer_keywords_precede_prefixes() {
        for (index, (earlier, _)) in KEYWORDS.iter().enumerate() {
            for (later, _) in &KEYWORDS[index + 1..] {
                assert!(
                    !later.starts_with(earlier),
                    "{earlier:?} shadows {later:?} in KEYWORDS"
                );
            }
        }
    }
}
