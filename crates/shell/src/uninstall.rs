//! Uninstall Impulse: what goes, what the user may keep, then the app quits and `updater`'s copy of it removes the rest.

use std::{env, fs, path::PathBuf};

use blocking::unblock;
use gpui_kit::{
    App, AsyncApp, Context, Div, Entity, IntoElement, Render, SharedString, Task, WeakEntity, Window,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Key;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{DialogHandle, Press, Size, Variant, button, callout, checkbox, dialog, icon, spinner, styled, text},
};
use updater::Remover;

use crate::{
    run::Runs,
    sync::Syncer,
    ui::{
        assets::Icon,
        dialog::{Kept, card, form, row, show},
        key, redraw_on,
        text::{sized, t},
    },
    update::Updates,
};

/// The press on Uninstall in Resources.
pub struct AskUninstall;

pub struct Uninstall {
    runs: Entity<Runs>,
    sync: Entity<Syncer>,
    updates: Entity<Updates>,
    /// The data folder as shown: where it really is, when it was moved behind a link.
    data: SharedString,
    exe: PathBuf,
    /// Its bytes, once counted.
    size: Option<u64>,
    /// Windows Firewall has a rule for the executable; none until it is known.
    rule: Option<bool>,
    drop_rule: bool,
    wipe_store: bool,
    /// What it does now; its buttons wait.
    step: Option<Key>,
    failed: Option<Key>,
    dialog: Option<DialogHandle>,
    _looks: Task<()>,
    _work: Task<()>,
}

/// Opens the dialog that asks; `data` is the folder Impulse keeps everything in.
pub fn open(runs: Entity<Runs>, sync: Entity<Syncer>, updates: Entity<Updates>, data: PathBuf, window: &mut Window, cx: &mut App) {
    let exe = match env::current_exe() {
        Ok(exe) => exe,
        Err(e) => return log::warn!("no path for the executable: {e}"),
    };
    let view = cx.new(|cx| Uninstall::new(runs, sync, updates, data, exe, cx));
    let shown = view.clone();
    // Its work is not to be cut by a press beside it: only its buttons close it.
    let asked = dialog(t(cx, key::UNINSTALL_TITLE), move |_, _, cx| card(t(cx, key::UNINSTALL_TITLE), None, shown.clone(), cx));
    let handle = show(asked.persistent(), window, cx);
    view.update(cx, |view, _| view.dialog = handle);
}

impl Uninstall {
    fn new(
        runs: Entity<Runs>,
        sync: Entity<Syncer>,
        updates: Entity<Updates>,
        data: PathBuf,
        exe: PathBuf,
        cx: &mut Context<Self>,
    ) -> Self {
        redraw_on(&[&runs, &sync], cx);
        let real = fs::canonicalize(&data).unwrap_or(data);
        let shown = real.display().to_string();
        let program = exe.clone();
        let looks = cx.spawn(async move |view, cx| {
            let rule = unblock(move || firewall::has_rule(&program)).await;
            view.update(cx, |view: &mut Self, cx| (view.rule = Some(rule), cx.notify())).ok();
            let size = unblock(move || disk::size(&real)).await;
            view.update(cx, |view, cx| (view.size = Some(size), cx.notify())).ok();
        });
        Self {
            runs,
            sync,
            updates,
            data: shown.trim_start_matches(r"\\?\").to_owned().into(),
            exe,
            size: None,
            rule: None,
            drop_rule: true,
            wipe_store: false,
            step: None,
            failed: None,
            dialog: None,
            _looks: looks,
            _work: Task::ready(()),
        }
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        (self.step, self.failed) = (Some(key::UNINSTALL_STEP_COPY), None);
        self._work = cx.spawn(async move |view, cx| {
            let failed = Self::work(&view, cx).await.err();
            view.update(cx, |view, cx| {
                (view.step, view.failed) = (view.step.filter(|_| failed.is_none()), failed);
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    /// The steps that may fail come before anything is lost, and the quit last.
    async fn work(view: &WeakEntity<Self>, cx: &mut AsyncApp) -> Result<(), Key> {
        let Ok((exe, rule, wipe)) =
            view.read_with(cx, |view, cx| (view.exe.clone(), view.rule == Some(true) && view.drop_rule, view.wipes(cx)))
        else {
            return Ok(());
        };
        if updater::protected(&exe) {
            return Err(key::UNINSTALL_DENIED);
        }
        let program = exe.clone();
        let remover = unblock(move || Remover::new(&program)).await.map_err(|e| {
            log::warn!("uninstall: {e:#}");
            key::UNINSTALL_FAILED
        })?;
        if rule {
            Self::at(view, key::UNINSTALL_STEP_RULE, cx);
            match unblock(move || firewall::forget(&exe)).await {
                Ok(true) => _ = view.update(cx, |view, _| view.rule = Some(false)),
                Ok(false) => return Err(key::UNINSTALL_RULE_DECLINED),
                Err(e) => {
                    log::warn!("uninstall: {e:#}");
                    return Err(key::UNINSTALL_RULE_FAILED);
                }
            }
        }
        if wipe {
            Self::at(view, key::UNINSTALL_STEP_DRIVE, cx);
            if let Ok(wiped) = view.update(cx, |view, cx| view.sync.update(cx, |sync, cx| sync.wipe(cx))) {
                wiped.await.map_err(|failure| {
                    log::warn!("uninstall: the store not emptied: {failure}");
                    key::UNINSTALL_DRIVE_FAILED
                })?;
            }
        }
        view.update(cx, |view, cx| view.leave(remover, cx)).unwrap_or(Ok(()))
    }

    fn at(view: &WeakEntity<Self>, step: Key, cx: &mut AsyncApp) {
        view.update(cx, |view, cx| (view.step = Some(step), cx.notify())).ok();
    }

    fn leave(&mut self, remover: Remover, cx: &mut Context<Self>) -> Result<(), Key> {
        // A phone may have started a trainer meanwhile.
        if self.runs.read(cx).is_active() {
            return Err(key::STOP_FIRST);
        }
        remover.start(&t(cx, key::UNINSTALL_IN_USE)).map_err(|e| {
            log::warn!("uninstall: {e:#}");
            key::UNINSTALL_FAILED
        })?;
        self.updates.update(cx, |updates, _| updates.stand_down());
        cx.quit();
        Ok(())
    }

    /// The store's copy goes too: asked for, and still in reach.
    fn wipes(&self, cx: &App) -> bool {
        self.wipe_store && self.sync.read(cx).connected()
    }
}

impl Render for Uninstall {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let lead = |glyph: Icon| icon(glyph.path(), 16., tk.color.text_3).into_any_element();
        let folder = match self.size {
            Some(size) => format!("{} · {}", sized(cx, size), self.data).into(),
            None => self.data.clone(),
        };
        let goes = v_flex().child(row(lead(Icon::Folder), t(cx, key::UNINSTALL_DATA), Some(folder), None, cx)).child(row(
            lead(Icon::Cpu),
            t(cx, key::UNINSTALL_APP),
            Some(self.exe.display().to_string().into()),
            None,
            cx,
        ));
        let rule = (self.rule == Some(true)).then(|| {
            self.choice(key::UNINSTALL_RULE, key::UNINSTALL_RULE_HINT, self.drop_rule, |view| view.drop_rule = !view.drop_rule, cx)
        });
        let store = self.sync.read(cx).connected().then(|| {
            self.choice(key::UNINSTALL_DRIVE, key::UNINSTALL_DRIVE_HINT, self.wipe_store, |view| view.wipe_store = !view.wipe_store, cx)
        });
        let busy = self.runs.read(cx).is_active();
        // What a trainer holds back is said by itself, not twice.
        let failed = self.failed.filter(|_| !busy).or(busy.then_some(key::STOP_FIRST));
        let failed = failed.map(|why| callout(Role::Danger, t(cx, why)).glyph(Icon::Warn.path()));
        let words = |words| styled(gpui_kit::div(), Text::Body, tk).text_color(tk.color.text_2).child(t(cx, words));
        form(cx)
            .child(words(key::UNINSTALL_BODY))
            .child(goes)
            .children(rule)
            .children(store)
            .child(text(Text::Hint, t(cx, key::UNINSTALL_STAYS), cx).text_color(tk.color.text_3))
            .children(failed)
            .child(self.foot(busy, cx))
    }
}

impl Uninstall {
    /// Something the user may keep, ticked while it goes.
    fn choice(&self, name: Key, hint: Key, on: bool, flip: fn(&mut Self), cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let check =
            checkbox(name.0, t(cx, name), on, cx).labelled().disabled(self.step.is_some()).on_press(cx.listener(move |view, _, _, cx| {
                flip(view);
                cx.notify();
            }));
        v_flex().gap(tk.u(1.)).child(check).child(text(Text::Hint, t(cx, hint), cx).text_color(tk.color.text_3).pl(tk.u(6.)))
    }

    /// Where the work is, beside the buttons it holds back.
    fn foot(&self, busy: bool, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let step = self.step.map(|step| {
            let turning = spinner(Icon::Sync.path(), 14., tk.color.info.ink, cx);
            h_flex().flex_1().min_w_0().gap(tk.u(2.)).child(turning).child(text(Text::Label, t(cx, step), cx).text_color(tk.color.text_2))
        });
        let working = self.step.is_some();
        h_flex()
            .justify_end()
            .gap(tk.u(2.))
            .children(step)
            .child(
                button("uninstall-cancel", t(cx, key::CANCEL), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press_unless(working, cx.listener(|view, _, window, cx| view.dialog.close(window, cx))),
            )
            .child(
                button("uninstall-yes", t(cx, key::UNINSTALL), Variant::Solid, Role::Danger, Size::Md, cx)
                    .on_press_unless(working || busy || self.rule.is_none(), cx.listener(|view, _, _, cx| view.start(cx))),
            )
    }
}
