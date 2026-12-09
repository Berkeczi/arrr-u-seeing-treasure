#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    pub const fn delta(self) -> (i64, i64) {
        match self {
            Self::North => (0, 1),
            Self::South => (0, -1),
            Self::East => (1, 0),
            Self::West => (-1, 0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourcePos {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub paces: String,
    pub unit: PaceUnit,
    pub direction: Direction,
    pub pos: SourcePos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaceUnit {
    Pace,
    Paces,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bearing {
    pub first: Step,
    pub second: Option<Step>,
}

impl Bearing {
    pub fn iter(&self) -> impl Iterator<Item = &Step> {
        std::iter::once(&self.first).chain(self.second.iter())
    }

    pub fn step_count(&self) -> usize {
        1 + usize::from(self.second.is_some())
    }

    pub fn last(&self) -> &Step {
        self.second.as_ref().unwrap_or(&self.first)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingStmt {
    pub landing: Direction,
    pub island_name: String,
    pub name_pos: SourcePos,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SightingStmt {
    pub name: String,
    pub bearing: Bearing,
    pub name_pos: SourcePos,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaypointBlock {
    pub bearing: Bearing,
    pub name: String,
    pub name_pos: SourcePos,
    pub continuation: WaypointContinuation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WaypointContinuation {
    Period,
    FromThere(Box<SightingStmt>, Vec<SightingStmt>),
}

impl WaypointContinuation {
    pub fn sightings(&self) -> impl Iterator<Item = &SightingStmt> {
        match self {
            Self::Period => None,
            Self::FromThere(first, rest) => {
                Some(std::iter::once(first.as_ref()).chain(rest.iter()))
            }
        }
        .into_iter()
        .flatten()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClimaxStmt {
    pub bearing: Bearing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosingStmt {
    XMarksTheSpot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub setting: SettingStmt,
    pub waypoints: Vec<WaypointBlock>,
    pub climax: ClimaxStmt,
    pub closing: ClosingStmt,
}
