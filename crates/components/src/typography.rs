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
    /// Scales all styles by `factor`, for example to follow the font size of the system.
    ///
    /// Styles above 20 sp change less, so that large headings do not outgrow the screen.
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
    ($($(#[$doc:meta])* $field:ident: $key:ident $size:ident $height:ident
        $weight:ident $tracking:ident,)*) => {
        /// The text styles of a theme, named after their roles.
        ///
        /// There are five roles in three sizes. The emphasized styles are heavier variants for
        /// texts that should stand out.
        ///
        /// # Examples
        ///
        /// ```
        /// # use material3_components::*;
        /// # use material3_ui::*;
        /// # fn example(ui: &mut Ui<'_>) {
        /// let theme = Theme::light().typography(Typography::default().with_family("Inter"));
        /// theme.show(ui, |ui| {
        ///     Text::new("Settings").style(TypeKey::TitleLarge).show(ui);
        /// });
        /// # }
        /// ```
        #[derive(Clone, Debug, PartialEq)]
        pub struct Typography {
            $($(#[$doc])* pub $field: TextStyle,)*
        }

        impl Default for Typography {
            fn default() -> Self {
                Self { $($field: style(t::$size, t::$height, t::$weight, t::$tracking),)* }
            }
        }

        impl Typography {
            /// Returns the style for a type token.
            pub fn get(&self, key: TypeKey) -> &TextStyle {
                match key {
                    $(TypeKey::$key => &self.$field,)*
                }
            }

            /// Changes every style with `f`.
            pub fn map(mut self, f: impl Fn(TextStyle) -> TextStyle) -> Self {
                $(self.$field = f(self.$field);)*
                self
            }
        }
    };
}

typography! {
    /// The large style for short, large texts such as numbers. The default size is 57 sp.
    display_large: DisplayLarge DISPLAY_LARGE_SIZE DISPLAY_LARGE_LINE_HEIGHT DISPLAY_LARGE_WEIGHT DISPLAY_LARGE_TRACKING,
    /// The medium style for short, large texts such as numbers. The default size is 45 sp.
    display_medium: DisplayMedium DISPLAY_MEDIUM_SIZE DISPLAY_MEDIUM_LINE_HEIGHT DISPLAY_MEDIUM_WEIGHT DISPLAY_MEDIUM_TRACKING,
    /// The small style for short, large texts such as numbers. The default size is 36 sp.
    display_small: DisplaySmall DISPLAY_SMALL_SIZE DISPLAY_SMALL_LINE_HEIGHT DISPLAY_SMALL_WEIGHT DISPLAY_SMALL_TRACKING,
    /// The large style for headings on small screens. The default size is 32 sp.
    headline_large: HeadlineLarge HEADLINE_LARGE_SIZE HEADLINE_LARGE_LINE_HEIGHT HEADLINE_LARGE_WEIGHT HEADLINE_LARGE_TRACKING,
    /// The medium style for headings on small screens. The default size is 28 sp.
    headline_medium: HeadlineMedium HEADLINE_MEDIUM_SIZE HEADLINE_MEDIUM_LINE_HEIGHT HEADLINE_MEDIUM_WEIGHT HEADLINE_MEDIUM_TRACKING,
    /// The small style for headings on small screens. The default size is 24 sp.
    headline_small: HeadlineSmall HEADLINE_SMALL_SIZE HEADLINE_SMALL_LINE_HEIGHT HEADLINE_SMALL_WEIGHT HEADLINE_SMALL_TRACKING,
    /// The large style for titles of sections and dialogs. The default size is 22 sp.
    title_large: TitleLarge TITLE_LARGE_SIZE TITLE_LARGE_LINE_HEIGHT TITLE_LARGE_WEIGHT TITLE_LARGE_TRACKING,
    /// The medium style for titles of sections and dialogs. The default size is 16 sp.
    title_medium: TitleMedium TITLE_MEDIUM_SIZE TITLE_MEDIUM_LINE_HEIGHT TITLE_MEDIUM_WEIGHT TITLE_MEDIUM_TRACKING,
    /// The small style for titles of sections and dialogs. The default size is 14 sp.
    title_small: TitleSmall TITLE_SMALL_SIZE TITLE_SMALL_LINE_HEIGHT TITLE_SMALL_WEIGHT TITLE_SMALL_TRACKING,
    /// The large style for longer texts. The default size is 16 sp.
    body_large: BodyLarge BODY_LARGE_SIZE BODY_LARGE_LINE_HEIGHT BODY_LARGE_WEIGHT BODY_LARGE_TRACKING,
    /// The medium style for longer texts. The default size is 14 sp.
    body_medium: BodyMedium BODY_MEDIUM_SIZE BODY_MEDIUM_LINE_HEIGHT BODY_MEDIUM_WEIGHT BODY_MEDIUM_TRACKING,
    /// The small style for longer texts. The default size is 12 sp.
    body_small: BodySmall BODY_SMALL_SIZE BODY_SMALL_LINE_HEIGHT BODY_SMALL_WEIGHT BODY_SMALL_TRACKING,
    /// The large style for texts inside components, such as buttons. The default size is 14 sp.
    label_large: LabelLarge LABEL_LARGE_SIZE LABEL_LARGE_LINE_HEIGHT LABEL_LARGE_WEIGHT LABEL_LARGE_TRACKING,
    /// The medium style for texts inside components, such as buttons. The default size is 12 sp.
    label_medium: LabelMedium LABEL_MEDIUM_SIZE LABEL_MEDIUM_LINE_HEIGHT LABEL_MEDIUM_WEIGHT LABEL_MEDIUM_TRACKING,
    /// The small style for texts inside components, such as buttons. The default size is 11 sp.
    label_small: LabelSmall LABEL_SMALL_SIZE LABEL_SMALL_LINE_HEIGHT LABEL_SMALL_WEIGHT LABEL_SMALL_TRACKING,
    /// The heavier variant of [`display_large`](Self::display_large).
    display_large_emphasized: DisplayLargeEmphasized DISPLAY_LARGE_EMPHASIZED_SIZE DISPLAY_LARGE_EMPHASIZED_LINE_HEIGHT DISPLAY_LARGE_EMPHASIZED_WEIGHT DISPLAY_LARGE_EMPHASIZED_TRACKING,
    /// The heavier variant of [`display_medium`](Self::display_medium).
    display_medium_emphasized: DisplayMediumEmphasized DISPLAY_MEDIUM_EMPHASIZED_SIZE DISPLAY_MEDIUM_EMPHASIZED_LINE_HEIGHT DISPLAY_MEDIUM_EMPHASIZED_WEIGHT DISPLAY_MEDIUM_EMPHASIZED_TRACKING,
    /// The heavier variant of [`display_small`](Self::display_small).
    display_small_emphasized: DisplaySmallEmphasized DISPLAY_SMALL_EMPHASIZED_SIZE DISPLAY_SMALL_EMPHASIZED_LINE_HEIGHT DISPLAY_SMALL_EMPHASIZED_WEIGHT DISPLAY_SMALL_EMPHASIZED_TRACKING,
    /// The heavier variant of [`headline_large`](Self::headline_large).
    headline_large_emphasized: HeadlineLargeEmphasized HEADLINE_LARGE_EMPHASIZED_SIZE HEADLINE_LARGE_EMPHASIZED_LINE_HEIGHT HEADLINE_LARGE_EMPHASIZED_WEIGHT HEADLINE_LARGE_EMPHASIZED_TRACKING,
    /// The heavier variant of [`headline_medium`](Self::headline_medium).
    headline_medium_emphasized: HeadlineMediumEmphasized HEADLINE_MEDIUM_EMPHASIZED_SIZE HEADLINE_MEDIUM_EMPHASIZED_LINE_HEIGHT HEADLINE_MEDIUM_EMPHASIZED_WEIGHT HEADLINE_MEDIUM_EMPHASIZED_TRACKING,
    /// The heavier variant of [`headline_small`](Self::headline_small).
    headline_small_emphasized: HeadlineSmallEmphasized HEADLINE_SMALL_EMPHASIZED_SIZE HEADLINE_SMALL_EMPHASIZED_LINE_HEIGHT HEADLINE_SMALL_EMPHASIZED_WEIGHT HEADLINE_SMALL_EMPHASIZED_TRACKING,
    /// The heavier variant of [`title_large`](Self::title_large).
    title_large_emphasized: TitleLargeEmphasized TITLE_LARGE_EMPHASIZED_SIZE TITLE_LARGE_EMPHASIZED_LINE_HEIGHT TITLE_LARGE_EMPHASIZED_WEIGHT TITLE_LARGE_EMPHASIZED_TRACKING,
    /// The heavier variant of [`title_medium`](Self::title_medium).
    title_medium_emphasized: TitleMediumEmphasized TITLE_MEDIUM_EMPHASIZED_SIZE TITLE_MEDIUM_EMPHASIZED_LINE_HEIGHT TITLE_MEDIUM_EMPHASIZED_WEIGHT TITLE_MEDIUM_EMPHASIZED_TRACKING,
    /// The heavier variant of [`title_small`](Self::title_small).
    title_small_emphasized: TitleSmallEmphasized TITLE_SMALL_EMPHASIZED_SIZE TITLE_SMALL_EMPHASIZED_LINE_HEIGHT TITLE_SMALL_EMPHASIZED_WEIGHT TITLE_SMALL_EMPHASIZED_TRACKING,
    /// The heavier variant of [`body_large`](Self::body_large).
    body_large_emphasized: BodyLargeEmphasized BODY_LARGE_EMPHASIZED_SIZE BODY_LARGE_EMPHASIZED_LINE_HEIGHT BODY_LARGE_EMPHASIZED_WEIGHT BODY_LARGE_EMPHASIZED_TRACKING,
    /// The heavier variant of [`body_medium`](Self::body_medium).
    body_medium_emphasized: BodyMediumEmphasized BODY_MEDIUM_EMPHASIZED_SIZE BODY_MEDIUM_EMPHASIZED_LINE_HEIGHT BODY_MEDIUM_EMPHASIZED_WEIGHT BODY_MEDIUM_EMPHASIZED_TRACKING,
    /// The heavier variant of [`body_small`](Self::body_small).
    body_small_emphasized: BodySmallEmphasized BODY_SMALL_EMPHASIZED_SIZE BODY_SMALL_EMPHASIZED_LINE_HEIGHT BODY_SMALL_EMPHASIZED_WEIGHT BODY_SMALL_EMPHASIZED_TRACKING,
    /// The heavier variant of [`label_large`](Self::label_large).
    label_large_emphasized: LabelLargeEmphasized LABEL_LARGE_EMPHASIZED_SIZE LABEL_LARGE_EMPHASIZED_LINE_HEIGHT LABEL_LARGE_EMPHASIZED_WEIGHT LABEL_LARGE_EMPHASIZED_TRACKING,
    /// The heavier variant of [`label_medium`](Self::label_medium).
    label_medium_emphasized: LabelMediumEmphasized LABEL_MEDIUM_EMPHASIZED_SIZE LABEL_MEDIUM_EMPHASIZED_LINE_HEIGHT LABEL_MEDIUM_EMPHASIZED_WEIGHT LABEL_MEDIUM_EMPHASIZED_TRACKING,
    /// The heavier variant of [`label_small`](Self::label_small).
    label_small_emphasized: LabelSmallEmphasized LABEL_SMALL_EMPHASIZED_SIZE LABEL_SMALL_EMPHASIZED_LINE_HEIGHT LABEL_SMALL_EMPHASIZED_WEIGHT LABEL_SMALL_EMPHASIZED_TRACKING,
}

impl Typography {
    /// Uses the font family with this name for all styles.
    pub fn with_family(self, family: impl Into<std::rc::Rc<str>>) -> Self {
        let family = Family::Named(family.into());
        self.map(|style| TextStyle { family: family.clone(), ..style })
    }
}
