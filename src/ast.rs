use std::fmt::Write;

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

impl Program {
    pub fn to_tree_string(&self) -> String {
        let mut out = String::from("Program\n");
        let items: [(&str, TreeNode<'_>); 4] = [
            ("setting", TreeNode::Setting(&self.setting)),
            ("waypoints", TreeNode::Waypoints(&self.waypoints)),
            ("climax", TreeNode::Climax(&self.climax)),
            ("closing", TreeNode::Closing(self.closing)),
        ];

        for (i, (label, node)) in items.iter().enumerate() {
            let is_last = i + 1 == items.len();
            node.fmt_tree(&mut out, "", is_last, label);
        }
        out
    }
}

enum TreeNode<'a> {
    Setting(&'a SettingStmt),
    Waypoints(&'a [WaypointBlock]),
    Waypoint(&'a WaypointBlock),
    Sightings(&'a WaypointContinuation),
    Sighting(&'a SightingStmt),
    Bearing(&'a Bearing),
    Step(&'a Step),
    Climax(&'a ClimaxStmt),
    Closing(ClosingStmt),
}

impl TreeNode<'_> {
    fn fmt_tree(&self, out: &mut String, prefix: &str, is_last: bool, label: &str) {
        let branch = if is_last { "└── " } else { "├── " };
        let child_prefix = format!("{prefix}{}", if is_last { "    " } else { "│   " });

        match self {
            Self::Setting(s) => {
                let _ = writeln!(
                    out,
                    "{prefix}{branch}{label}: SettingStmt (landing: {:?}, island: {:?} @{}:{})",
                    s.landing, s.island_name, s.name_pos.line, s.name_pos.column
                );
            }
            Self::Waypoints(list) => {
                let _ = writeln!(out, "{prefix}{branch}{label} ({} items)", list.len());
                for (i, wp) in list.iter().enumerate() {
                    let wp_label = format!("[{i}] {:?}", wp.name);
                    Self::Waypoint(wp).fmt_tree(out, &child_prefix, i + 1 == list.len(), &wp_label);
                }
            }
            Self::Waypoint(wp) => {
                let _ = writeln!(
                    out,
                    "{prefix}{branch}{label} @{}:{}",
                    wp.name_pos.line, wp.name_pos.column
                );
                let has_sightings = wp.continuation.sightings().next().is_some();

                Self::Bearing(&wp.bearing).fmt_tree(out, &child_prefix, !has_sightings, "bearing");
                if has_sightings {
                    Self::Sightings(&wp.continuation).fmt_tree(
                        out,
                        &child_prefix,
                        true,
                        "sightings",
                    );
                }
            }
            Self::Sightings(continuation) => {
                let count = continuation.sightings().count();
                let _ = writeln!(out, "{prefix}{branch}{label} ({count} items)");
                for (i, s) in continuation.sightings().enumerate() {
                    let s_label = format!("[{i}] {:?}", s.name);
                    Self::Sighting(s).fmt_tree(out, &child_prefix, i + 1 == count, &s_label);
                }
            }
            Self::Sighting(s) => {
                let _ = writeln!(
                    out,
                    "{prefix}{branch}{label} @{}:{}",
                    s.name_pos.line, s.name_pos.column
                );
                Self::Bearing(&s.bearing).fmt_tree(out, &child_prefix, true, "bearing");
            }
            Self::Bearing(b) => {
                let _ = writeln!(out, "{prefix}{branch}{label}");
                let has_second = b.second.is_some();
                Self::Step(&b.first).fmt_tree(out, &child_prefix, !has_second, "first");
                if let Some(second) = &b.second {
                    Self::Step(second).fmt_tree(out, &child_prefix, true, "second");
                }
            }
            Self::Step(step) => {
                let unit = match step.unit {
                    PaceUnit::Pace => "pace",
                    PaceUnit::Paces => "paces",
                };
                let _ = writeln!(
                    out,
                    "{prefix}{branch}{label}: {} {} {:?} @{}:{}",
                    step.paces, unit, step.direction, step.pos.line, step.pos.column
                );
            }
            Self::Climax(c) => {
                let _ = writeln!(out, "{prefix}{branch}{label}: ClimaxStmt");
                Self::Bearing(&c.bearing).fmt_tree(out, &child_prefix, true, "bearing");
            }
            Self::Closing(c) => {
                let _ = writeln!(out, "{prefix}{branch}{label}: {:?}", c);
            }
        }
    }
}
