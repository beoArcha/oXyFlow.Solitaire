//! Data-only tables of the token vocabulary: every token and the manifest name of each.
//! Excluded from one Codacy engine in `.codacy.yml` (the `Token` name trips its hardcoded-token
//! regex). This file holds only inert data; do not add logic here.

use super::palette::Token;

impl Token {
    /// Every token.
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
        match self {
            Token::Background => "background",
            Token::Surface => "surface",
            Token::Text => "text",
            Token::TextMuted => "text_muted",
            Token::Accent => "accent",
            Token::Border => "border",
            Token::BorderFocus => "border_focus",
            Token::FocusFg => "focus_fg",
            Token::FocusBg => "focus_bg",
            Token::Error => "error",
            Token::Success => "success",
            Token::Table => "table",
            Token::TableText => "table_text",
            Token::Slot => "slot",
            Token::CardFace => "card_face",
            Token::CardBack => "card_back",
            Token::CardBackMark => "card_back_mark",
            Token::CardRed => "card_red",
            Token::CardBlack => "card_black",
            Token::Target => "target",
            Token::Selection => "selection",
            Token::Hint => "hint",
            Token::AuraFocus => "aura_focus",
            Token::AuraCarry => "aura_carry",
        }
    }
}
