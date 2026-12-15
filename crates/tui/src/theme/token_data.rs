//! Data-only tables of the token vocabulary: every token with its name, its kind, its contrast
//! pairs and the low-vision treatment of it. Excluded from one Codacy engine in `.codacy.yml` (the
//! `Token` name trips its hardcoded-token regex). This file holds only inert data; do not add logic
//! here.

use super::palette::Token;

/// What a token is drawn as, which decides the contrast bar of its pairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// A ground that other tokens are drawn on.
    Ground,
    /// Text, checked at the theme's text target.
    Text,
    /// A graphic that carries meaning on the felt, checked at 3:1.
    Graphic,
    /// A mark that must read without color, on the felt or on a dialog surface, checked at 3:1.
    Mark,
}

/// What the low-vision remap does with a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LowVision {
    /// Fits the token to the grounds of its pairs.
    Pairs,
    /// The field frame: fitted to the screen background and the dialog surface, not to a pair list.
    FieldFrame,
    /// Copies `Text` over the token, so no text is dim.
    CopiedText,
    /// Not fitted here: a ground, or a token the remap prepares before the pairs.
    Kept,
}

/// One token: its name, what it is drawn as, and the grounds of the contrast pairs that carry it.
#[derive(Debug, Clone, Copy)]
pub struct TokenData {
    pub token: Token,
    /// The name a style manifest uses for the token: the variant in snake case.
    pub name: &'static str,
    pub kind: TokenKind,
    pub low_vision: LowVision,
    /// The grounds of the pairs in [`TEXT_PAIRS`](super::palette::TEXT_PAIRS).
    pub text: &'static [Token],
    /// The grounds of the pairs in [`GRAPHIC_PAIRS`](super::palette::GRAPHIC_PAIRS).
    pub graphic: &'static [Token],
    /// The grounds of the pairs in [`MARK_PAIRS`](super::palette::MARK_PAIRS).
    pub mark: &'static [Token],
}

const NONE: &[Token] = &[];
const SCREEN: &[Token] = &[Token::Background, Token::Surface];
const SURFACE: &[Token] = &[Token::Surface];
const FOCUS: &[Token] = &[Token::FocusBg];
const FELT: &[Token] = &[Token::Table];
const BACK: &[Token] = &[Token::CardBack];
const FACE: &[Token] = &[Token::CardFace];

/// The ground tokens whose fixed 256 colors anchor the palette resolution.
pub(crate) const GROUND_TOKENS: [Token; 6] = [
    Token::Background,
    Token::Surface,
    Token::FocusBg,
    Token::Table,
    Token::CardFace,
    Token::CardBack,
];

/// The face-down back must keep 3:1 against the felt.
pub(crate) const CARD_BACK_TABLE_PAIR: (Token, Token) = (Token::CardBack, Token::Table);

/// The felt must keep 3:1 against the background when no field frame is drawn.
pub(crate) const TABLE_BACKGROUND_PAIR: (Token, Token) = (Token::Table, Token::Background);

const fn row(
    token: Token,
    name: &'static str,
    kind: TokenKind,
    low_vision: LowVision,
    text: &'static [Token],
    graphic: &'static [Token],
    mark: &'static [Token],
) -> TokenData {
    TokenData {
        token,
        name,
        kind,
        low_vision,
        text,
        graphic,
        mark,
    }
}

/// Every token with its kind and pairs. The three pair lists are checked against this table, the
/// low-vision remap reads it, and a test fails when a token has no row. The array length is
/// `Token::ALL.len()`, so a token added to one of them must be added to the other.
pub static TOKEN_DATA: [TokenData; Token::ALL.len()] = [
    row(
        Token::Background,
        "background",
        TokenKind::Ground,
        LowVision::Kept,
        NONE,
        NONE,
        NONE,
    ),
    row(
        Token::Surface,
        "surface",
        TokenKind::Ground,
        LowVision::Kept,
        NONE,
        NONE,
        NONE,
    ),
    row(
        Token::Text,
        "text",
        TokenKind::Text,
        LowVision::Pairs,
        SCREEN,
        NONE,
        NONE,
    ),
    row(
        Token::TextMuted,
        "text_muted",
        TokenKind::Text,
        LowVision::CopiedText,
        SCREEN,
        NONE,
        NONE,
    ),
    row(
        Token::Accent,
        "accent",
        TokenKind::Text,
        LowVision::Pairs,
        SCREEN,
        NONE,
        NONE,
    ),
    row(
        Token::Border,
        "border",
        TokenKind::Mark,
        LowVision::FieldFrame,
        NONE,
        NONE,
        SURFACE,
    ),
    row(
        Token::BorderFocus,
        "border_focus",
        TokenKind::Mark,
        LowVision::Pairs,
        NONE,
        NONE,
        SURFACE,
    ),
    row(
        Token::FocusFg,
        "focus_fg",
        TokenKind::Text,
        LowVision::Pairs,
        FOCUS,
        NONE,
        NONE,
    ),
    row(
        Token::FocusBg,
        "focus_bg",
        TokenKind::Ground,
        LowVision::Kept,
        NONE,
        NONE,
        NONE,
    ),
    row(
        Token::Error,
        "error",
        TokenKind::Text,
        LowVision::Pairs,
        SCREEN,
        NONE,
        NONE,
    ),
    row(
        Token::Success,
        "success",
        TokenKind::Text,
        LowVision::Pairs,
        SCREEN,
        NONE,
        NONE,
    ),
    row(
        Token::Table,
        "table",
        TokenKind::Ground,
        LowVision::Kept,
        NONE,
        NONE,
        NONE,
    ),
    row(
        Token::TableText,
        "table_text",
        TokenKind::Text,
        LowVision::Pairs,
        FELT,
        NONE,
        NONE,
    ),
    row(
        Token::Slot,
        "slot",
        TokenKind::Mark,
        LowVision::Pairs,
        NONE,
        FELT,
        FELT,
    ),
    row(
        Token::CardFace,
        "card_face",
        TokenKind::Ground,
        LowVision::Kept,
        NONE,
        NONE,
        NONE,
    ),
    row(
        Token::CardBack,
        "card_back",
        TokenKind::Graphic,
        LowVision::Kept,
        NONE,
        FELT,
        NONE,
    ),
    row(
        Token::CardBackMark,
        "card_back_mark",
        TokenKind::Text,
        LowVision::Pairs,
        BACK,
        NONE,
        NONE,
    ),
    row(
        Token::CardRed,
        "card_red",
        TokenKind::Text,
        LowVision::Pairs,
        FACE,
        NONE,
        NONE,
    ),
    row(
        Token::CardBlack,
        "card_black",
        TokenKind::Text,
        LowVision::Pairs,
        FACE,
        NONE,
        NONE,
    ),
    row(
        Token::Target,
        "target",
        TokenKind::Mark,
        LowVision::Pairs,
        NONE,
        FELT,
        FELT,
    ),
    row(
        Token::Selection,
        "selection",
        TokenKind::Mark,
        LowVision::Pairs,
        NONE,
        FELT,
        FELT,
    ),
    row(
        Token::Hint,
        "hint",
        TokenKind::Mark,
        LowVision::Pairs,
        NONE,
        FELT,
        FELT,
    ),
    row(
        Token::AuraFocus,
        "aura_focus",
        TokenKind::Text,
        LowVision::Pairs,
        FELT,
        NONE,
        NONE,
    ),
    row(
        Token::AuraCarry,
        "aura_carry",
        TokenKind::Text,
        LowVision::Pairs,
        FELT,
        NONE,
        NONE,
    ),
];

impl Token {
    /// Every token, in the order of [`TOKEN_DATA`].
    pub const ALL: [Token; 24] = [
        Token::Background,
        Token::Surface,
        Token::Text,
        Token::TextMuted,
        Token::Accent,
        Token::Border,
        Token::BorderFocus,
        Token::FocusFg,
        Token::FocusBg,
        Token::Error,
        Token::Success,
        Token::Table,
        Token::TableText,
        Token::Slot,
        Token::CardFace,
        Token::CardBack,
        Token::CardBackMark,
        Token::CardRed,
        Token::CardBlack,
        Token::Target,
        Token::Selection,
        Token::Hint,
        Token::AuraFocus,
        Token::AuraCarry,
    ];

    /// The name a style manifest uses for the token: the variant in snake case.
    pub const fn name(self) -> &'static str {
        self.data().name
    }

    /// The row of the token in [`TOKEN_DATA`]. The exhaustive match makes a new token a compile
    /// error, and an index past the table a compile error too.
    pub(crate) const fn data(self) -> &'static TokenData {
        match self {
            Token::Background => &TOKEN_DATA[0],
            Token::Surface => &TOKEN_DATA[1],
            Token::Text => &TOKEN_DATA[2],
            Token::TextMuted => &TOKEN_DATA[3],
            Token::Accent => &TOKEN_DATA[4],
            Token::Border => &TOKEN_DATA[5],
            Token::BorderFocus => &TOKEN_DATA[6],
            Token::FocusFg => &TOKEN_DATA[7],
            Token::FocusBg => &TOKEN_DATA[8],
            Token::Error => &TOKEN_DATA[9],
            Token::Success => &TOKEN_DATA[10],
            Token::Table => &TOKEN_DATA[11],
            Token::TableText => &TOKEN_DATA[12],
            Token::Slot => &TOKEN_DATA[13],
            Token::CardFace => &TOKEN_DATA[14],
            Token::CardBack => &TOKEN_DATA[15],
            Token::CardBackMark => &TOKEN_DATA[16],
            Token::CardRed => &TOKEN_DATA[17],
            Token::CardBlack => &TOKEN_DATA[18],
            Token::Target => &TOKEN_DATA[19],
            Token::Selection => &TOKEN_DATA[20],
            Token::Hint => &TOKEN_DATA[21],
            Token::AuraFocus => &TOKEN_DATA[22],
            Token::AuraCarry => &TOKEN_DATA[23],
        }
    }
}
