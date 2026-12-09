use std::fmt;

use crate::ast::{
    Bearing, ClimaxStmt, ClosingStmt, Direction, PaceUnit, Program, SettingStmt, SightingStmt,
    SourcePos, Step, WaypointBlock, WaypointContinuation,
};
use crate::lexer::{Keyword, Token, TokenKind, lex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}:{}: error: {}",
            self.line, self.column, self.message
        )
    }
}

impl From<crate::lexer::LexError> for ParseError {
    fn from(error: crate::lexer::LexError) -> Self {
        Self {
            line: error.line,
            column: error.column,
            message: error.message,
        }
    }
}

pub fn parse(source: &str) -> Result<Program, ParseError> {
    let tokens = lex(source).map_err(ParseError::from)?;
    parse_tokens(tokens, source)
}

pub fn parse_tokens(tokens: Vec<Token>, source: &str) -> Result<Program, ParseError> {
    Parser::new(tokens, source).program()
}

struct Parser {
    tokens: Vec<Token>,
    cursor: usize,
    eof_position: (usize, usize),
}

impl Parser {
    fn new(tokens: Vec<Token>, source: &str) -> Self {
        let eof_position = if tokens.is_empty() {
            (1, 1)
        } else {
            source.bytes().fold((1, 1), |(line, column), byte| {
                if byte == b'\n' {
                    (line + 1, 1)
                } else {
                    (line, column + 1)
                }
            })
        };
        Self {
            tokens,
            cursor: 0,
            eof_position,
        }
    }

    fn program(mut self) -> Result<Program, ParseError> {
        self.keyword(Keyword::LandOnThe, "\"Land on the\"")?;
        let landing = self.direction()?;
        self.keyword(Keyword::ShoreOf, "\"shore of\"")?;
        let (island_name, name_pos) = self.string()?;
        self.expect_phrase(
            Keyword::BeginYourSearch,
            TokenKind::Period,
            "\"and begin your search.\"",
        )?;

        let setting = SettingStmt {
            landing,
            island_name,
            name_pos,
        };
        let mut waypoints = Vec::new();

        while self.eat_keyword(Keyword::March) {
            let bearing = self.bearing()?;
            if self.eat_keyword(Keyword::ToFind) {
                let (name, name_pos) = self.string()?;
                let continuation = if self.eat_keyword(Keyword::FromThere) {
                    if !self.starts_sighting() {
                        return Err(self.error_here("expected a sighting after \"from there\""));
                    }
                    let first = self.sighting()?;
                    let mut rest = Vec::new();
                    while self.eat_attached_kind(&TokenKind::Comma) {
                        if !self.starts_sighting() {
                            return Err(self.error_here("expected a sighting after \",\""));
                        }
                        rest.push(self.sighting()?);
                    }
                    self.expect_period()?;
                    WaypointContinuation::FromThere(Box::new(first), rest)
                } else {
                    self.expect_period()?;
                    WaypointContinuation::Period
                };
                waypoints.push(WaypointBlock {
                    bearing,
                    name,
                    name_pos,
                    continuation,
                });
            } else {
                self.expect_period()?;
                self.expect_phrase(
                    Keyword::XMarksTheSpot,
                    TokenKind::Exclamation,
                    "\"X marks the spot!\"",
                )?;
                if !self.at_end() {
                    return Err(self.error_here("unexpected input after \"X marks the spot!\""));
                }
                return Ok(Program {
                    setting,
                    waypoints,
                    climax: ClimaxStmt { bearing },
                    closing: ClosingStmt::XMarksTheSpot,
                });
            }
        }

        Err(self.error_here("expected \"March\""))
    }

    fn sighting(&mut self) -> Result<SightingStmt, ParseError> {
        self.eat_keyword(Keyword::The);
        let (name, name_pos) = self.string()?;
        self.keyword(Keyword::Lies, "\"lies\"")?;
        let bearing = self.bearing()?;
        Ok(SightingStmt {
            name,
            bearing,
            name_pos,
        })
    }

    fn bearing(&mut self) -> Result<Bearing, ParseError> {
        let first = self.step()?;
        let second = self
            .eat_keyword(Keyword::And)
            .then(|| self.step())
            .transpose()?;
        Ok(Bearing { first, second })
    }

    fn step(&mut self) -> Result<Step, ParseError> {
        let (paces, pos) = self.number()?;
        let unit = if self.eat_keyword(Keyword::Pace) {
            PaceUnit::Pace
        } else if self.eat_keyword(Keyword::Paces) {
            PaceUnit::Paces
        } else {
            return Err(self.error_here("expected \"pace\" or \"paces\""));
        };
        let direction = self.direction()?;
        Ok(Step {
            paces,
            unit,
            direction,
            pos,
        })
    }

    fn direction(&mut self) -> Result<Direction, ParseError> {
        let Some(Token {
            kind: TokenKind::Keyword(keyword),
            ..
        }) = self.current()
        else {
            return Err(self.error_here("expected a direction"));
        };
        let direction = match keyword {
            Keyword::North => Direction::North,
            Keyword::South => Direction::South,
            Keyword::East => Direction::East,
            Keyword::West => Direction::West,
            _ => return Err(self.error_here("expected a direction")),
        };
        self.cursor += 1;
        Ok(direction)
    }

    fn number(&mut self) -> Result<(String, SourcePos), ParseError> {
        let Some(Token {
            kind: TokenKind::Number(value),
            line,
            column,
            ..
        }) = self.current()
        else {
            return Err(self.error_here("expected an integer"));
        };
        let result = (
            value.clone(),
            SourcePos {
                line: *line,
                column: *column,
            },
        );
        self.cursor += 1;
        Ok(result)
    }

    fn string(&mut self) -> Result<(String, SourcePos), ParseError> {
        let Some(Token {
            kind: TokenKind::String(value),
            line,
            column,
            ..
        }) = self.current()
        else {
            return Err(self.error_here("expected a quoted name"));
        };
        let result = (
            value.clone(),
            SourcePos {
                line: *line,
                column: *column,
            },
        );
        self.cursor += 1;
        Ok(result)
    }

    fn keyword(&mut self, expected: Keyword, expected_text: &str) -> Result<(), ParseError> {
        if self.eat_keyword(expected) {
            Ok(())
        } else {
            Err(self.error_here(format!("expected {expected_text}")))
        }
    }

    fn expect_phrase(
        &mut self,
        keyword: Keyword,
        punctuation: TokenKind,
        phrase: &str,
    ) -> Result<(), ParseError> {
        self.keyword(keyword, phrase)?;
        self.expect_attached_punctuation(punctuation, phrase)
    }

    fn expect_period(&mut self) -> Result<(), ParseError> {
        self.expect_attached_punctuation(TokenKind::Period, "\".\"")
    }

    fn expect_attached_punctuation(
        &mut self,
        expected_kind: TokenKind,
        expected_text: &str,
    ) -> Result<(), ParseError> {
        if self.eat_attached_kind(&expected_kind) {
            Ok(())
        } else {
            Err(self.error_here(format!("expected {expected_text}")))
        }
    }

    fn eat_attached_kind(&mut self, expected: &TokenKind) -> bool {
        let attached = self.current().is_some_and(|punctuation| {
            let previous = self
                .cursor
                .checked_sub(1)
                .and_then(|idx| self.tokens.get(idx));
            previous.is_some_and(|token| {
                punctuation.kind == *expected
                    && punctuation.line == token.end_line
                    && punctuation.column == token.end_column
            })
        });
        if attached {
            self.cursor += 1;
        }
        attached
    }

    fn eat_keyword(&mut self, expected: Keyword) -> bool {
        if self.is_keyword(expected) {
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    fn starts_sighting(&self) -> bool {
        self.is_keyword(Keyword::The)
            || matches!(
                self.current().map(|token| &token.kind),
                Some(TokenKind::String(_))
            )
    }

    fn is_keyword(&self, expected: Keyword) -> bool {
        matches!(
            self.current().map(|token| &token.kind),
            Some(TokenKind::Keyword(actual)) if *actual == expected
        )
    }

    fn current(&self) -> Option<&Token> {
        self.tokens.get(self.cursor)
    }

    fn at_end(&self) -> bool {
        self.cursor == self.tokens.len()
    }

    fn error_here(&self, message: impl Into<String>) -> ParseError {
        let (line, column) = self
            .current()
            .map(|token| (token.line, token.column))
            .unwrap_or(self.eof_position);
        ParseError {
            line,
            column,
            message: message.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::ast::{ClosingStmt, Direction, PaceUnit, WaypointContinuation};

    use super::parse;

    const EXAMPLE: &str = "\
Souls of the dead tell that this place is treacherous.
Land on the west shore of \"Isla de Muerta\" and begin your search.
March 5 paces east to find \"Mount Ignis\" from there
the \"Lone Palm\" lies 2 paces north,
the \"Skull Rock\" lies 1 pace south and 1 pace east.
March 4 paces east to find \"Jaguar Temple\" from there
the \"Sunken Altar\" lies 2 paces north.
March 3 paces south and 3 paces east.
X marks the spot!";

    #[test]
    fn parses_the_documented_example() {
        let program = parse(EXAMPLE).unwrap();
        assert_eq!(program.setting.landing, Direction::West);
        assert_eq!(program.setting.island_name, "Isla de Muerta");
        assert_eq!(program.waypoints.len(), 2);
        let first_waypoint = program.waypoints.first().unwrap();
        assert_eq!(first_waypoint.name, "Mount Ignis");
        let WaypointContinuation::FromThere(first, rest) = &first_waypoint.continuation else {
            panic!("expected from-there sightings");
        };
        assert_eq!(first.name, "Lone Palm");
        assert_eq!(
            rest.iter().next().unwrap().bearing.first.unit,
            PaceUnit::Pace
        );
        assert_eq!(program.climax.bearing.step_count(), 2);
        assert_eq!(program.closing, ClosingStmt::XMarksTheSpot);
    }

    #[test]
    fn rejects_trailing_input_after_closing_phrase() {
        let source = r#"Land on the west shore of "Isla" and begin your search.
March 1 pace east.
X marks the spot!
Unexpected"#;
        let error = parse(source).unwrap_err();
        assert_eq!(
            error.message,
            "unexpected input after \"X marks the spot!\""
        );
    }

    #[test]
    fn reports_the_empty_program_at_the_start() {
        let error = parse("").unwrap_err();
        assert_eq!((error.line, error.column), (1, 1));
        assert_eq!(error.message, "expected \"Land on the\"");
    }

    #[test]
    fn requires_exact_keyword_casing() {
        let lowercase_start = parse(
            "land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(
            lowercase_start.message,
            "sentences must start with an uppercase letter"
        );

        let wrong_mid_sentence_case = parse(
            "Land on the West shore of \"Isla\" and begin your search.\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(wrong_mid_sentence_case.message, "expected a direction");
    }

    #[test]
    fn requires_a_period_after_the_final_march() {
        let error = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(error.message, "expected \".\"");
    }

    #[test]
    fn requires_all_punctuation_to_be_attached() {
        let missing_setting_period = parse(
            "Land on the west shore of \"Isla\" and begin your search\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(
            missing_setting_period.message,
            "expected \"and begin your search.\""
        );

        let separated_closing_exclamation = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east.\n\
             X marks the spot !",
        )
        .unwrap_err();
        assert_eq!(
            separated_closing_exclamation.message,
            "expected \"X marks the spot!\""
        );

        let separated_march_period = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east .\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(separated_march_period.message, "expected \".\"");

        let separated_waypoint_period = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east to find \"Hill\" .\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(separated_waypoint_period.message, "expected \".\"");

        let separated_sighting_comma = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east to find \"Hill\" from there\n\
             \"Tree\" lies 1 pace north , \"Rock\" lies 1 pace south.\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(separated_sighting_comma.message, "expected \".\"");
    }

    #[test]
    fn requires_single_space_or_newline_between_tokens() {
        for separator in ["  ", "\t"] {
            let source = format!(
                "Land{separator}on the west shore of \"Isla\" and begin your search.\n\
                 March 1 pace east.\n\
                 X marks the spot!"
            );
            let error = parse(&source).unwrap_err();
            assert_eq!(
                error.message,
                "expected a single space or newline between tokens"
            );
        }
    }

    #[test]
    fn from_there_has_no_colon_and_requires_a_sighting() {
        let valid = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east to find \"Hill\" from there\n\
             \"Tree\" lies 1 pace north.\n\
             March 1 pace east.\n\
             X marks the spot!",
        );
        assert!(valid.is_ok());

        let colon = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east to find \"Hill\" from there:\n\
             \"Tree\" lies 1 pace north.\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(colon.message, "unexpected character ':'");
    }

    #[test]
    fn sightings_are_comma_separated_and_share_one_final_period() {
        let valid = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east to find \"Hill\" from there\n\
             \"Tree\" lies 1 pace north, \"Rock\" lies 1 pace south.\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap();
        let waypoint = valid.waypoints.first().unwrap();
        let WaypointContinuation::FromThere(first, rest) = &waypoint.continuation else {
            panic!("expected from-there sightings");
        };
        assert_eq!(first.name, "Tree");
        assert_eq!(rest.iter().next().unwrap().name, "Rock");

        let period_between_sightings = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east to find \"Hill\" from there\n\
             \"Tree\" lies 1 pace north. \"Rock\" lies 1 pace south.\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(period_between_sightings.message, "expected \"March\"");
    }

    #[test]
    fn represents_each_waypoint_alternative_explicitly() {
        let period = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east to find \"Hill\".\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap();
        assert_eq!(
            period.waypoints.first().unwrap().continuation,
            WaypointContinuation::Period
        );

        let missing_sighting = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east to find \"Hill\" from there\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(
            missing_sighting.message,
            "expected a sighting after \"from there\""
        );
    }

    #[test]
    fn phrase_tokens_can_wrap_across_a_newline_but_not_punctuation() {
        let wrapped = parse(
            "Land on\n\
             the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east.\n\
             X marks\n\
             the spot!",
        );
        assert!(wrapped.is_ok());

        let split_by_period = parse(
            "Land. On the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(split_by_period.message, "expected \"Land on the\"");
    }

    #[test]
    fn bearing_accepts_one_or_two_steps_but_not_three() {
        let one = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east.\n\
             X marks the spot!",
        )
        .unwrap();
        assert_eq!(one.climax.bearing.step_count(), 1);

        let two = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east and 1 pace south.\n\
             X marks the spot!",
        )
        .unwrap();
        assert_eq!(two.climax.bearing.step_count(), 2);

        let three = parse(
            "Land on the west shore of \"Isla\" and begin your search.\n\
             March 1 pace east and 1 pace south and 1 pace west.\n\
             X marks the spot!",
        )
        .unwrap_err();
        assert_eq!(three.message, "expected \".\"");
    }
}
