[Material 3 Expressive](https://m3.material.io) for Android and the desktop.

```rust,no_run
use material3::prelude::*;

fn main() -> Result<(), Error> {
    App::new("Counter").run(|ui| {
        let count = ui.remember(|| 0);
        Column::new().padding(24.0).spaced(16.0).show(ui, |ui| {
            Text::new(format!("{} clicks", count.get())).style(TypeKey::HeadlineMedium).show(ui);
            Button::filled("Click").on_click(move || count.set(count.peek() + 1)).show(ui);
        });
    })
}
```

`cargo material new` creates an application that also runs on Android. The gallery in the
[repository](https://github.com/CluvexStudio/material3-rs) shows every component together with its code, which is
the best place to look for how something is used. Names from Jetpack Compose work in the search of this page.

# State

An interface is a function that runs again when a state it has read changes:

```rust
use material3::prelude::*;

fn settings(ui: &mut Ui<'_>, volume: State<f32>) {
    let is_muted = ui.remember(|| false);
    Row::new().spaced(8.0).align(Cross::CENTER).show(ui, |ui| {
        Slider::new(volume).label("Volume").on_change(move |v| volume.set(v)).show(ui);
        Switch::new(is_muted.get()).label("Mute").on_change(move |v| is_muted.set(v)).show(ui);
    });
}
```

[`ui.remember`](Ui::remember) keeps a state between the runs. The handle is `Copy`, so closures simply take it.
`get` reads the value and subscribes to it, `peek` only reads it, and `set` works from anywhere.

A click on the switch runs `settings` again. Dragging the slider does not, because the slider was given the state
itself and is the only thing that is drawn again. [`Val::new(move || ..)`](Val::new) does the same for a value that
is computed.

Components are builders that end with `show`. Your own components are plain functions. If one of them keeps state
and is used more than once, put its content into [`ui.component(|ui| ..)`](Ui::component), so that every use has a
state of its own.

# Layout, animation and threads

[`Row`], [`Column`], [`Stack`], [`Flow`] and [`LazyList`] arrange their content, and a [`Modifier`] changes one
element. All sizes are in dp. [`ui.layout`](Ui::layout) takes a measuring function for anything else, and
[`ui.canvas`](Ui::canvas) a drawing function. [`Modifier::cached`] and [`Canvas::cached`] keep detailed drawings
that rarely change.

[`ui.animate(target, motion)`](Ui::animate) follows a value, and [`ui.presence(..)`](Ui::presence) lets content
leave with an animation.

[`ui.load(..)`](Ui::load) runs a function on another thread, [`ui.launch(..)`](Ui::launch) a future, and
[`ui.receiver(..)`](Ui::receiver) takes messages from threads that you have started.

On Android, windows extend behind the system bars. [`ui.safe_area`](Ui::safe_area) returns the covered edges, and
[`ui.status_bar`](Ui::status_bar) picks light or dark icons.

# Large screens

```rust
use material3::prelude::*;

fn mails(ui: &mut Ui<'_>, list: fn(&mut Ui<'_>, PaneNavigator<u32>), mail: fn(&mut Ui<'_>, u32)) {
    let panes = Panes::list_detail().navigator(ui);
    PaneScaffold::new(panes)
        .list(|ui| list(ui, panes))
        .detail(|ui| panes.content(Pane::DETAIL).into_iter().for_each(|id| mail(ui, id)))
        .resizable()
        .show(ui);
}
```

`panes.go_to(Pane::DETAIL, id)` opens a mail next to the list if there is space, and on top of it on a phone, where
the back gesture returns to the list. On foldables the panes stay clear of the hinge, unless [`HingePolicy`] says
otherwise.

[`NavigationSuite`] switches between a bar, a rail and a drawer. For everything else,
[`ui.window_class()`](Ui::window_class) reports the size class of the window and [`ui.hinges()`](Ui::hinges) where
it folds.

# Themes

```rust
use material3::{prelude::*, system_colors};

let app = App::new("Notes").theme(|dark| {
    let seed = Color::rgb(0x00696e);
    let colors = system_colors(dark).unwrap_or_else(|| ColorScheme::from_seed(seed, dark));
    Theme::new(colors)
});
```

[`system_colors`] returns the wallpaper colors of Android 12 and later, or the accent color of a Linux desktop.
Typography, shapes, motion and single colors can be replaced as well, for the whole application or with
[`Theme::show`] for a part of it. [`App::font`] adds a font.

Material suggests smaller buttons, menus, lists and dialogs for a mouse. [`Theme::precise_pointer`] turns them on,
and `Preferences::current().precise_pointer` tells whether there is a mouse:

```rust
use material3::{Preferences, prelude::*};

let app = App::new("Notes").theme(|dark| {
    let theme = if dark { Theme::dark() } else { Theme::light() };
    theme.precise_pointer(Preferences::current().precise_pointer)
});
```

# Icons

```rust
use material3::prelude::*;

fn icons(ui: &mut Ui<'_>, photo: Image, is_liked: bool) {
    ui.icon(icons::HOME);
    ui.icon(icons::outlined::HOME.weight(300.0));
    ui.icon(icons::sharp::HOME.filled());

    let fill = ui.animate(is_liked as u8 as f32, ui.theme().motion.default_effects);
    Icon::new(icons::FAVORITE).fill(fill).show(ui);

    Button::tonal("Album").icon(IconSource::Picture(photo)).show(ui);
}
```

All Material Symbols are included in three styles, with every weight from 100 to 700. An application only contains
those that it uses. Wherever a component takes an icon, it also takes a picture, either in its own colors or, as a
plain [`Image`], in the color of the text.

# Settings of the system

Applications follow the language of the system and its dark mode, also while they are running. On Linux and Android,
they follow the text size and reduced motion as well, and on Android also longer timeouts, hidden password letters
and a mouse that is connected later. [`App::mode`], [`App::locale`] and [`Preferences`] override all of this.

# Accessibility

Components describe themselves to screen readers and can be used with a keyboard. Where there is no visible text,
they take a `label`. Swiping something away and pulling to refresh have no counterpart on a keyboard, as in Compose,
so offer another way.

# Tests

[`App::test`] runs an application in memory, with a clock that only the test advances:

```rust
use material3::prelude::*;

let mut t = App::new("Counter").test(|ui| {
    let count = ui.remember(|| 0);
    let label = format!("{} clicks", count.get());
    Button::filled(label).on_click(move || count.set(count.peek() + 1)).show(ui);
});
t.click("0 clicks");
assert!(t.try_find("1 clicks").is_some());
```

# Platforms

Linux and Android 8 and later are supported, Android so far tested in emulators. Windows and macOS compile, but have
not been tried yet. There is no support for iOS and the web.

# Features

Everything except `wgpu` is on by default. An application gets smaller without the features that it does not need.

| Feature | |
|---|---|
| `accessibility` | Screen readers and other assistive technology |
| `images` | PNG, JPEG and WebP decoding |
| `desktop-settings` | Settings of Linux desktops |
| `system-locale` | Language of the system; without it, only the languages you name are included |
| `complex-scripts` | Word boundaries in Thai, Lao, Khmer, Burmese, Chinese and Japanese (3 MB, not needed on Android) |
| `wgpu` | Renders with `wgpu` instead of OpenGL ES on Linux and Android |
