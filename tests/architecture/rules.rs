//! The architecture rules as data: one row per manifest, one row per source tree.

pub const PROJECT_PACKAGES: [&str; 9] = [
    "oxysol",
    "oxysol-audio",
    "oxysol-core",
    "oxysol-mcp",
    "oxysol-mst",
    "oxysol-music",
    "oxysol-snapshot",
    "oxysol-tui",
    "xtask",
];

/// What one section of one manifest may declare.
#[derive(Clone, Copy)]
pub enum SectionRule {
    /// Nothing is checked beyond the row's forbidden names.
    Unchecked,
    /// The section must not be declared.
    Empty,
    /// Only these dependencies may be declared.
    Allow(&'static [&'static str]),
}

/// The dependency rule of one workspace crate.
pub struct ManifestRule {
    pub manifest: &'static str,
    pub required: &'static [&'static str],
    pub optional: &'static [&'static str],
    pub publish_false: bool,
    pub dependencies: SectionRule,
    pub dev_dependencies: SectionRule,
    pub build_dependencies: SectionRule,
    /// Names no section of this manifest may declare.
    pub forbidden: &'static [&'static str],
    /// Names `[dependencies]` in addition may not declare.
    pub dependencies_forbidden: &'static [&'static str],
    pub dev_dependencies_forbidden: &'static [&'static str],
    pub build_dependencies_forbidden: &'static [&'static str],
}

/// The forbidden names of one source tree (or single source file).
pub struct SourceRule {
    pub path: &'static str,
    pub forbidden: &'static [&'static str],
}

const IO_TIME_PROCESS_PRINTING: [&str; 9] = [
    "std::fs",
    "std::io",
    "std::env",
    "std::time",
    "std::net",
    "std::process",
    "std::thread",
    "println!",
    "eprintln!",
];

pub const MANIFEST_RULES: [ManifestRule; 9] = [
    ManifestRule {
        manifest: "Cargo.toml",
        required: &["rusqlite"],
        optional: &["oxysol-snapshot", "oxysol-mcp"],
        publish_false: false,
        dependencies: SectionRule::Unchecked,
        dev_dependencies: SectionRule::Unchecked,
        build_dependencies: SectionRule::Unchecked,
        forbidden: &["oxysol-mst"],
        dependencies_forbidden: &["cpal", "oxysol-music"],
        dev_dependencies_forbidden: &["cpal", "oxysol-snapshot", "oxysol-mcp"],
        build_dependencies_forbidden: &["cpal", "oxysol-music", "oxysol-snapshot", "oxysol-mcp"],
    },
    ManifestRule {
        manifest: "crates/core/Cargo.toml",
        required: &[],
        optional: &[],
        publish_false: false,
        dependencies: SectionRule::Allow(&["serde", "thiserror"]),
        dev_dependencies: SectionRule::Unchecked,
        build_dependencies: SectionRule::Unchecked,
        forbidden: &[
            "oxysol-music",
            "oxysol-audio",
            "oxysol-mst",
            "oxysol-snapshot",
            "oxysol-mcp",
            "resvg",
        ],
        dependencies_forbidden: &[],
        dev_dependencies_forbidden: &[],
        build_dependencies_forbidden: &[],
    },
    ManifestRule {
        manifest: "crates/tui/Cargo.toml",
        required: &[],
        optional: &[],
        publish_false: false,
        dependencies: SectionRule::Unchecked,
        dev_dependencies: SectionRule::Unchecked,
        build_dependencies: SectionRule::Unchecked,
        forbidden: &[
            "oxysol-music",
            "oxysol-audio",
            "oxysol-mst",
            "oxysol-snapshot",
            "oxysol-mcp",
            "resvg",
        ],
        dependencies_forbidden: &[
            "oxysol",
            "oxysol-audio",
            "oxysol-music",
            "serde_json",
            "directories",
            "cpal",
            "midly",
            "rusqlite",
        ],
        dev_dependencies_forbidden: &[],
        build_dependencies_forbidden: &[],
    },
    ManifestRule {
        manifest: "crates/music/Cargo.toml",
        required: &[],
        optional: &[],
        publish_false: false,
        dependencies: SectionRule::Allow(&["midly", "serde", "thiserror"]),
        dev_dependencies: SectionRule::Empty,
        build_dependencies: SectionRule::Empty,
        forbidden: &["oxysol-mst", "oxysol-snapshot", "oxysol-mcp", "resvg"],
        dependencies_forbidden: &[],
        dev_dependencies_forbidden: &[],
        build_dependencies_forbidden: &[],
    },
    ManifestRule {
        manifest: "crates/audio/Cargo.toml",
        required: &[],
        optional: &["cpal"],
        publish_false: false,
        dependencies: SectionRule::Allow(&[
            "oxysol-music",
            "serde",
            "toml",
            "thiserror",
            "tracing",
            "cpal",
        ]),
        dev_dependencies: SectionRule::Empty,
        build_dependencies: SectionRule::Empty,
        forbidden: &["oxysol-mst", "oxysol-snapshot", "oxysol-mcp", "resvg"],
        dependencies_forbidden: &[],
        dev_dependencies_forbidden: &[],
        build_dependencies_forbidden: &[],
    },
    ManifestRule {
        manifest: "crates/mst/Cargo.toml",
        required: &[],
        optional: &[],
        publish_false: false,
        dependencies: SectionRule::Allow(&["oxysol-music", "midly", "thiserror"]),
        dev_dependencies: SectionRule::Empty,
        build_dependencies: SectionRule::Empty,
        forbidden: &["oxysol-snapshot", "oxysol-mcp", "resvg"],
        dependencies_forbidden: &[],
        dev_dependencies_forbidden: &[],
        build_dependencies_forbidden: &[],
    },
    ManifestRule {
        manifest: "dev/snapshot/Cargo.toml",
        required: &[],
        optional: &[],
        publish_false: true,
        dependencies: SectionRule::Allow(&["ratatui", "resvg", "thiserror"]),
        dev_dependencies: SectionRule::Unchecked,
        build_dependencies: SectionRule::Unchecked,
        forbidden: &PROJECT_PACKAGES,
        dependencies_forbidden: &[],
        dev_dependencies_forbidden: &[],
        build_dependencies_forbidden: &[],
    },
    ManifestRule {
        manifest: "dev/mcp-server/Cargo.toml",
        required: &[],
        optional: &[],
        publish_false: true,
        dependencies: SectionRule::Allow(&[
            "base64",
            "rmcp",
            "serde",
            "serde_json",
            "tempfile",
            "thiserror",
            "tokio",
        ]),
        dev_dependencies: SectionRule::Unchecked,
        build_dependencies: SectionRule::Unchecked,
        forbidden: &PROJECT_PACKAGES,
        dependencies_forbidden: &[],
        dev_dependencies_forbidden: &[],
        build_dependencies_forbidden: &[],
    },
    ManifestRule {
        manifest: "xtask/Cargo.toml",
        required: &[],
        optional: &["oxysol-snapshot"],
        publish_false: false,
        dependencies: SectionRule::Unchecked,
        dev_dependencies: SectionRule::Unchecked,
        build_dependencies: SectionRule::Unchecked,
        forbidden: &["oxysol-mcp"],
        dependencies_forbidden: &[],
        dev_dependencies_forbidden: &[],
        build_dependencies_forbidden: &[],
    },
];

pub const SOURCE_RULES: [SourceRule; 6] = [
    SourceRule {
        path: "crates/core/src",
        forbidden: &IO_TIME_PROCESS_PRINTING,
    },
    SourceRule {
        path: "crates/music/src",
        forbidden: &IO_TIME_PROCESS_PRINTING,
    },
    SourceRule {
        path: "crates/mst/src",
        forbidden: &IO_TIME_PROCESS_PRINTING,
    },
    SourceRule {
        path: "crates/audio/src",
        forbidden: &[
            "std::fs",
            "std::io",
            "std::env",
            "std::net",
            "std::process",
            "println!",
            "eprintln!",
        ],
    },
    SourceRule {
        path: "crates/core/src/lib.rs",
        forbidden: &["pub mod games"],
    },
    SourceRule {
        path: "src",
        forbidden: &["windows_subsystem", "AttachConsole", "AllocConsole"],
    },
];

/// `#[cfg(test)] mod name;` declarations whose file the test-file conventions
/// do not exclude (`"declaring file: mod name;"`), reported 2026-12-10 instead
/// of renamed; the enforcement test fails on any other such declaration.
pub const KNOWN_CFG_TEST_MOD_VIOLATIONS: [&str; 10] = [
    "crates/audio/src/lib.rs: mod test_support;",
    "crates/audio/src/player.rs: mod fake_device;",
    "crates/audio/src/player.rs: mod log_capture;",
    "crates/core/src/lib.rs: mod test_support;",
    "crates/core/src/solver/golf/mod.rs: mod exhaustive;",
    "crates/core/src/solver/klondike/mod.rs: mod exhaustive;",
    "crates/core/src/solver/yukon/mod.rs: mod exhaustive;",
    "crates/music/src/lib.rs: mod test_support;",
    "src/audio/mod.rs: mod genre_pieces;",
    "src/priority.rs: mod fake;",
];
