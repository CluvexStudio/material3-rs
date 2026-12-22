use material3_ui::{Anchored, Motion, State, Ui};

#[derive(Clone, Copy)]
pub(crate) struct Wishes(State<u32>);

impl Wishes {
    #[track_caller]
    pub fn new<T: Copy + PartialEq + 'static>(
        ui: &mut Ui<'_>,
        position: Anchored<T>,
        value: T,
        motion: Motion,
    ) -> Self {
        ui.component(|ui| {
            let count = ui.remember(|| 0u32);
            ui.scope(move |ui| {
                ui.effect((value, count.get()), move || {
                    if !position.is_dragged() && position.target() != value {
                        position.animate_to(value, motion);
                    }
                });
            });
            Self(count)
        })
    }

    pub fn add(self) {
        self.0.update(|count| *count += 1);
    }
}
