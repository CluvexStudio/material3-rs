mod art;
mod code;
mod components;
mod home;
mod icon_browser;
mod kit;
mod looks;
mod samples;
mod style;

use material3::locale;
use material3::prelude::*;

use style::{ACCENTS, Accent, Look, Style};

const FONTS: [&[u8]; 4] = [
    include_bytes!("../fonts/GoogleSansFlex-Regular.ttf"),
    include_bytes!("../fonts/GoogleSansFlex-Medium.ttf"),
    include_bytes!("../fonts/GoogleSansFlex-SemiBold.ttf"),
    include_bytes!("../fonts/GoogleSansFlex-Bold.ttf"),
];

pub fn main() -> Result<(), Error> {
    let gallery = Gallery::new();
    gallery.app().run(move |ui| gallery.show(ui))
}

material3::android_main!(main);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tab {
    Home,
    Components,
    Icons,
    Looks,
}

impl Tab {
    const ALL: [(Self, IconData, IconData, &'static str); 4] = [
        (Self::Home, icons::HOME, icons::HOME.filled(), "Home"),
        (
            Self::Components,
            icons::WIDGETS,
            icons::WIDGETS.filled(),
            "Components",
        ),
        (Self::Icons, icons::EMOJI_SYMBOLS, icons::EMOJI_SYMBOLS, "Icons"),
        (Self::Looks, icons::PALETTE, icons::PALETTE.filled(), "Looks"),
    ];
}

#[derive(Clone, Copy, PartialEq)]
struct Gallery {
    pub tab: State<Tab>,
    pub component: State<Option<usize>>,
    pub look: State<Look>,
    pub accent: State<Accent>,
    pub mode: State<ThemeMode>,
    pub locale: State<&'static Locale>,
}

impl Gallery {
    pub fn new() -> Self {
        Self {
            tab: State::new(Tab::Home),
            component: State::new(None),
            look: State::new(Look::Bento),
            accent: State::new(ACCENTS[0]),
            mode: State::new(ThemeMode::System),
            locale: State::new(&locale::EN),
        }
    }

    pub fn open(self, component: &str) {
        self.component.set(samples::Component::index_of(component));
        self.tab.set(Tab::Components);
    }

    fn link(self, component: &'static str) -> impl Fn() + 'static {
        move || self.open(component)
    }

    fn style(self, is_dark: bool) -> Style {
        Style::new(self.look.get(), self.accent.get(), is_dark)
    }

    fn app(self) -> App {
        let icon = Image::decode(include_bytes!("../icon.png"));
        let app = App::new("Material Gallery")
            .id("rs.material.gallery")
            .icon(icon.ok())
            .size(1180.0, 820.0)
            .min_size(360.0, 480.0)
            .theme(move |is_dark| self.style(is_dark).theme())
            .mode(self.mode)
            .locale(self.locale);
        FONTS.into_iter().fold(app, App::font)
    }

    fn show(self, ui: &mut Ui<'_>) {
        let style = self.style(ui.colors().is_dark());
        ui.provide(style, |ui| {
            Surface::new().modifier(Modifier::new().fill()).show(ui, |ui| {
                if ui.window_class().width >= WidthClass::Expanded {
                    self.show_wide(ui);
                } else {
                    self.show_narrow(ui);
                }
            });
        });
    }

    fn show_wide(self, ui: &mut Ui<'_>) {
        Row::new().fill().show(ui, |ui| {
            let rail = NavigationRail::new().arrange(Arrange::CENTER);
            rail.show(ui, |ui| self.places(ui));
            Stack::new().weight(1.0).show(ui, |ui| self.content(ui));
        });
    }

    fn show_narrow(self, ui: &mut Ui<'_>) {
        let edges = ui.safe_area();
        let covered = Insets { bottom: edges.bottom + 92.0, ..edges };
        Stack::new().fill().show(ui, |ui| {
            ui.with_safe_area(covered, |ui| {
                Snackbars::around(ui, |ui| self.content(ui));
            });
            let place = Modifier::new().align(Align::BOTTOM_CENTER);
            let place = place.padding(edges).padding_all(14.0);
            FloatingNavigationBar::new()
                .icon_position(IconPosition::Start)
                .labels(NavigationLabels::Selected)
                .modifier(place)
                .show(ui, |ui| self.places(ui));
        });
    }

    fn places(self, ui: &mut Ui<'_>) {
        let style = Style::of(ui);
        let colors = NavigationItemColors {
            indicator: style.bright.container,
            selected_icon: style.bright.content,
            selected_label_on_indicator: style.bright.content,
            selected_label: ui.colors().on_surface,
            ..NavigationItemColors::new(&ui.colors())
        };
        for (tab, icon, filled, name) in Tab::ALL {
            ui.key(name, |ui| {
                NavigationItem::new(icon, name)
                    .selected_icon(filled)
                    .selected(self.tab.get() == tab)
                    .colors(colors.clone())
                    .on_click(move || {
                        if self.tab.peek() == tab {
                            self.component.set(None);
                        }
                        self.tab.set(tab);
                    })
                    .show(ui);
            });
        }
    }

    fn content(self, ui: &mut Ui<'_>) {
        let tab = self.tab.get();
        ui.key(tab as u8, |ui| {
            kit::appear(ui, |ui| match tab {
                Tab::Home => home::show(ui, self),
                Tab::Components => components::show(ui, self),
                Tab::Icons => icon_browser::show(ui),
                Tab::Looks => looks::show(ui, self),
            });
        });
    }
}
