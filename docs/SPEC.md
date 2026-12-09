# Arrr! U Seeing Treasure? — Language Specification

## 1. Overview

Arrr! U Seeing Treasure? (`RUST`) is a declarative, narrative language for
describing a route across an island to buried treasure. A scroll names the
landing coast and island, describes reached waypoints and nearby landmarks,
then gives the final route to the treasure.

## 2. Lexical Structure

- **Whitespace:** Exactly one space or newline separates adjacent tokens; a
  CRLF line ending counts as one newline. Tabs and repeated whitespace between
  tokens are not permitted. Leading and trailing whitespace is ignored.
  Newlines may also separate tokens within a phrase or statement.
- **Case and phrases:** Keywords are case-sensitive and use the exact spelling
  in the grammar. The route keyword is `March`. Multi-word keywords such as
  `Land on the` and `from there` contain exactly one space or newline between
  their words.
- **Folklore comments:** A sentence is text starting with a capital letter and
  ending at a period outside a quoted string. A sentence containing `tell` or
  `tells` as a standalone ASCII word outside quoted strings is a comment and is
  ignored. The marker is case-insensitive and may occur anywhere in the
  sentence. Other sentences on the same line remain part of the scroll. The
  marker must begin at the start of the input, follow whitespace, or follow a
  period or exclamation mark; it must end at the end of the input, whitespace,
  a period, or an exclamation mark. It is therefore not recognized when
  adjacent to a comma or other punctuation. Markers inside quoted strings are
  ignored.
- **Strings:** Island and landmark names are nonempty text inside double
  quotes. Strings may span lines and have no escape syntax; the next double
  quote ends the string.
- **Numbers:** Pace counts are unsigned decimal integers. `0` is valid
  lexically but invalid semantically; multi-digit counts cannot start with
  `0`.
- **Punctuation:** The setting sentence, each march, and the final sighting
  end with a period; the closing phrase ends with an exclamation mark.
  Sightings in a `from there` list are separated by commas. Punctuation must
  be attached directly to the preceding token with no intervening whitespace.

## 3. Formal Grammar

The grammar uses simple BNF. Quoted phrases are exact
terminals. Adjacent tokens are separated by the whitespace described above,
except where punctuation attaches directly to the preceding token.
`<number>` is `0` or a nonzero digit followed by zero or more
digits; `<string>` is nonempty text in double quotes. `<one>` is
the number `1`; `<other_number>` is any number other than `1`. Zero is
rejected. Folklore comments are ignored and are not part of the grammar.

```bnf
<program> ::= <setting_stmt> <waypoint_list> <climax_stmt> <closing_stmt>

<waypoint_list> ::= <waypoint_block> <waypoint_list>
                  | ε

<setting_stmt> ::= "Land on the" <direction> "shore of" <string> "and begin your search."

<waypoint_block> ::= "March" <bearing> "to find" <string> <waypoint_continuation>

<waypoint_continuation> ::= "."
                          | "from there" <sighting_list>

<sighting_list> ::= <sighting_stmt> "."
                  | <sighting_stmt> "," <sighting_list>

<sighting_stmt> ::= <string> "lies" <bearing>
                  | "the" <string> "lies" <bearing>

<climax_stmt> ::= "March" <bearing> "."

<closing_stmt> ::= "X marks the spot!"

<bearing> ::= <step>
            | <step> "and" <step>

<step> ::= <one> "pace" <direction>
         | <other_number> "paces" <direction>

<direction> ::= "north"
              | "south"
              | "east"
              | "west"
```

## 4. Semantics and Chart

- **Directions and route:** The starting shore is the origin. East increases
  the column, south increases the row, west decreases the column, and north
  decreases the row. Each `March` advances the route from its current endpoint
  through one or two steps. A two-step compound bearing must combine
  perpendicular directions (it cannot repeat or oppose the first direction).
  The endpoint of a waypoint march is a reached landmark.
- **Sightings:** Each sighting places a landmark at the offset described by
  its bearing from the latest reached waypoint. A sighting does not move the
  route or draw a trail.
- **Pace counts:** Every step must be at least one pace. Use `1 pace` for a
  count of one and `N paces` for every other count.
- **Names and landmark limit:** Island and landmark names must be unique.
  There can be at most ten landmarks.
- **Land and collisions:** The route and sightings must remain on land. A
  route cannot revisit the starting shore or its existing trail, nor pass
  through a landmark. A sighting cannot be placed on the starting shore,
  trail, or another landmark. Treasure cannot be placed on the starting
  shore, trail, or a landmark.
- **Chart bounds:** The chart includes the starting shore, treasure, all
  landmarks, and every route position. It is sized to contain them all. The
  landing edge has a two-cell sea border and no sand padding; every other edge
  has two cells of sand and a two-cell sea border outside the chart contents.
- **Rendering:** The island name is uppercased and centered above the chart.
  The frame surrounds a grid of sea (`~`) and sand (`.`). The shore is `@`;
  landmarks receive, in order of appearance, the glyphs `^`, `T`, `H`, `#`,
  `&`, `*`, `+`, `%`, `$`, and `?`; the trail is `-` for east/west or `|` for
  north/south; and treasure is `X`. At a turn, the most recently drawn trail
  segment determines the glyph at the shared position. A legend follows the
  chart.

## 5. Example

```text
Souls of the dead tell that this place is treacherous.
Land on the west shore of "Isla de Muerta" and begin your search.
March 5 paces east to find "Mount Ignis" from there
the "Lone Palm" lies 2 paces north,
the "Skull Rock" lies 1 pace south and 1 pace east.
March 4 paces east to find "Jaguar Temple" from there
the "Sunken Altar" lies 2 paces north.
March 3 paces south and 3 paces east.
X marks the spot!
```

This scroll places the starting shore at `(0, 0)`, reaches `"Mount Ignis"` at
`(5, 0)`, then reaches `"Jaguar Temple"` at `(9, 0)`. Sightings are offset from
their waypoint without changing the route position. The final march ends at
`(12, 3)`, where the treasure is buried.

```text
    ISLA DE MUERTA
+-------------------+
|~~~~~~~~~~~~~~~~~~~|
|~~~~~~~~~~~~~~~~~~~|
|~~...............~~|
|~~...............~~|
|~~.....T...&.....~~|
|~~...............~~|
|~~@----^---#.....~~|
|~~......H..|.....~~|
|~~.........|.....~~|
|~~.........---X..~~|
|~~...............~~|
|~~...............~~|
|~~~~~~~~~~~~~~~~~~~|
|~~~~~~~~~~~~~~~~~~~|
+-------------------+
Legend:
  ~  Sea              .  Sand             @  West Shore
  ^  Mount Ignis      T  Lone Palm        H  Skull Rock
  #  Jaguar Temple    &  Sunken Altar     -  Trail (-/|)
  X  Treasure
```