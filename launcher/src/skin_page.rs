//! Controls for a saved offline player's skin, cape and arm model.
use super::*;
use horizon_launcher::skins::{self, Model};
use std::path::PathBuf;

impl Launcher {
    /// Buttons for changing one offline identity's appearance.
    pub(crate) fn offline_skin_actions(&mut self, name: String, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let look = self.accounts.look(&name);
        let skin_name = name.clone();
        let skin = button("offline-skin-file", "Skin PNG…", Kind::Ghost, &t)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.choose_offline_look(skin_name.clone(), false, cx);
            }));
        let cape_name = name.clone();
        let cape = button("offline-cape-file", "Cape PNG…", Kind::Ghost, &t)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.choose_offline_look(cape_name.clone(), true, cx);
            }));
        let classic_name = name.clone();
        let classic = button(
            "offline-skin-classic",
            if look.model == Model::Classic { "✓ Steve" } else { "Steve" },
            Kind::Ghost,
            &t,
        ).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.save_offline_look(&classic_name, |l| l.model = Model::Classic);
            cx.notify();
        }));
        let slim_name = name.clone();
        let slim = button(
            "offline-skin-slim",
            if look.model == Model::Slim { "✓ Alex" } else { "Alex" },
            Kind::Ghost,
            &t,
        ).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.save_offline_look(&slim_name, |l| l.model = Model::Slim);
            cx.notify();
        }));
        let mut actions = div().flex().flex_wrap().items_center().gap(px(4.))
            .child(skin).child(cape).child(classic).child(slim);
        if look.skin {
            let who = name.clone();
            actions = actions.child(button("offline-skin-default", "Default skin", Kind::Ghost, &t)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.save_offline_look(&who, |l| l.skin = false);
                    cx.notify();
                })));
        }
        if look.cape {
            let who = name.clone();
            actions = actions.child(button("offline-cape-remove", "No cape", Kind::Ghost, &t)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.save_offline_look(&who, |l| l.cape = false);
                    cx.notify();
                })));
        }
        actions
    }

    fn choose_offline_look(&mut self, name: String, cape: bool, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(tr("Choose").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = paths.await else { return; };
            let Some(path) = paths.pop() else { return; };
            let _ = this.update(cx, |this, cx| {
                let result = skins::keep(&skins::dir(), &name, &path, cape)
                    .and_then(|()| {
                        this.save_offline_look(&name, |look| {
                            if cape { look.cape = true; } else { look.skin = true; }
                        });
                        Ok(())
                    });
                if let Err(error) = result {
                    this.sign_in_state = Some(SignInState::Done(Err(error)));
                }
                cx.notify();
            });
        }).detach();
    }

    fn save_offline_look(&mut self, name: &str, change: impl FnOnce(&mut skins::Look)) {
        let mut accounts = self.accounts.clone();
        let mut look = accounts.look(name);
        change(&mut look);
        accounts.looks.insert(name.to_ascii_lowercase(), look);
        match accounts.save() {
            Ok(()) => self.accounts = accounts,
            Err(error) => self.sign_in_state = Some(SignInState::Done(Err(error))),
        }
    }
}
