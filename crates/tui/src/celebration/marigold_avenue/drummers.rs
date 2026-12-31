//! The line of drummers: how many of them play and whose sticks are up.

pub(super) const ONE_FIRST_BEAT: [&str; 4] = [
    "                    ☻                    ",
    r"                   /█\                   ",
    "                  ╔═══╗                  ",
    "                  ║◊◊◊║                  ",
];
pub(super) const ONE_FIRST_BEAT_ASCII: [&str; 4] = [
    "                    @                    ",
    r"                   /#\                   ",
    "                  .---.                  ",
    "                  |***|                  ",
];
pub(super) const ONE_SECOND_BEAT: [&str; 4] = [
    r"                  \ ☻ /                  ",
    r"                   \█/                   ",
    "                  ╔═══╗                  ",
    "                  ║◊◊◊║                  ",
];
pub(super) const ONE_SECOND_BEAT_ASCII: [&str; 4] = [
    r"                  \ @ /                  ",
    r"                   \#/                   ",
    "                  .---.                  ",
    "                  |***|                  ",
];
pub(super) const THREE_FIRST_BEAT: [&str; 4] = [
    r"          \ ☻ /     ☻     \ ☻ /          ",
    r"           \█/     /█\     \█/           ",
    "          ╔═══╗   ╔═══╗   ╔═══╗          ",
    "          ║◊◊◊║   ║◊◊◊║   ║◊◊◊║          ",
];
pub(super) const THREE_FIRST_BEAT_ASCII: [&str; 4] = [
    r"          \ @ /     @     \ @ /          ",
    r"           \#/     /#\     \#/           ",
    "          .---.   .---.   .---.          ",
    "          |***|   |***|   |***|          ",
];
pub(super) const THREE_SECOND_BEAT: [&str; 4] = [
    r"            ☻     \ ☻ /     ☻            ",
    r"           /█\     \█/     /█\           ",
    "          ╔═══╗   ╔═══╗   ╔═══╗          ",
    "          ║◊◊◊║   ║◊◊◊║   ║◊◊◊║          ",
];
pub(super) const THREE_SECOND_BEAT_ASCII: [&str; 4] = [
    r"            @     \ @ /     @            ",
    r"           /#\     \#/     /#\           ",
    "          .---.   .---.   .---.          ",
    "          |***|   |***|   |***|          ",
];
pub(super) const FIVE_FIRST_BEAT: [&str; 4] = [
    r"  \ ☻ /     ☻     \ ☻ /     ☻     \ ☻ /  ",
    r"   \█/     /█\     \█/     /█\     \█/   ",
    "  ╔═══╗   ╔═══╗   ╔═══╗   ╔═══╗   ╔═══╗  ",
    "  ║◊◊◊║   ║◊◊◊║   ║◊◊◊║   ║◊◊◊║   ║◊◊◊║  ",
];
pub(super) const FIVE_FIRST_BEAT_ASCII: [&str; 4] = [
    r"  \ @ /     @     \ @ /     @     \ @ /  ",
    r"   \#/     /#\     \#/     /#\     \#/   ",
    "  .---.   .---.   .---.   .---.   .---.  ",
    "  |***|   |***|   |***|   |***|   |***|  ",
];
pub(super) const FIVE_SECOND_BEAT: [&str; 4] = [
    r"    ☻     \ ☻ /     ☻     \ ☻ /     ☻    ",
    r"   /█\     \█/     /█\     \█/     /█\   ",
    "  ╔═══╗   ╔═══╗   ╔═══╗   ╔═══╗   ╔═══╗  ",
    "  ║◊◊◊║   ║◊◊◊║   ║◊◊◊║   ║◊◊◊║   ║◊◊◊║  ",
];
pub(super) const FIVE_SECOND_BEAT_ASCII: [&str; 4] = [
    r"    @     \ @ /     @     \ @ /     @    ",
    r"   /#\     \#/     /#\     \#/     /#\   ",
    "  .---.   .---.   .---.   .---.   .---.  ",
    "  |***|   |***|   |***|   |***|   |***|  ",
];
pub(super) const ALL_UP: [&str; 4] = [
    r"  \ ☻ /   \ ☻ /   \ ☻ /   \ ☻ /   \ ☻ /  ",
    r"   \█/     \█/     \█/     \█/     \█/   ",
    "  ╔═══╗   ╔═══╗   ╔═══╗   ╔═══╗   ╔═══╗  ",
    "  ║◊◊◊║   ║◊◊◊║   ║◊◊◊║   ║◊◊◊║   ║◊◊◊║  ",
];
pub(super) const ALL_UP_ASCII: [&str; 4] = [
    r"  \ @ /   \ @ /   \ @ /   \ @ /   \ @ /  ",
    r"   \#/     \#/     \#/     \#/     \#/   ",
    "  .---.   .---.   .---.   .---.   .---.  ",
    "  |***|   |***|   |***|   |***|   |***|  ",
];
