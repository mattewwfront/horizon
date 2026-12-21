//! Reinstall every native mod of an instance from Horizon's registry, then repin them to the
//! instance's Horizon revision. Runs on a background thread; reports progress and the final result
//! through the launcher's message channel, so the UI stays responsive and cancellable.
use crate::i18n::trf;
use crate::instances;
use crate::native_mods::{self, Progress, Stage, CANCELLED};
use std::sync::mpsc::Sender;

/// Reinstall `installed` mods for `instance`, repin them to `revision`, and send the outcome to
/// `done` as [`crate::backend::Msg::NativeModsUpdated`]. Progress goes through `tx`.
pub fn run(
    instance: instances::Instance,
    base: String,
    revision: String,
    installed: Vec<String>,
    tx: Sender<crate::backend::Msg>,
    done: Sender<crate::backend::Msg>,
) {
    let count = installed.len();
    let mut result: Result<(), String> = Ok(());
    for (i, id) in installed.iter().enumerate() {
        if native_mods::cancelled() {
            result = Err(CANCELLED.to_string());
            break;
        }
        let _ = tx.send(crate::backend::Msg::NativeProgress(
            trf(
                "Updating {mod} ({current} of {count})…",
                &[
                    ("mod", id),
                    ("current", &(i + 1).to_string()),
                    ("count", &count.to_string()),
                ],
            ),
            Progress {
                stage: Stage::Prepare,
                fraction: Some(i as f32 / count as f32),
            },
        ));
        if let Err(error) = crate::browser::horizon::reinstall(
            id,
            &instance.home,
            &|line, f| {
                let _ = tx.send(crate::backend::Msg::NativeProgress(
                    trf(
                        "Updating {mod} ({current} of {count}): {line}",
                        &[
                            ("mod", id),
                            ("current", &(i + 1).to_string()),
                            ("count", &count.to_string()),
                            ("line", line),
                        ],
                    ),
                    Progress {
                        stage: Stage::Prepare,
                        fraction: Some((i as f32 + f) / count as f32),
                    },
                ));
            },
        ) {
            result = Err(format!("{id}: {error}"));
            break;
        }
    }
    let result = result
        .and_then(|()| native_mods::repin_installed(&instance.home, &revision).map(|_| ()))
        .map(|()| (instance, base));
    let _ = done.send(crate::backend::Msg::NativeModsUpdated(result));
}
