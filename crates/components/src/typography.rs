use material3_tokens::{TypeKey, type_scale as t};
use material3_ui::{Family, TextStyle};

const fn style(size: f32, line_height: f32, weight: f32, tracking: f32) -> TextStyle {
    TextStyle {
        family: Family::Default,
        size,
        weight,
        width: 100.0,
        italic: false,
        line_height: Some(line_height),
        tracking,
        underline: false,
        strikethrough: false,
    }
}

impl Typography {
    pub fn scaled(self, factor: f32) -> Self {
        self.map(|style| {
            let factor = 1.0 + (factor - 1.0) * (20.0 / style.size).min(1.0);
            TextStyle {
                size: style.size * factor,
                line_height: style.line_height.map(|height| height * factor),
                tracking: style.tracking * factor,
                ..style
            }
        })
    }
}

macro_rules! typography {
    ($($field:ident: $key:ident $size:ident $height:ident $weight:ident $tracking:ident,)*) => {
        #[derive(Clone, Debug, PartialEq)]
        pub struct Typography {
            $(pub $field: TextStyle,)*
        }

        impl Default for Typography {
            fn default() -> Self {
                Self { $($field: style(t::$size, t::$height, t::$weight, t::$tracking),)* }
            }
        }

        impl Typography {
            pub fn get(&self, key: TypeKey) -> &TextStyle {
                match key {
                    $(TypeKey::$key => &self.$field,)*
                }
            }

            pub fn map(mut self, f: impl Fn(TextStyle) -> TextStyle) -> Self {
                $(self.$field = f(self.$field);)*
                self
            }
        }
    };
}

typography! {
    display_large: DisplayLarge DISPLAY_LARGE_SIZE DISPLAY_LARGE_LINE_HEIGHT DISPLAY_LARGE_WEIGHT DISPLAY_LARGE_TRACKING,
    display_medium: DisplayMedium DISPLAY_MEDIUM_SIZE DISPLAY_MEDIUM_LINE_HEIGHT DISPLAY_MEDIUM_WEIGHT DISPLAY_MEDIUM_TRACKING,
    display_small: DisplaySmall DISPLAY_SMALL_SIZE DISPLAY_SMALL_LINE_HEIGHT DISPLAY_SMALL_WEIGHT DISPLAY_SMALL_TRACKING,
    headline_large: HeadlineLarge HEADLINE_LARGE_SIZE HEADLINE_LARGE_LINE_HEIGHT HEADLINE_LARGE_WEIGHT HEADLINE_LARGE_TRACKING,
    headline_medium: HeadlineMedium HEADLINE_MEDIUM_SIZE HEADLINE_MEDIUM_LINE_HEIGHT HEADLINE_MEDIUM_WEIGHT HEADLINE_MEDIUM_TRACKING,
    headline_small: HeadlineSmall HEADLINE_SMALL_SIZE HEADLINE_SMALL_LINE_HEIGHT HEADLINE_SMALL_WEIGHT HEADLINE_SMALL_TRACKING,
    title_large: TitleLarge TITLE_LARGE_SIZE TITLE_LARGE_LINE_HEIGHT TITLE_LARGE_WEIGHT TITLE_LARGE_TRACKING,
    title_medium: TitleMedium TITLE_MEDIUM_SIZE TITLE_MEDIUM_LINE_HEIGHT TITLE_MEDIUM_WEIGHT TITLE_MEDIUM_TRACKING,
    title_small: TitleSmall TITLE_SMALL_SIZE TITLE_SMALL_LINE_HEIGHT TITLE_SMALL_WEIGHT TITLE_SMALL_TRACKING,
    body_large: BodyLarge BODY_LARGE_SIZE BODY_LARGE_LINE_HEIGHT BODY_LARGE_WEIGHT BODY_LARGE_TRACKING,
    body_medium: BodyMedium BODY_MEDIUM_SIZE BODY_MEDIUM_LINE_HEIGHT BODY_MEDIUM_WEIGHT BODY_MEDIUM_TRACKING,
    body_small: BodySmall BODY_SMALL_SIZE BODY_SMALL_LINE_HEIGHT BODY_SMALL_WEIGHT BODY_SMALL_TRACKING,
    label_large: LabelLarge LABEL_LARGE_SIZE LABEL_LARGE_LINE_HEIGHT LABEL_LARGE_WEIGHT LABEL_LARGE_TRACKING,
    label_medium: LabelMedium LABEL_MEDIUM_SIZE LABEL_MEDIUM_LINE_HEIGHT LABEL_MEDIUM_WEIGHT LABEL_MEDIUM_TRACKING,
    label_small: LabelSmall LABEL_SMALL_SIZE LABEL_SMALL_LINE_HEIGHT LABEL_SMALL_WEIGHT LABEL_SMALL_TRACKING,
    display_large_emphasized: DisplayLargeEmphasized DISPLAY_LARGE_EMPHASIZED_SIZE DISPLAY_LARGE_EMPHASIZED_LINE_HEIGHT DISPLAY_LARGE_EMPHASIZED_WEIGHT DISPLAY_LARGE_EMPHASIZED_TRACKING,
    display_medium_emphasized: DisplayMediumEmphasized DISPLAY_MEDIUM_EMPHASIZED_SIZE DISPLAY_MEDIUM_EMPHASIZED_LINE_HEIGHT DISPLAY_MEDIUM_EMPHASIZED_WEIGHT DISPLAY_MEDIUM_EMPHASIZED_TRACKING,
    display_small_emphasized: DisplaySmallEmphasized DISPLAY_SMALL_EMPHASIZED_SIZE DISPLAY_SMALL_EMPHASIZED_LINE_HEIGHT DISPLAY_SMALL_EMPHASIZED_WEIGHT DISPLAY_SMALL_EMPHASIZED_TRACKING,
    headline_large_emphasized: HeadlineLargeEmphasized HEADLINE_LARGE_EMPHASIZED_SIZE HEADLINE_LARGE_EMPHASIZED_LINE_HEIGHT HEADLINE_LARGE_EMPHASIZED_WEIGHT HEADLINE_LARGE_EMPHASIZED_TRACKING,
    headline_medium_emphasized: HeadlineMediumEmphasized HEADLINE_MEDIUM_EMPHASIZED_SIZE HEADLINE_MEDIUM_EMPHASIZED_LINE_HEIGHT HEADLINE_MEDIUM_EMPHASIZED_WEIGHT HEADLINE_MEDIUM_EMPHASIZED_TRACKING,
    headline_small_emphasized: HeadlineSmallEmphasized HEADLINE_SMALL_EMPHASIZED_SIZE HEADLINE_SMALL_EMPHASIZED_LINE_HEIGHT HEADLINE_SMALL_EMPHASIZED_WEIGHT HEADLINE_SMALL_EMPHASIZED_TRACKING,
    title_large_emphasized: TitleLargeEmphasized TITLE_LARGE_EMPHASIZED_SIZE TITLE_LARGE_EMPHASIZED_LINE_HEIGHT TITLE_LARGE_EMPHASIZED_WEIGHT TITLE_LARGE_EMPHASIZED_TRACKING,
    title_medium_emphasized: TitleMediumEmphasized TITLE_MEDIUM_EMPHASIZED_SIZE TITLE_MEDIUM_EMPHASIZED_LINE_HEIGHT TITLE_MEDIUM_EMPHASIZED_WEIGHT TITLE_MEDIUM_EMPHASIZED_TRACKING,
    title_small_emphasized: TitleSmallEmphasized TITLE_SMALL_EMPHASIZED_SIZE TITLE_SMALL_EMPHASIZED_LINE_HEIGHT TITLE_SMALL_EMPHASIZED_WEIGHT TITLE_SMALL_EMPHASIZED_TRACKING,
    body_large_emphasized: BodyLargeEmphasized BODY_LARGE_EMPHASIZED_SIZE BODY_LARGE_EMPHASIZED_LINE_HEIGHT BODY_LARGE_EMPHASIZED_WEIGHT BODY_LARGE_EMPHASIZED_TRACKING,
    body_medium_emphasized: BodyMediumEmphasized BODY_MEDIUM_EMPHASIZED_SIZE BODY_MEDIUM_EMPHASIZED_LINE_HEIGHT BODY_MEDIUM_EMPHASIZED_WEIGHT BODY_MEDIUM_EMPHASIZED_TRACKING,
    body_small_emphasized: BodySmallEmphasized BODY_SMALL_EMPHASIZED_SIZE BODY_SMALL_EMPHASIZED_LINE_HEIGHT BODY_SMALL_EMPHASIZED_WEIGHT BODY_SMALL_EMPHASIZED_TRACKING,
    label_large_emphasized: LabelLargeEmphasized LABEL_LARGE_EMPHASIZED_SIZE LABEL_LARGE_EMPHASIZED_LINE_HEIGHT LABEL_LARGE_EMPHASIZED_WEIGHT LABEL_LARGE_EMPHASIZED_TRACKING,
    label_medium_emphasized: LabelMediumEmphasized LABEL_MEDIUM_EMPHASIZED_SIZE LABEL_MEDIUM_EMPHASIZED_LINE_HEIGHT LABEL_MEDIUM_EMPHASIZED_WEIGHT LABEL_MEDIUM_EMPHASIZED_TRACKING,
    label_small_emphasized: LabelSmallEmphasized LABEL_SMALL_EMPHASIZED_SIZE LABEL_SMALL_EMPHASIZED_LINE_HEIGHT LABEL_SMALL_EMPHASIZED_WEIGHT LABEL_SMALL_EMPHASIZED_TRACKING,
}

impl Typography {
    pub fn with_family(self, family: impl Into<std::rc::Rc<str>>) -> Self {
        let family = Family::Named(family.into());
        self.map(|style| TextStyle { family: family.clone(), ..style })
    }
}
