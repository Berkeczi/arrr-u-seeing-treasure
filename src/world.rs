use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementDirection {
    North,
    South,
    East,
    West,
}

impl MovementDirection {
    const fn delta(self) -> (i64, i64) {
        match self {
            Self::North => (0, 1),
            Self::South => (0, -1),
            Self::East => (1, 0),
            Self::West => (-1, 0),
        }
    }

    const fn trail_glyph(self) -> char {
        match self {
            Self::East | Self::West => '-',
            Self::North | Self::South => '|',
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldPosition {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovementStep {
    pub direction: MovementDirection,
    pub distance: i64,
    pub position: WorldPosition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for WorldError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}:{}: error: {}",
            self.line, self.column, self.message
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    const ORIGIN: Self = Self { x: 0, y: 0 };

    fn moved(
        self,
        direction: MovementDirection,
        position: WorldPosition,
    ) -> Result<Self, WorldError> {
        let (dx, dy) = direction.delta();
        let x = self
            .x
            .checked_add(dx)
            .ok_or_else(|| error(position, "route exceeds the supported coordinate range"))?;
        let y = self
            .y
            .checked_add(dy)
            .ok_or_else(|| error(position, "route exceeds the supported coordinate range"))?;
        Ok(Self { x, y })
    }
}

#[derive(Debug, Clone)]
struct Landmark {
    name: String,
    point: Point,
    glyph: char,
}

const LANDMARK_GLYPHS: [char; 10] = ['^', 'T', 'H', '#', '&', '*', '+', '%', '$', '?'];

#[derive(Debug)]
pub struct World {
    island_name: String,
    landing: MovementDirection,
    current: Point,
    landmarks: Vec<Landmark>,
    trail: BTreeMap<Point, char>,
    treasure: Option<Point>,
}

impl World {
    pub fn new(island_name: String, landing: MovementDirection) -> Self {
        Self {
            island_name,
            landing,
            current: Point::ORIGIN,
            landmarks: Vec::new(),
            trail: BTreeMap::new(),
            treasure: None,
        }
    }

    pub fn march_to_landmark(
        &mut self,
        name: &str,
        position: WorldPosition,
        steps: &[MovementStep],
    ) -> Result<(), WorldError> {
        self.ensure_new_landmark_name(name, position)?;
        if self.landmarks.len() == LANDMARK_GLYPHS.len() {
            return Err(error(position, "the map supports at most 10 landmarks"));
        }

        let (destination, trail) = self.route(steps)?;
        self.trail.extend(trail);
        self.current = destination;
        self.landmarks.push(Landmark {
            name: name.to_owned(),
            point: destination,
            glyph: LANDMARK_GLYPHS[self.landmarks.len()],
        });
        Ok(())
    }

    pub fn place_sighting(
        &mut self,
        name: &str,
        position: WorldPosition,
        steps: &[MovementStep],
    ) -> Result<(), WorldError> {
        self.ensure_new_landmark_name(name, position)?;
        if self.landmarks.len() == LANDMARK_GLYPHS.len() {
            return Err(error(position, "the map supports at most 10 landmarks"));
        }

        let destination = self.offset(self.current, steps)?;
        self.ensure_land(destination, position)?;
        self.ensure_empty_landmark_position(destination, position)?;
        self.landmarks.push(Landmark {
            name: name.to_owned(),
            point: destination,
            glyph: LANDMARK_GLYPHS[self.landmarks.len()],
        });
        Ok(())
    }

    pub fn bury_treasure(&mut self, steps: &[MovementStep]) -> Result<(), WorldError> {
        if self.treasure.is_some() {
            return Err(error(
                steps
                    .first()
                    .map_or(WorldPosition { line: 1, column: 1 }, |s| s.position),
                "treasure has already been buried",
            ));
        }
        let (destination, trail) = self.route(steps)?;
        self.trail.extend(trail);
        self.current = destination;
        self.treasure = Some(destination);
        Ok(())
    }

    fn ensure_new_landmark_name(
        &self,
        name: &str,
        position: WorldPosition,
    ) -> Result<(), WorldError> {
        if name == self.island_name || self.landmarks.iter().any(|landmark| landmark.name == name) {
            return Err(error(position, format!("duplicate landmark name {name:?}")));
        }
        Ok(())
    }

    fn route(&self, steps: &[MovementStep]) -> Result<(Point, BTreeMap<Point, char>), WorldError> {
        let mut current = self.current;
        let mut trail = BTreeMap::new();

        for step in steps {
            if step.distance < 1 {
                return Err(error(
                    step.position,
                    "a march or bearing must be at least 1 pace",
                ));
            }
            let glyph = step.direction.trail_glyph();
            if current != Point::ORIGIN {
                trail.insert(current, glyph);
            }
            for _ in 0..step.distance {
                let next = current.moved(step.direction, step.position)?;
                self.ensure_land(next, step.position)?;
                if next == Point::ORIGIN {
                    return Err(error(
                        step.position,
                        "route cannot revisit the starting shore",
                    ));
                }
                if self.trail.contains_key(&next) || trail.contains_key(&next) {
                    return Err(error(
                        step.position,
                        "route cannot revisit an existing trail",
                    ));
                }
                if self.landmarks.iter().any(|landmark| landmark.point == next) {
                    return Err(error(step.position, "route is blocked by a landmark"));
                }
                current = next;
                trail.insert(current, glyph);
            }
        }

        Ok((current, trail))
    }

    fn offset(&self, mut point: Point, steps: &[MovementStep]) -> Result<Point, WorldError> {
        for step in steps {
            if step.distance < 1 {
                return Err(error(
                    step.position,
                    "a march or bearing must be at least 1 pace",
                ));
            }
            for _ in 0..step.distance {
                point = point.moved(step.direction, step.position)?;
                self.ensure_land(point, step.position)?;
            }
        }
        Ok(point)
    }

    fn ensure_land(&self, point: Point, position: WorldPosition) -> Result<(), WorldError> {
        let on_land = match self.landing {
            MovementDirection::West => point.x >= 0,
            MovementDirection::East => point.x <= 0,
            MovementDirection::North => point.y <= 0,
            MovementDirection::South => point.y >= 0,
        };
        if on_land {
            Ok(())
        } else {
            Err(error(position, "location lies in the sea"))
        }
    }

    fn ensure_empty_landmark_position(
        &self,
        point: Point,
        position: WorldPosition,
    ) -> Result<(), WorldError> {
        if point == Point::ORIGIN {
            return Err(error(
                position,
                "sighting cannot be placed on the starting shore",
            ));
        }
        if self.trail.contains_key(&point) {
            return Err(error(position, "sighting cannot be placed on the trail"));
        }
        if self
            .landmarks
            .iter()
            .any(|landmark| landmark.point == point)
        {
            return Err(error(position, "landmarks cannot share a coordinate"));
        }
        if self.treasure == Some(point) {
            return Err(error(position, "sighting cannot be placed on the treasure"));
        }
        Ok(())
    }

    pub fn render(&self) -> Result<String, WorldError> {
        let origin = WorldPosition { line: 1, column: 1 };
        let mut points = vec![Point::ORIGIN];
        points.extend(self.trail.keys().copied());
        points.extend(self.landmarks.iter().map(|landmark| landmark.point));
        if let Some(treasure) = self.treasure {
            points.push(treasure);
        }

        let min_x = points.iter().map(|point| point.x).min().unwrap_or(0);
        let max_x = points.iter().map(|point| point.x).max().unwrap_or(0);
        let min_y = points.iter().map(|point| point.y).min().unwrap_or(0);
        let max_y = points.iter().map(|point| point.y).max().unwrap_or(0);

        let (land_left, land_right) = match self.landing {
            MovementDirection::West => (
                0,
                max_x
                    .checked_add(2)
                    .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
            ),
            MovementDirection::East => (
                min_x
                    .checked_sub(2)
                    .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
                0,
            ),
            MovementDirection::North | MovementDirection::South => (
                min_x
                    .checked_sub(2)
                    .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
                max_x
                    .checked_add(2)
                    .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
            ),
        };
        let (land_top, land_bottom) = match self.landing {
            MovementDirection::North => (
                0,
                min_y
                    .checked_sub(2)
                    .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
            ),
            MovementDirection::South => (
                max_y
                    .checked_add(2)
                    .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
                0,
            ),
            MovementDirection::West | MovementDirection::East => (
                max_y
                    .checked_add(2)
                    .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
                min_y
                    .checked_sub(2)
                    .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
            ),
        };

        let left = match self.landing {
            MovementDirection::West => -2,
            _ => land_left
                .checked_sub(2)
                .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
        };
        let right = match self.landing {
            MovementDirection::East => 2,
            _ => land_right
                .checked_add(2)
                .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
        };
        let top = match self.landing {
            MovementDirection::North => 2,
            _ => land_top
                .checked_add(2)
                .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
        };
        let bottom = match self.landing {
            MovementDirection::South => -2,
            _ => land_bottom
                .checked_sub(2)
                .ok_or_else(|| error(origin, "chart exceeds coordinate range"))?,
        };

        let width = dimension(left, right, origin)?;
        let height = dimension(bottom, top, origin)?;
        let mut grid = vec![vec!['~'; width]; height];

        for y in land_bottom..=land_top {
            let row = row_index(top, y, origin)?;
            for x in land_left..=land_right {
                let column = column_index(left, x, origin)?;
                grid[row][column] = '.';
            }
        }

        for (point, glyph) in &self.trail {
            grid[row_index(top, point.y, origin)?][column_index(left, point.x, origin)?] = *glyph;
        }
        for landmark in &self.landmarks {
            grid[row_index(top, landmark.point.y, origin)?]
                [column_index(left, landmark.point.x, origin)?] = landmark.glyph;
        }
        grid[row_index(top, 0, origin)?][column_index(left, 0, origin)?] = '@';
        if let Some(treasure) = self.treasure {
            grid[row_index(top, treasure.y, origin)?][column_index(left, treasure.x, origin)?] =
                'X';
        }

        let frame = format!("+{}+", "-".repeat(width));
        let title = self.island_name.to_uppercase();
        let title_padding = frame
            .len()
            .saturating_sub(title.chars().count())
            .div_ceil(2);
        let mut output = format!("{}{}\n{frame}\n", " ".repeat(title_padding), title);
        for row in grid {
            output.push('|');
            output.extend(row);
            output.push_str("|\n");
        }
        output.push_str(&format!("{frame}\nLegend:\n"));
        output.push_str(&self.render_legend());
        Ok(output)
    }

    fn render_legend(&self) -> String {
        let coast = match self.landing {
            MovementDirection::North => "North",
            MovementDirection::South => "South",
            MovementDirection::East => "East",
            MovementDirection::West => "West",
        };
        let mut items = vec![
            "  ~  Sea".to_owned(),
            "  .  Sand".to_owned(),
            format!("  @  {coast} Shore"),
        ];
        items.extend(
            self.landmarks
                .iter()
                .map(|landmark| format!("  {}  {}", landmark.glyph, landmark.name)),
        );
        items.push("  -  Trail (-/|)".to_owned());
        items.push("  X  Treasure".to_owned());

        let column_widths = [0, 1, 2].map(|column| {
            let content_width = items
                .iter()
                .skip(column)
                .step_by(3)
                .map(String::len)
                .max()
                .unwrap_or(0);
            content_width.max(20) + if content_width > 20 { 2 } else { 0 }
        });
        let mut output = String::new();
        for row in items.chunks(3) {
            for (column, item) in row.iter().enumerate() {
                if column + 1 == row.len() {
                    output.push_str(item);
                } else {
                    output.push_str(&format!("{item:<width$}", width = column_widths[column]));
                }
            }
            output.push('\n');
        }
        output
    }
}

fn dimension(minimum: i64, maximum: i64, position: WorldPosition) -> Result<usize, WorldError> {
    let length = maximum
        .checked_sub(minimum)
        .and_then(|length| length.checked_add(1))
        .ok_or_else(|| error(position, "chart exceeds coordinate range"))?;
    usize::try_from(length).map_err(|_| error(position, "chart exceeds supported dimensions"))
}

fn row_index(top: i64, coordinate: i64, position: WorldPosition) -> Result<usize, WorldError> {
    let index = top
        .checked_sub(coordinate)
        .ok_or_else(|| error(position, "chart exceeds coordinate range"))?;
    usize::try_from(index).map_err(|_| error(position, "chart exceeds supported dimensions"))
}

fn column_index(left: i64, coordinate: i64, position: WorldPosition) -> Result<usize, WorldError> {
    let index = coordinate
        .checked_sub(left)
        .ok_or_else(|| error(position, "chart exceeds coordinate range"))?;
    usize::try_from(index).map_err(|_| error(position, "chart exceeds supported dimensions"))
}

fn error(position: WorldPosition, message: impl Into<String>) -> WorldError {
    WorldError {
        line: position.line,
        column: position.column,
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::{MovementDirection, MovementStep, World, WorldPosition};

    fn pos(line: usize, column: usize) -> WorldPosition {
        WorldPosition { line, column }
    }

    fn step(direction: MovementDirection, distance: i64) -> MovementStep {
        MovementStep {
            direction,
            distance,
            position: pos(1, 1),
        }
    }

    #[test]
    fn renders_the_documented_example() {
        let mut world = World::new("Isla de Muerta".to_owned(), MovementDirection::West);
        world
            .march_to_landmark(
                "Mount Ignis",
                pos(3, 30),
                &[step(MovementDirection::East, 5)],
            )
            .unwrap();
        world
            .place_sighting("Lone Palm", pos(4, 5), &[step(MovementDirection::North, 2)])
            .unwrap();
        world
            .place_sighting(
                "Skull Rock",
                pos(5, 5),
                &[
                    step(MovementDirection::South, 1),
                    step(MovementDirection::East, 1),
                ],
            )
            .unwrap();
        world
            .march_to_landmark(
                "Jaguar Temple",
                pos(6, 30),
                &[step(MovementDirection::East, 4)],
            )
            .unwrap();
        world
            .place_sighting(
                "Sunken Altar",
                pos(7, 5),
                &[step(MovementDirection::North, 2)],
            )
            .unwrap();
        world
            .bury_treasure(&[
                step(MovementDirection::South, 3),
                step(MovementDirection::East, 3),
            ])
            .unwrap();

        let rendered = world.render().unwrap();
        let expected = concat!(
            "    ISLA DE MUERTA\n",
            "+-------------------+\n",
            "|~~~~~~~~~~~~~~~~~~~|\n",
            "|~~~~~~~~~~~~~~~~~~~|\n",
            "|~~...............~~|\n",
            "|~~...............~~|\n",
            "|~~.....T...&.....~~|\n",
            "|~~...............~~|\n",
            "|~~@----^---#.....~~|\n",
            "|~~......H..|.....~~|\n",
            "|~~.........|.....~~|\n",
            "|~~.........---X..~~|\n",
            "|~~...............~~|\n",
            "|~~...............~~|\n",
            "|~~~~~~~~~~~~~~~~~~~|\n",
            "|~~~~~~~~~~~~~~~~~~~|\n",
            "+-------------------+\n",
            "Legend:\n",
            "  ~  Sea              .  Sand             @  West Shore\n",
            "  ^  Mount Ignis      T  Lone Palm        H  Skull Rock\n",
            "  #  Jaguar Temple    &  Sunken Altar     -  Trail (-/|)\n",
            "  X  Treasure\n",
        );
        assert_eq!(rendered, expected);
    }

    #[test]
    fn rejects_sightings_in_the_sea_and_duplicate_names() {
        let mut world = World::new("Isla".to_owned(), MovementDirection::West);
        world
            .march_to_landmark("Hill", pos(2, 1), &[step(MovementDirection::East, 2)])
            .unwrap();

        let sea_err = world
            .place_sighting("Below", pos(3, 1), &[step(MovementDirection::West, 3)])
            .unwrap_err();
        assert_eq!(sea_err.message, "location lies in the sea");

        let dup_err = world
            .march_to_landmark("Hill", pos(4, 1), &[step(MovementDirection::East, 1)])
            .unwrap_err();
        assert_eq!(dup_err.message, "duplicate landmark name \"Hill\"");
    }

    #[test]
    fn rejects_marches_toward_the_landing_sea_for_each_coast() {
        for landing in [
            MovementDirection::West,
            MovementDirection::East,
            MovementDirection::North,
            MovementDirection::South,
        ] {
            let mut world = World::new("Isla".to_owned(), landing);
            let error = world.bury_treasure(&[step(landing, 1)]).unwrap_err();
            assert_eq!(error.message, "location lies in the sea");
        }
    }

    #[test]
    fn enforces_the_ten_landmark_limit() {
        let mut world = World::new("Isla".to_owned(), MovementDirection::West);
        for index in 0..10 {
            world
                .march_to_landmark(
                    &format!("Landmark {index}"),
                    pos(index + 2, 1),
                    &[step(MovementDirection::East, 1)],
                )
                .unwrap();
        }
        let error = world
            .march_to_landmark(
                "Landmark 10",
                pos(12, 1),
                &[step(MovementDirection::East, 1)],
            )
            .unwrap_err();
        assert_eq!(error.message, "the map supports at most 10 landmarks");
    }

    #[test]
    fn a_turn_uses_the_most_recent_trail_direction() {
        let mut world = World::new("Isla".to_owned(), MovementDirection::West);
        world
            .bury_treasure(&[
                step(MovementDirection::East, 1),
                step(MovementDirection::South, 1),
            ])
            .unwrap();
        let chart = world.render().unwrap();
        assert!(chart.contains("|~~@|..~~|"));
    }

    #[test]
    fn renders_shore_against_the_correct_coast_for_each_landing() {
        for (landing, movement) in [
            (MovementDirection::West, MovementDirection::East),
            (MovementDirection::East, MovementDirection::West),
            (MovementDirection::North, MovementDirection::South),
            (MovementDirection::South, MovementDirection::North),
        ] {
            let mut world = World::new("Isla".to_owned(), landing);
            world.bury_treasure(&[step(movement, 2)]).unwrap();
            let chart = world.render().unwrap();
            let rows = chart
                .lines()
                .skip(2)
                .take_while(|line| !line.starts_with('+'))
                .map(|line| &line[1..line.len() - 1])
                .collect::<Vec<_>>();
            let shore_row = rows
                .iter()
                .position(|row| row.contains('@'))
                .expect("rendered chart contains the shore");
            let shore_column = rows[shore_row]
                .chars()
                .position(|cell| cell == '@')
                .unwrap();
            match landing {
                MovementDirection::West => assert_eq!(shore_column, 2),
                MovementDirection::East => assert_eq!(shore_column, rows[0].chars().count() - 3),
                MovementDirection::North => assert_eq!(shore_row, 2),
                MovementDirection::South => assert_eq!(shore_row, rows.len() - 3),
            }
        }
    }

    #[test]
    fn legend_columns_expand_for_long_landmark_names() {
        let mut world = World::new("Isla".to_owned(), MovementDirection::West);
        world
            .march_to_landmark(
                "An Incredibly Long Landmark Name",
                pos(2, 1),
                &[step(MovementDirection::East, 1)],
            )
            .unwrap();
        world
            .bury_treasure(&[step(MovementDirection::East, 1)])
            .unwrap();
        let chart = world.render().unwrap();
        assert!(chart.contains("  ^  An Incredibly Long Landmark Name    -  Trail (-/|)"));
    }
}
