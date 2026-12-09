use std::fmt;

use crate::ast::{Bearing, Direction as AstDirection, PaceUnit, Program, SourcePos, Step};
use crate::world::{MovementDirection, MovementStep, World, WorldError, WorldPosition};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterpreterError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for InterpreterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}:{}: error: {}",
            self.line, self.column, self.message
        )
    }
}

impl From<WorldError> for InterpreterError {
    fn from(error: WorldError) -> Self {
        Self {
            line: error.line,
            column: error.column,
            message: error.message,
        }
    }
}

pub fn interpret(program: &Program) -> Result<World, InterpreterError> {
    let mut world = World::new(
        program.setting.island_name.clone(),
        direction(program.setting.landing),
    );

    for waypoint in program.waypoints.iter() {
        let bearing = translate_bearing(&waypoint.bearing)?;
        world.march_to_landmark(&waypoint.name, position(waypoint.name_pos), &bearing)?;

        for sighting in waypoint.continuation.sightings() {
            let bearing = translate_bearing(&sighting.bearing)?;
            world.place_sighting(&sighting.name, position(sighting.name_pos), &bearing)?;
        }
    }

    let bearing = translate_bearing(&program.climax.bearing)?;
    world.bury_treasure(&bearing)?;
    Ok(world)
}

fn translate_bearing(bearing: &Bearing) -> Result<Vec<MovementStep>, InterpreterError> {
    let first = translate_step(&bearing.first)?;
    let Some(second_step) = &bearing.second else {
        return Ok(vec![first]);
    };

    if bearing.first.direction == second_step.direction {
        return Err(error(
            second_step.pos,
            "compound bearing cannot repeat the same direction",
        ));
    }
    if is_opposite(bearing.first.direction, second_step.direction) {
        return Err(error(
            second_step.pos,
            "compound bearing cannot combine opposite directions",
        ));
    }

    let second = translate_step(second_step)?;
    Ok(vec![first, second])
}

fn translate_step(step: &Step) -> Result<MovementStep, InterpreterError> {
    match (step.paces.as_str(), step.unit) {
        ("0", _) => {
            return Err(error(
                step.pos,
                "a march or bearing must be at least 1 pace",
            ));
        }
        ("1", PaceUnit::Paces) => {
            return Err(error(step.pos, "use singular \"pace\" for a count of 1"));
        }
        (count, PaceUnit::Pace) if count != "1" => {
            return Err(error(
                step.pos,
                "use plural \"paces\" for counts other than 1",
            ));
        }
        _ => {}
    }

    let distance = step.paces.parse::<i64>().map_err(|_| {
        error(
            step.pos,
            "pace count exceeds the supported coordinate range",
        )
    })?;

    Ok(MovementStep {
        direction: direction(step.direction),
        distance,
        position: position(step.pos),
    })
}

fn is_opposite(a: AstDirection, b: AstDirection) -> bool {
    matches!(
        (a, b),
        (AstDirection::North, AstDirection::South)
            | (AstDirection::South, AstDirection::North)
            | (AstDirection::East, AstDirection::West)
            | (AstDirection::West, AstDirection::East)
    )
}

fn direction(direction: AstDirection) -> MovementDirection {
    match direction {
        AstDirection::North => MovementDirection::North,
        AstDirection::South => MovementDirection::South,
        AstDirection::East => MovementDirection::East,
        AstDirection::West => MovementDirection::West,
    }
}

fn position(pos: SourcePos) -> WorldPosition {
    WorldPosition {
        line: pos.line,
        column: pos.column,
    }
}

fn error(pos: SourcePos, message: impl Into<String>) -> InterpreterError {
    InterpreterError {
        line: pos.line,
        column: pos.column,
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::ast::{
        Bearing, ClimaxStmt, ClosingStmt, Direction, PaceUnit, Program, SettingStmt, SightingStmt,
        SourcePos, Step, WaypointBlock, WaypointContinuation,
    };

    use super::interpret;

    fn pos(line: usize, column: usize) -> SourcePos {
        SourcePos { line, column }
    }

    fn step(paces: &str, unit: PaceUnit, direction: Direction, line: usize, column: usize) -> Step {
        Step {
            paces: paces.to_owned(),
            unit,
            direction,
            pos: pos(line, column),
        }
    }

    fn minimal_program(climax: Bearing) -> Program {
        Program {
            setting: SettingStmt {
                landing: Direction::West,
                island_name: "Isla".to_owned(),
                name_pos: pos(1, 27),
            },
            waypoints: Vec::new(),
            climax: ClimaxStmt { bearing: climax },
            closing: ClosingStmt::XMarksTheSpot,
        }
    }

    #[test]
    fn interprets_ast_with_waypoints_and_sightings_into_a_world() {
        let program = Program {
            setting: SettingStmt {
                landing: Direction::West,
                island_name: "Isla".to_owned(),
                name_pos: pos(1, 27),
            },
            waypoints: vec![WaypointBlock {
                bearing: Bearing {
                    first: step("3", PaceUnit::Paces, Direction::East, 2, 7),
                    second: None,
                },
                name: "Skull Rock".to_owned(),
                name_pos: pos(2, 28),
                continuation: WaypointContinuation::FromThere(
                    Box::new(SightingStmt {
                        name: "Lone Palm".to_owned(),
                        bearing: Bearing {
                            first: step("1", PaceUnit::Pace, Direction::North, 3, 22),
                            second: None,
                        },
                        name_pos: pos(3, 5),
                    }),
                    Vec::new(),
                ),
            }],
            climax: ClimaxStmt {
                bearing: Bearing {
                    first: step("2", PaceUnit::Paces, Direction::South, 4, 7),
                    second: Some(step("1", PaceUnit::Pace, Direction::East, 4, 25)),
                },
            },
            closing: ClosingStmt::XMarksTheSpot,
        };

        let chart = interpret(&program).unwrap().render().unwrap();
        assert!(chart.contains("ISLA"));
        assert!(chart.contains("@"));
        assert!(chart.contains("X  Treasure"));
    }

    #[test]
    fn rejects_zero_paces_and_singular_plural_mismatches() {
        let zero = minimal_program(Bearing {
            first: step("0", PaceUnit::Paces, Direction::East, 2, 7),
            second: None,
        });
        assert_eq!(
            interpret(&zero).unwrap_err().to_string(),
            "2:7: error: a march or bearing must be at least 1 pace"
        );

        let one_plural = minimal_program(Bearing {
            first: step("1", PaceUnit::Paces, Direction::East, 2, 7),
            second: None,
        });
        assert_eq!(
            interpret(&one_plural).unwrap_err().to_string(),
            "2:7: error: use singular \"pace\" for a count of 1"
        );

        let two_singular = minimal_program(Bearing {
            first: step("2", PaceUnit::Pace, Direction::East, 2, 7),
            second: None,
        });
        assert_eq!(
            interpret(&two_singular).unwrap_err().to_string(),
            "2:7: error: use plural \"paces\" for counts other than 1"
        );
    }

    #[test]
    fn rejects_integer_overflow_and_redundant_or_opposing_bearings() {
        let overflow = minimal_program(Bearing {
            first: step(
                "99999999999999999999999999999",
                PaceUnit::Paces,
                Direction::East,
                2,
                7,
            ),
            second: None,
        });
        assert_eq!(
            interpret(&overflow).unwrap_err().to_string(),
            "2:7: error: pace count exceeds the supported coordinate range"
        );

        let same_dir = minimal_program(Bearing {
            first: step("1", PaceUnit::Pace, Direction::East, 2, 7),
            second: Some(step("2", PaceUnit::Paces, Direction::East, 2, 18)),
        });
        assert_eq!(
            interpret(&same_dir).unwrap_err().to_string(),
            "2:18: error: compound bearing cannot repeat the same direction"
        );

        let opposite_dir = minimal_program(Bearing {
            first: step("1", PaceUnit::Pace, Direction::East, 2, 7),
            second: Some(step("1", PaceUnit::Pace, Direction::West, 2, 18)),
        });
        assert_eq!(
            interpret(&opposite_dir).unwrap_err().to_string(),
            "2:18: error: compound bearing cannot combine opposite directions"
        );
    }
}
