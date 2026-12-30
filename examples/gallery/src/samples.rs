use material3::MaterialShape;
use material3::prelude::*;

use crate::code;

mod actions;
mod communication;
mod containers;
mod foundations;
mod input;
mod navigation;
mod selection;

pub struct Group {
    pub name: &'static str,
    pub components: &'static [Component],
}

pub struct Component {
    pub name: &'static str,
    pub summary: &'static str,
    pub icon: IconData,
    pub samples: &'static [Sample],
    source: &'static str,
}

pub struct Sample {
    pub title: &'static str,
    pub height: Option<f32>,
    pub show: fn(&mut Ui<'_>),
    name: &'static str,
}

const SHAPES: [MaterialShape; 10] = [
    MaterialShape::Cookie9Sided,
    MaterialShape::Flower,
    MaterialShape::Cookie4Sided,
    MaterialShape::Sunny,
    MaterialShape::Clover4Leaf,
    MaterialShape::Gem,
    MaterialShape::SoftBurst,
    MaterialShape::Arch,
    MaterialShape::Cookie6Sided,
    MaterialShape::Ghostish,
];

macro_rules! height {
    () => {
        None
    };
    ($height:literal) => {
        Some($height)
    };
}

macro_rules! group {
    ($name:literal $module:ident $($component:literal $icon:ident
        $summary:literal { $($title:literal $sample:ident $($height:literal)?,)* })*) => {
        Group {
            name: $name,
            components: &[$(Component {
                name: $component,
                summary: $summary,
                icon: icons::$icon,
                samples: &[$(Sample {
                    title: $title,
                    height: height!($($height)?),
                    show: $module::$sample,
                    name: stringify!($sample),
                },)*],
                source: include_str!(
                    concat!("samples/", stringify!($module), ".rs")
                ),
            },)*],
        }
    };
}

pub static GROUPS: [Group; 7] = [
    group! {
        "Actions" actions
        "Buttons" BUTTONS_ALT "For actions of every weight, in five sizes" {
            "Five styles" button_styles,
            "With icons" button_icons,
            "Five sizes" button_sizes,
            "On and off" button_toggle,
        }
        "Icon buttons" ADD_CIRCLE "When a picture says enough" {
            "Four styles" icon_button_styles,
            "On and off" icon_button_toggle,
            "Three widths" icon_button_widths,
        }
        "Button groups" VIEW_WEEK "Buttons that react to each other" {
            "Neighbours make room" group_standard,
            "Choose one" group_connected,
            "Choose several" group_several,
        }
        "Split buttons" SPLITSCREEN_RIGHT "One main action, and more in a menu" {
            "With a menu" split_button,
            "Other styles" split_button_styles,
        }
        "Floating buttons" ADD_BOX "For the most important action" {
            "Four sizes" fab_sizes,
            "Extended" fab_extended,
            "A menu" fab_menu 340.0,
        }
    },
    group! {
        "Selection" selection
        "Checkboxes" CHECK_BOX "Several choices at once" {
            "A list of choices" checkbox,
            "Three states" checkbox_mixed,
        }
        "Radio buttons" RADIO_BUTTON_CHECKED "Exactly one choice" {
            "One of three" radio,
        }
        "Switches" TOGGLE_ON "Something is on, or it is off" {
            "Plain, and with an icon" switch,
        }
        "Chips" LABEL "Small answers, filters and shortcuts" {
            "Filters" chip_filter,
            "Shortcuts and input" chip_actions,
        }
        "Segmented buttons" VIEW_COLUMN_2 "One of a few options" {
            "With icons" segmented,
        }
        "Sliders" SLIDERS "Values that are easier to see than to type" {
            "One value" slider,
            "Steps" slider_steps,
            "A range" slider_range,
            "Upright" slider_vertical,
            "A track of your own" slider_track,
        }
    },
    group! {
        "Input" input
        "Text fields" TEXT_FIELDS "Everything that has to be typed" {
            "Filled" field_filled,
            "Outlined, with several lines" field_outlined,
            "With a mistake" field_error,
            "A password" field_secure,
            "Shown in another way" field_display,
        }
        "Dropdowns" ARROW_DROP_DOWN_CIRCLE "One of many options" {
            "To choose" dropdown,
            "To search" dropdown_editable,
        }
        "Search" SEARCH "A bar that opens to show what it finds" {
            "Over the content" search_bar,
        }
        "Date pickers" CALENDAR_MONTH "In the calendar of each language" {
            "In a dialog" date_dialog,
            "A day" date_picker,
            "Several days" date_range,
        }
        "Time pickers" SCHEDULE "On a clock, or on wheels" {
            "A clock" time_picker,
            "Wheels" time_wheels,
        }
    },
    group! {
        "Containers" containers
        "Cards" CARDS "One subject, with what belongs to it" {
            "Three styles" card_styles,
            "With a picture" card_picture,
        }
        "Lists" LISTS "Many things of the same kind" {
            "Settings" list_items,
            "To choose from" list_segments,
            "To swipe away" list_swipe,
            "To press and hold" list_hold,
        }
        "Carousels" VIEW_CAROUSEL "Pictures that grow as they move in" {
            "Browse" carousel_browse,
            "One at a time" carousel_hero,
        }
        "Dialogs" CHAT_BUBBLE "A question that cannot wait" {
            "Ask something" dialog,
        }
        "Bottom sheets" BOTTOM_SHEETS "More, at the lower edge" {
            "In front of everything" sheet_modal,
            "Next to the content" sheet_standard 320.0,
        }
        "Menus" MENU_OPEN "Actions that come up when needed" {
            "Plain" menu,
            "In groups" menu_groups,
        }
        "Tooltips" CHAT_INFO "What something is, or why" {
            "Short and long" tooltip,
        }
        "Dividers" HORIZONTAL_RULE "A thin line between groups" {
            "Across" divider,
        }
    },
    group! {
        "Navigation" navigation
        "App bars" TOOLBAR "What the screen is about" {
            "Large and flexible" app_bar_large 380.0,
            "Small and centred" app_bar_small 320.0,
            "At the bottom" app_bar_bottom 320.0,
        }
        "Toolbars" HANDYMAN "Tools that float above the content" {
            "With a button" toolbar_floating 340.0,
        }
        "Tabs" TAB "Content on the same level" {
            "Primary, with pages" tabs_primary,
            "Secondary" tabs_secondary,
        }
        "Navigation bars" BOTTOM_NAVIGATION "The main places on a phone" {
            "Floating" navigation_bar_floating,
            "Across the window" navigation_bar,
        }
        "Navigation rail" SIDE_NAVIGATION "The same in a wider window" {
            "It can expand" navigation_rail 340.0,
        }
        "Navigation drawer" MENU "Many places, one level deeper" {
            "Comes in from the side" navigation_drawer 320.0,
        }
        "Adaptive panes" DEVICES "One screen on a phone, two on a tablet" {
            "A list and its details" panes 340.0,
        }
    },
    group! {
        "Communication" communication
        "Snackbars" TOAST "Short messages about what has happened" {
            "With an action" snackbar,
        }
        "Badges" NOTIFICATIONS "Something new is waiting" {
            "A dot, and numbers" badge,
        }
        "Progress" PROGRESS_ACTIVITY "How far something is" {
            "Known" progress_known,
            "Unknown" progress_unknown,
        }
        "Loading" HOURGLASS_TOP "For waits of a few seconds" {
            "On its own, and contained" loading,
            "Shapes of your own" loading_shapes,
        }
        "Pull to refresh" REFRESH "Ask for what is new" {
            "Pull the list down" pull_to_refresh 320.0,
        }
    },
    group! {
        "Foundations" foundations
        "Colour" PALETTE "A whole scheme from a single colour" {
            "Roles" color_roles,
            "Seeds" color_seed,
        }
        "Typography" TEXT_FORMAT "The type scale, and parts of a text" {
            "The scale" type_scale,
            "Links, styles and icons" text_parts,
            "As large as possible" text_auto_size,
            "More, if there is more" text_more,
        }
        "Symbols" STAR "Three styles, any weight, and they fill up" {
            "Rounded, outlined and sharp" icon_styles,
            "Any weight" icon_weight,
            "They fill up" icon_fill,
            "Pictures too" icon_pictures,
        }
        "Mouse and touch" MOUSE "Smaller where a mouse is at hand" {
            "For fingers, or for a mouse" precise_pointer,
        }
        "Shapes" SHAPES "35 shapes that turn into each other" {
            "Click on it" shape_morph,
            "All of them" shape_all,
        }
        "Motion" ANIMATION "Springs instead of fixed times" {
            "Three speeds" motion_springs,
        }
    },
];

impl Component {
    pub fn all() -> impl Iterator<Item = (usize, &'static Self)> {
        let groups = GROUPS.iter().enumerate();
        groups
            .flat_map(|(i, group)| group.components.iter().map(move |c| (i, c)))
    }

    pub fn at(index: usize) -> (usize, &'static Self) {
        Self::all().nth(index).expect("there is such a component")
    }

    pub fn index_of(name: &str) -> Option<usize> {
        Self::all().position(|(_, component)| component.name == name)
    }

    pub fn shape(index: usize) -> MaterialShape {
        SHAPES[index % SHAPES.len()]
    }

    pub fn code(&self, sample: &Sample) -> String {
        code::body(self.source, sample.name)
    }
}
