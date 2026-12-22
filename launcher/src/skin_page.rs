//! Controls for a saved offline player's skin, cape and arm model, with a 3D preview of the
//! character (`wardrobe_page::viewer`, the same viewer the Wardrobe uses).
use super::*;
use crate::wardrobe_page::viewer::{self, Outfit, Viewer};
use gpui::{img, RenderImage};
use horizon_launcher::skins::{self, Model};
use std::sync::Arc;

const PREVIEW_W: f32 = 170.;
const PREVIEW_H: f32 = 230.;

/// The selected offline name's preview: the viewer, what it last wore, whether the pointer is
/// turning it, its cape picture and the last error from an appearance action.
#[derive(Default)]
pub(crate) struct OfflineLook {
    key: String,
    viewer: Option<gpui::Entity<Viewer>>,
    dragging: bool,
    cape: Option<(String, Arc<RenderImage>)>,
    pub(crate) error: Option<String>,
}

impl Launcher {
    /// The appearance editor for one saved offline name: 3D preview, Steve/Alex arms, imported
    /// skin and cape, and removal of each.
    pub(crate) fn offline_look_editor(&mut self, name: &str, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let look = self.accounts.look(name);
        let viewer = self.offline_viewer(name, cx);
        let (skin_path, cape_path) = skins::files(&skins::dir(), name);

        let dragging = self.offline_look.dragging;
        let turn = |id: String, dx: f32, label: &'static str, cx: &mut Context<Self>| {
            button(id, label, Kind::Ghost, &t).on_click(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    if let Some(v) = this.offline_look.viewer.clone() {
                        v.update(cx, |v, cx| v.turn(dx, cx));
                    }
                },
            ))
        };
        let reset_id = format!("offline-look-reset-{name}");
        let reset = button(reset_id, "Reset view", Kind::Ghost, &t).on_click(cx.listener(
            |this, _: &ClickEvent, _, cx| {
                if let Some(v) = this.offline_look.viewer.clone() {
                    v.update(cx, |v, cx| v.reset(cx));
                }
            },
        ));
        let preview = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.))
            .child(
                div()
                    .w(px(PREVIEW_W))
                    .h(px(PREVIEW_H))
                    .rounded(px(8.))
                    .overflow_hidden()
                    .bg(t.well)
                    .children(viewer.map(|v| {
                        viewer::frame_with_id(
                            "offline-look-viewer",
                            v,
                            (PREVIEW_W, PREVIEW_H),
                            dragging,
                            Self::offline_look_drag(cx),
                        )
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(turn(
                        format!("offline-look-turn-left-{name}"),
                        -90.,
                        "Turn left",
                        cx,
                    ))
                    .child(reset)
                    .child(turn(
                        format!("offline-look-turn-right-{name}"),
                        90.,
                        "Turn right",
                        cx,
                    )),
            );

        // Arm model: Steve (classic arms) or Alex (slim arms).
        let classic_name = name.to_string();
        let classic = button(
            format!("offline-skin-classic-{name}"),
            if look.model == Model::Classic {
                "✓ Steve"
            } else {
                "Steve"
            },
            if look.model == Model::Classic {
                Kind::Secondary
            } else {
                Kind::Ghost
            },
            &t,
        )
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            if let Err(error) = this.save_offline_look(&classic_name, |l| l.model = Model::Classic)
            {
                this.offline_look.error = Some(error);
            }
            cx.notify();
        }));
        let slim_name = name.to_string();
        let slim = button(
            format!("offline-skin-slim-{name}"),
            if look.model == Model::Slim {
                "✓ Alex"
            } else {
                "Alex"
            },
            if look.model == Model::Slim {
                Kind::Secondary
            } else {
                Kind::Ghost
            },
            &t,
        )
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            if let Err(error) = this.save_offline_look(&slim_name, |l| l.model = Model::Slim) {
                this.offline_look.error = Some(error);
            }
            cx.notify();
        }));
        let model = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(label("Arm model", &t))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(classic)
                    .child(slim),
            )
            .child(note(
                "Steve has classic 4-pixel arms. Alex has slim 3-pixel arms.",
                &t,
            ));

        // Imported skin.
        let skin_name = name.to_string();
        let import_skin = button(
            format!("offline-skin-file-{name}"),
            "Import skin…",
            Kind::Secondary,
            &t,
        )
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.choose_offline_look(skin_name.clone(), false, cx);
        }));
        let skin_status = if look.skin && skin_path.is_file() {
            tr("Custom skin")
        } else {
            tr("Default skin")
        };
        let mut skin_row = div().flex().items_center().gap(px(4.)).child(import_skin);
        if look.skin {
            let who = name.to_string();
            skin_row = skin_row.child(
                button(
                    format!("offline-skin-default-{name}"),
                    "Remove skin",
                    Kind::Ghost,
                    &t,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Err(error) = this.save_offline_look(&who, |l| l.skin = false) {
                        this.offline_look.error = Some(error);
                    }
                    cx.notify();
                })),
            );
        }
        let skin_section = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(label("Skin", &t))
            .child(note(skin_status, &t))
            .child(skin_row)
            .child(note("PNG, 64×64 or 64×32 pixels.", &t));

        // Imported cape, with its picture beside the controls.
        let cape_name = name.to_string();
        let import_cape = button(
            format!("offline-cape-file-{name}"),
            if look.cape {
                "Change cape…"
            } else {
                "Import cape…"
            },
            Kind::Secondary,
            &t,
        )
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.choose_offline_look(cape_name.clone(), true, cx);
        }));
        let mut cape_row = div().flex().items_center().gap(px(4.)).child(import_cape);
        if look.cape {
            let who = name.to_string();
            cape_row = cape_row.child(
                button(
                    format!("offline-cape-remove-{name}"),
                    "Remove cape",
                    Kind::Ghost,
                    &t,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Err(error) = this.save_offline_look(&who, |l| l.cape = false) {
                        this.offline_look.error = Some(error);
                    }
                    cx.notify();
                })),
            );
        }
        let cape_status = if look.cape && cape_path.is_file() {
            tr("Custom cape")
        } else {
            tr("No cape")
        };
        let cape_picture = self
            .offline_look
            .cape
            .as_ref()
            .filter(|_| look.cape && cape_path.is_file())
            .map(|(_, picture)| {
                div()
                    .flex_none()
                    .w(px(40.))
                    .h(px(64.))
                    .rounded(px(4.))
                    .overflow_hidden()
                    .child(img(picture.clone()).w(px(40.)).h(px(64.)))
            });
        let cape_section = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(label("Cape", &t))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .children(cape_picture)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(note(cape_status, &t))
                            .child(cape_row)
                            .child(note("PNG, 64×32 or 22×17 pixels.", &t)),
                    ),
            );

        let error = self.offline_look.error.as_ref().map(|error| {
            div()
                .text_size(px(12.))
                .text_color(t.danger)
                .child(error.clone())
        });

        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(12.))
            .rounded(px(10.))
            .bg(t.well)
            .border_1()
            .border_color(t.outline)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap(px(14.))
                    .child(preview)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(200.))
                            .gap(px(12.))
                            .child(model)
                            .child(skin_section)
                            .child(cape_section),
                    ),
            )
            .children(error)
            .child(note(
                "Drag the preview to turn the character. Scroll to zoom. Changes apply when this offline player starts the game.",
                &t,
            ))
    }

    /// Removes one saved offline name and its skin and cape files. Other offline names and
    /// Microsoft accounts are left as they are.
    pub(crate) fn remove_offline_name(&mut self, name: &str) {
        let mut accounts = self.accounts.clone();
        accounts.remove_offline(name);
        match accounts.save() {
            Ok(()) => {
                self.accounts = accounts;
                self.offline_look.error = None;
            }
            Err(error) => self.offline_look.error = Some(error),
        }
    }

    /// The viewer entity for the selected offline name, dressed again only when its look or files
    /// changed.
    fn offline_viewer(
        &mut self,
        name: &str,
        cx: &mut Context<Self>,
    ) -> Option<gpui::Entity<Viewer>> {
        let look = self.accounts.look(name);
        let (skin_path, cape_path) = skins::files(&skins::dir(), name);
        let key = format!(
            "{}|{}|{}|{}|{}|{}|{}",
            name.to_ascii_lowercase(),
            look.model.name(),
            look.skin,
            look.cape,
            skin_preview::file_stamp(&skin_path),
            skin_preview::file_stamp(&cape_path),
            self.game_resources().display()
        );
        let viewer = self
            .offline_look
            .viewer
            .get_or_insert_with(|| cx.new(|_| Viewer::sized(PREVIEW_W, PREVIEW_H)))
            .clone();
        if self.offline_look.key != key {
            let resources = self.game_resources();
            let skin = skin_preview::preview_skin(&look, &skin_path, &resources);
            let outfit = Outfit {
                skin,
                slim: look.model == Model::Slim,
                items: Vec::new(),
            };
            self.offline_look.key = key;
            let motion = crate::sky::motion() != crate::sky::Motion::Still;
            let to = viewer.clone();
            cx.defer(move |cx| to.update(cx, |v, cx| v.dress(outfit, motion, cx)));
        }

        let cape_key = if look.cape && cape_path.is_file() {
            format!(
                "{}|{}|{}",
                name.to_ascii_lowercase(),
                skin_preview::file_stamp(&cape_path),
                self.scale
            )
        } else {
            String::new()
        };
        let cape_stale = self
            .offline_look
            .cape
            .as_ref()
            .is_none_or(|(saved, _)| saved != &cape_key);
        if cape_stale {
            let picture = if cape_key.is_empty() {
                None
            } else {
                std::fs::read(&cape_path)
                    .ok()
                    .and_then(|bytes| skins::read_cape(&bytes).ok())
                    .map(|image| {
                        let front = skins::cape_front(&image);
                        art::bake(&front, 10, 16, 4., self.scale)
                    })
            };
            self.offline_look.cape = picture.map(|p| (cape_key, p));
        }
        Some(viewer)
    }

    /// Sets whether the pointer turns the offline preview, for its hand.
    fn offline_look_drag(cx: &mut Context<Self>) -> impl Fn(bool, &mut App) + Clone + 'static {
        let page = cx.entity().downgrade();
        move |on, cx| {
            let _ = page.update(cx, |this, cx| {
                if this.offline_look.dragging != on {
                    this.offline_look.dragging = on;
                    cx.notify();
                }
            });
        }
    }

    fn choose_offline_look(&mut self, name: String, cape: bool, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(tr("Choose").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = paths.await else {
                return;
            };
            let Some(path) = paths.pop() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                let result = skins::keep(&skins::dir(), &name, &path, cape).and_then(|()| {
                    this.save_offline_look(&name, |look| {
                        if cape {
                            look.cape = true;
                        } else {
                            look.skin = true;
                        }
                    })
                });
                if let Err(error) = result {
                    this.offline_look.error = Some(error);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn save_offline_look(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut skins::Look),
    ) -> Result<(), String> {
        let mut accounts = self.accounts.clone();
        accounts.save_look(name, change)?;
        self.accounts = accounts;
        self.offline_look.error = None;
        Ok(())
    }
}

fn label(text: &'static str, t: &Theme) -> Div {
    div()
        .font_family(theme::PIXEL)
        .text_size(px(13.))
        .text_color(t.ink)
        .child(tr(text))
}

fn note(text: &str, t: &Theme) -> Div {
    div()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(t.muted)
        .child(text.to_string())
}
