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

/// The project edges `AGENTS.md` allows, per package (dev-dependencies and
/// optional feature-gated edges included); any other project edge is an error.
pub const PROJECT_EDGES: [(&str, &[&str]); 9] = [
    (
        "oxysol",
        &[
            "oxysol-tui",
            "oxysol-core",
            "oxysol-audio",
            "oxysol-music",
            "oxysol-snapshot",
        ],
    ),
    ("oxysol-tui", &["oxysol-core"]),
    ("oxysol-core", &[]),
    ("oxysol-music", &[]),
    ("oxysol-audio", &["oxysol-music"]),
    ("oxysol-mst", &["oxysol-music"]),
    ("oxysol-snapshot", &[]),
    ("oxysol-mcp", &[]),
    (
        "xtask",
        &[
            "oxysol-audio",
            "oxysol-mst",
            "oxysol-music",
            "oxysol-core",
            "oxysol-tui",
            "oxysol-snapshot",
        ],
    ),
];

/// What one section of one manifest may declare.
#[derive(Clone, Copy)]
pub enum SectionRule {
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
    /// Dependencies that must declare `default-features = false`.
    pub without_default_features: &'static [&'static str],
    /// `(feature, entry)` pairs the feature must enable (e.g. `"dep:oxysol-snapshot"`).
    pub features_contain: &'static [(&'static str, &'static str)],
    /// `(dependency, feature entry)` pairs that dependency must not enable
    /// through its own `features` list.
    pub dep_feature_forbidden: &'static [(&'static str, &'static str)],
    /// Feature entries no feature of this package may contain.
    pub feature_forbidden_entries: &'static [&'static str],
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
    /// Members of grouped `std::{...}` imports that are forbidden here.
    pub grouped_forbidden: &'static [&'static str],
}

const IO_TIME_PROCESS_PRINTING: [&str; 13] = [
    "std::fs",
    "std::io",
    "std::env",
    "std::time",
    "std::net",
    "std::process",
    "std::thread",
    "println!",
    "eprintln!",
    "print!",
    "eprint!",
    "ratatui",
    "crossterm",
];

const GROUPED_IO_TIME_PROCESS: [&str; 7] = ["fs", "io", "env", "time", "net", "process", "thread"];

const GROUPED_FS_ENV_NET_PROCESS: [&str; 4] = ["fs", "env", "net", "process"];

/// Every tui file allowed to mention `Color::` outside `theme/` (the rule's
/// scope), each with the reason it needs the raw color.
pub const RAW_COLOR_EXEMPT_FILES: [(&str, &str); 2] = [
    (
        "crates/tui/src/widgets/moves.rs",
        "matches a theme Rgb triple out to (r, g, b); it constructs no color",
    ),
    (
        "crates/tui/src/widgets/language_picker/draw.rs",
        "draws locale flag artwork from raw RGB pixels; resolves them through \
         theme::palette::swatch with Color::White as the Ansi16 fallback",
    ),
];

pub const MANIFEST_RULES: [ManifestRule; 9] = [
    ManifestRule {
        manifest: "Cargo.toml",
        required: &["rusqlite", "oxysol-tui", "oxysol-core", "oxysol-audio"],
        optional: &["oxysol-snapshot"],
        without_default_features: &[],
        dep_feature_forbidden: &[],
        feature_forbidden_entries: &[],
        features_contain: &[("dev-bridge", "dep:oxysol-snapshot")],
        publish_false: false,
        dependencies: SectionRule::Allow(&[
            "oxysol-audio",
            "oxysol-core",
            "oxysol-snapshot",
            "oxysol-tui",
            "arboard",
            "directories",
            "rusqlite",
            "serde",
            "serde_json",
            "thiserror",
            "time",
            "toml",
            "tracing",
            "tracing-subscriber",
        ]),
        dev_dependencies: SectionRule::Allow(&["midly", "oxysol-music", "ratatui", "tempfile"]),
        build_dependencies: SectionRule::Allow(&["toml", "winresource"]),
        forbidden: &["oxysol-mst", "oxysol-mcp"],
        dependencies_forbidden: &["cpal", "oxysol-music"],
        dev_dependencies_forbidden: &["cpal", "oxysol-snapshot", "oxysol-mcp"],
        build_dependencies_forbidden: &["cpal", "oxysol-music", "oxysol-snapshot", "oxysol-mcp"],
    },
    ManifestRule {
        manifest: "crates/core/Cargo.toml",
        required: &[],
        optional: &[],
        without_default_features: &[],
        dep_feature_forbidden: &[],
        feature_forbidden_entries: &[],
        features_contain: &[],
        publish_false: false,
        dependencies: SectionRule::Allow(&["serde", "thiserror"]),
        dev_dependencies: SectionRule::Allow(&["serde_json"]),
        build_dependencies: SectionRule::Empty,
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
        required: &["oxysol-core"],
        optional: &[],
        without_default_features: &[],
        dep_feature_forbidden: &[],
        feature_forbidden_entries: &[],
        features_contain: &[],
        publish_false: false,
        dependencies: SectionRule::Allow(&[
            "oxysol-core",
            "ratatui",
            "serde",
            "thiserror",
            "toml",
            "tracing",
        ]),
        dev_dependencies: SectionRule::Empty,
        build_dependencies: SectionRule::Empty,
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
        manifest: "crates/music/Cargo.toml",
        required: &[],
        optional: &[],
        without_default_features: &[],
        dep_feature_forbidden: &[],
        feature_forbidden_entries: &[],
        features_contain: &[],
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
        required: &["oxysol-music"],
        optional: &["cpal"],
        without_default_features: &[],
        dep_feature_forbidden: &[],
        feature_forbidden_entries: &[],
        features_contain: &[],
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
        required: &["oxysol-music"],
        optional: &[],
        without_default_features: &[],
        dep_feature_forbidden: &[],
        feature_forbidden_entries: &[],
        features_contain: &[],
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
        without_default_features: &[],
        dep_feature_forbidden: &[],
        feature_forbidden_entries: &[],
        features_contain: &[],
        publish_false: true,
        dependencies: SectionRule::Allow(&["ratatui", "resvg", "thiserror"]),
        dev_dependencies: SectionRule::Empty,
        build_dependencies: SectionRule::Empty,
        forbidden: &PROJECT_PACKAGES,
        dependencies_forbidden: &[],
        dev_dependencies_forbidden: &[],
        build_dependencies_forbidden: &[],
    },
    ManifestRule {
        manifest: "dev/mcp-server/Cargo.toml",
        required: &[],
        optional: &[],
        without_default_features: &[],
        dep_feature_forbidden: &[],
        feature_forbidden_entries: &[],
        features_contain: &[],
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
        dev_dependencies: SectionRule::Empty,
        build_dependencies: SectionRule::Empty,
        forbidden: &PROJECT_PACKAGES,
        dependencies_forbidden: &[],
        dev_dependencies_forbidden: &[],
        build_dependencies_forbidden: &[],
    },
    ManifestRule {
        manifest: "xtask/Cargo.toml",
        required: &["oxysol-audio"],
        optional: &["oxysol-core", "oxysol-snapshot", "oxysol-tui", "ratatui"],
        without_default_features: &["oxysol-audio"],
        dep_feature_forbidden: &[
            ("oxysol-audio", "device"),
            ("oxysol-audio", "oxysol-audio/device"),
        ],
        feature_forbidden_entries: &["oxysol-audio/device"],
        features_contain: &[("art", "dep:oxysol-snapshot")],
        publish_false: false,
        dependencies: SectionRule::Allow(&[
            "midly",
            "oxysol-audio",
            "oxysol-core",
            "oxysol-mst",
            "oxysol-music",
            "oxysol-snapshot",
            "oxysol-tui",
            "proc-macro2",
            "ra-ap-rustc_lexer",
            "ratatui",
            "serde",
            "serde_json",
            "sha2",
            "syn",
            "thiserror",
            "toml",
            "toml_edit",
        ]),
        dev_dependencies: SectionRule::Empty,
        build_dependencies: SectionRule::Empty,
        forbidden: &["oxysol-mcp"],
        dependencies_forbidden: &[],
        dev_dependencies_forbidden: &[],
        build_dependencies_forbidden: &[],
    },
];

pub const SOURCE_RULES: [SourceRule; 10] = [
    SourceRule {
        path: "crates/core/src",
        forbidden: &IO_TIME_PROCESS_PRINTING,
        grouped_forbidden: &GROUPED_IO_TIME_PROCESS,
    },
    SourceRule {
        path: "crates/music/src",
        forbidden: &IO_TIME_PROCESS_PRINTING,
        grouped_forbidden: &GROUPED_IO_TIME_PROCESS,
    },
    SourceRule {
        path: "crates/mst/src",
        forbidden: &IO_TIME_PROCESS_PRINTING,
        grouped_forbidden: &GROUPED_IO_TIME_PROCESS,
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
            "print!",
            "eprint!",
            "ratatui",
            "crossterm",
        ],
        grouped_forbidden: &GROUPED_FS_ENV_NET_PROCESS,
    },
    SourceRule {
        path: "crates/core/src/lib.rs",
        forbidden: &["pub mod games", "pub use games", "pub use crate::games"],
        grouped_forbidden: &[],
    },
    SourceRule {
        path: "src",
        forbidden: &["windows_subsystem", "AttachConsole", "AllocConsole"],
        grouped_forbidden: &[],
    },
    SourceRule {
        path: "crates/tui/src",
        forbidden: &[
            "std::fs",
            "std::env",
            "std::net",
            "std::process",
            "println!",
            "eprintln!",
            "print!",
            "eprint!",
        ],
        grouped_forbidden: &GROUPED_FS_ENV_NET_PROCESS,
    },
    SourceRule {
        path: "crates/tui/src/screens/mod.rs",
        forbidden: &[
            "pub use crate::effect::Effect",
            "pub use crate::view::ViewCtx",
        ],
        grouped_forbidden: &[],
    },
    SourceRule {
        path: "dev/snapshot/src",
        forbidden: &[
            "std::fs",
            "std::env",
            "std::time",
            "std::net",
            "std::process",
            "std::thread",
            "println!",
            "eprintln!",
            "print!",
            "eprint!",
        ],
        grouped_forbidden: &["fs", "env", "time", "net", "process", "thread"],
    },
    SourceRule {
        path: "dev/mcp-server/src",
        forbidden: &["oxysol_core"],
        grouped_forbidden: &[],
    },
];

/// Accepted exceptions to the test-file convention for `#[cfg(test)] mod name;`
/// declarations (`"declaring file: mod name;"`); the enforcement test fails on
/// any such declaration not listed here. Empty: test-only modules now follow
/// the test-file naming, and `src/audio/genre_pieces.rs` is shared production
/// code declared by `build.rs` and its one test instead.
pub const KNOWN_CFG_TEST_MOD_VIOLATIONS: [&str; 0] = [];

/// The curated public modules `crates/tui/src/lib.rs` may expose; every other top-level module
/// stays private and its used items are re-exported explicitly.
pub const TUI_PUBLIC_MODULES: [&str; 6] = ["audio", "caps", "i18n", "settings", "site", "theme"];
