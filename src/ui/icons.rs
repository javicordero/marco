use rune::Icon;

macro_rules! glyph {
    ($name:ident,$path:literal) => {
        pub static $name: Icon = Icon {
            name: concat!("marco-", stringify!($name)),
            view:24.,
            body:concat!(r#"<path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d=""#, $path, r#""/>"#),
        };
    };
}
glyph!(
    OPEN,
    "M3 19V5Q3 4 4 4H9L12 7H19Q20 7 20 8V10M3 19L6 10H22L19 19Z"
);
glyph!(LEFT, "M15 5L8 12L15 19");
glyph!(RIGHT, "M9 5L16 12L9 19");
glyph!(FULL, "M4 9V4H9M15 4H20V9M20 15V20H15M9 20H4V15");
glyph!(
    FIT,
    "M3 5H21V19H3ZM7 12H17M9 10L7 12L9 14M15 10L17 12L15 14"
);
glyph!(
    TEXT,
    "M3 8V4H7M17 4H21V8M21 16V20H17M7 20H3V16M8 9V8H16V9M12 8V16M10 16H14"
);
glyph!(COPY, "M9 9H20V21H9ZM15 6V3H4V15H6");
glyph!(CHECK, "M4 12L10 18L20 6");
glyph!(CLOSE, "M6 6L18 18M6 18L18 6");
glyph!(DARK, "M20 15A9 9 0 0 1 9 4A8 8 0 0 0 20 15Z");
glyph!(
    LIGHT,
    "M17 12A5 5 0 1 1 7 12A5 5 0 1 1 17 12M12 2V4M12 20V22M2 12H4M20 12H22M5 5L6 6M18 18L19 19M5 19L6 18M18 6L19 5"
);
glyph!(SYSTEM, "M3 4H21V16H3ZM12 16V20M8 20H16");
glyph!(
    IMAGE,
    "M3 4H21V20H3ZM3 16L9 10L15 16M13 14L16 11L21 16M16 8H16.1"
);

glyph!(PANEL, "M3 4H21V20H3ZM3 12H21M7 16H17");
glyph!(COLLAPSE, "M5 9L12 16L19 9");
glyph!(ALL, "M6 3H18V21H6ZM9 8H15M9 12H15M9 16H13");
