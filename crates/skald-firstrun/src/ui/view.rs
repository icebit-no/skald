//! The window's one view: the band with the steps, the step shown, and the buttons that move between
//! steps.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::RadioGroup;
use gpui_kit::base::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Axis, ClickEvent, Context, Div, Entity, FocusHandle, FontWeight, Render,
    Subscription, Task, Window, div, px, relative,
};
use skald_ui::Palette;
use skald_ui::look::{self, focus_ring};

use super::controls::{self, OnChoose, OnClick, SMALL_SIZE, TEXT_SIZE};
use super::{CloseWindow, OnAction};
use crate::action::{Action, Permission};
use crate::download::DownloadView;
use crate::format;
use crate::model::{FirstRunModel, PermissionChecks, Permissions, Platform, TestDictation};
use crate::model_list::{self, ModelRow};
use crate::permissions::{self, PermissionRow};
use crate::steps::{self, Footer, Step};
use crate::test_step::{TestView, field_placeholder};
use crate::welcome;

pub(super) const KEY_CONTEXT: &str = "SkaldFirstRun";

/// How often the permissions are read while one is missing. A grant is made in System Settings or the
/// system's prompt, which keep the front, so the window would not see it until it came back to the front.
const PERMISSIONS_EVERY: Duration = Duration::from_secs(1);

pub(crate) struct FirstRunView {
    model: FirstRunModel,
    step: Step,
    on_action: OnAction,
    checks: Rc<PermissionChecks>,
    permissions: Permissions,
    /// The system's prompt for Accessibility shows once; after it, only System Settings can grant it.
    asked_for_accessibility: bool,
    /// Where the test take is inserted.
    field: Entity<InputState>,
    /// The colours the field was last given.
    styled: Option<Palette>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
    _watching_permissions: Task<()>,
}

impl FirstRunView {
    pub(super) fn new(
        model: FirstRunModel,
        checks: Rc<PermissionChecks>,
        on_action: OnAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let placeholder = field_placeholder(model.language);
        let field = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let subscriptions = vec![
            cx.observe_window_appearance(window, |_, _, cx| cx.notify()),
            cx.observe_window_activation(window, |view, window, cx| {
                if window.is_window_active() {
                    view.check_permissions(window, cx);
                }
            }),
            cx.subscribe_in(&field, window, |_, _, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
        ];
        let closing = on_action.clone();
        window.on_window_should_close(cx, move |_, cx| {
            let closing = closing.clone();
            cx.defer(move |cx| closing(Action::Closed, cx));
            true
        });

        // ⌘W reaches the view only once something in it has the focus.
        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let watching_permissions = cx.spawn_in(window, async move |view, cx| {
            loop {
                cx.background_executor().timer(PERMISSIONS_EVERY).await;
                let watched = view.update_in(cx, |view, window, cx| {
                    view.watch_permissions(window, cx);
                });
                if watched.is_err() {
                    break;
                }
            }
        });

        let permissions = checks.read(model.platform, false);
        let mut view = Self {
            step: Step::first_open(&model, &permissions),
            model,
            on_action,
            checks,
            permissions,
            asked_for_accessibility: false,
            field,
            styled: None,
            focus,
            _subscriptions: subscriptions,
            _watching_permissions: watching_permissions,
        };
        view.focus_field_for_test(window, cx);
        view
    }

    pub(super) fn set_model(
        &mut self,
        model: FirstRunModel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let before = std::mem::replace(&mut self.model, model);
        if before.language != self.model.language {
            let say = self.model.language;
            window.set_window_title(super::window_title(say));
            self.field.update(cx, |field, cx| {
                field.set_placeholder(field_placeholder(say), window, cx);
            });
        }
        if before.test != self.model.test {
            match self.model.test {
                // Each take is inserted into an empty field, so what it shows is that take's text.
                TestDictation::Recording => {
                    self.field
                        .update(cx, |field, cx| field.set_value("", window, cx));
                }
                TestDictation::Listening => self.focus_field_for_test(window, cx),
                _ => {}
            }
        }
        cx.notify();
    }

    /// Reads the permissions again; true when one is granted that was not before.
    pub(super) fn check_permissions(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let permissions = self
            .checks
            .read(self.model.platform, self.asked_for_accessibility);
        let newly_granted = permissions.newly_granted(&self.permissions);
        if permissions != self.permissions {
            self.permissions = permissions;
            self.focus_field_for_test(window, cx);
            cx.notify();
        }
        newly_granted
    }

    /// While a permission is missing, reads them again, and brings the window back to the front once one
    /// is granted, from behind System Settings or wherever the system's prompt left it.
    fn watch_permissions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.permissions.granted(self.model.platform) {
            return;
        }
        if self.check_permissions(window, cx) {
            skald_ui::bring_to_front(window, cx);
        }
    }

    /// Gives the test's field the focus while the test step shows and can run, so the take is inserted
    /// there.
    fn focus_field_for_test(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.step == Step::Test && self.model.ready(&self.permissions) {
            self.field.update(cx, |field, cx| field.focus(window, cx));
        }
    }

    /// Sends the action to the app once this update is done.
    fn send(&mut self, action: Action, cx: &mut Context<Self>) {
        if action == Action::RequestAccess(Permission::Accessibility) {
            self.asked_for_accessibility = true;
        }
        let on_action = self.on_action.clone();
        cx.defer(move |cx| on_action(action, cx));
    }

    fn on_click(
        &self,
        cx: &Context<Self>,
        act: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> OnClick {
        Box::new(cx.listener(move |view, _: &ClickEvent, window, cx| act(view, window, cx)))
    }

    fn sending(&self, action: Action, cx: &Context<Self>) -> OnClick {
        self.on_click(cx, move |view, _, cx| view.send(action, cx))
    }

    fn go_to(&self, step: Step, cx: &Context<Self>) -> OnClick {
        self.on_click(cx, move |view, window, cx| {
            // Going on from the welcome step, by any way, is what writes its choices.
            if view.step == Step::Welcome && step != Step::Welcome {
                view.send(Action::WelcomeDone, cx);
            }
            view.step = step;
            view.focus_field_for_test(window, cx);
            cx.notify();
        })
    }

    /// Gives the field the window's colours, once each time they change: with the system's appearance, or
    /// with Omarchy's theme.
    fn style_field(&mut self, palette: &Palette, cx: &mut Context<Self>) {
        if self.styled == Some(*palette) {
            return;
        }
        self.styled = Some(*palette);
        let style = skald_ui::input_style(palette);
        self.field
            .update(cx, |field, _| field.set_editor_style(style));
    }

    fn close(&mut self, _: &CloseWindow, window: &mut Window, cx: &mut Context<Self>) {
        self.send(Action::Closed, cx);
        window.remove_window();
    }

    /// The welcome above the step shown.
    fn header(&self, p: &Palette) -> Div {
        let say = self.model.language;
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .font_family(skald_ui::fonts::DISPLAY)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(look::TITLE_SIZE))
                    .line_height(relative(1.2))
                    .text_color(p.text)
                    .child(say.pick("Velkommen til Skald", "Velkomen til Skald")),
            )
            .child(controls::quiet(steps::intro(&self.model), p))
    }

    /// The band along the top: the wordmark, and the steps as tabs.
    fn step_bar(&self, p: &Palette, cx: &Context<Self>) -> Div {
        let say = self.model.language;
        let mut steps = div().flex().gap(px(2.0));
        for (index, step) in Step::shown(&self.model).into_iter().enumerate() {
            let current = step == self.step;
            let label = steps::spoken(step, &self.model);
            let go = self.go_to(step, cx);
            steps = steps.child(
                controls::step_tab(
                    ("step", index),
                    controls::step_marker(
                        step.number(&self.model),
                        step.is_done(&self.model, &self.permissions),
                        current,
                        p,
                    ),
                    step.label(say),
                    label,
                    current,
                    p,
                )
                .on_click(move |event, window, cx| go(event, window, cx)),
            );
        }
        look::band(p).child(steps)
    }

    fn welcome_step(&self, p: &Palette, cx: &Context<Self>) -> Vec<AnyElement> {
        let say = self.model.language;
        let start_at_login = self
            .model
            .welcome
            .is_none_or(|welcome| welcome.start_at_login);
        let languages = controls::segmented(
            "language",
            welcome::LANGUAGES.map(|(language, label)| (label, language == say)),
            p,
            |index| {
                let (language, _) = welcome::LANGUAGES[index];
                self.sending(Action::Language(language), cx)
            },
        );
        let login = controls::checkbox_row(
            "start-at-login",
            welcome::login_label(say),
            start_at_login,
            p,
            self.sending(Action::StartAtLogin(!start_at_login), cx),
        );
        vec![
            controls::heading(welcome::language_heading(say), p).into_any_element(),
            controls::quiet(welcome::language_help(say), p).into_any_element(),
            languages.into_any_element(),
            controls::heading(welcome::login_heading(say), p)
                .pt(px(8.0))
                .into_any_element(),
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(login)
                .child(controls::quiet(welcome::login_help(say), p).pl(px(24.0)))
                .into_any_element(),
            controls::note(welcome::later(say), p)
                .mt(px(8.0))
                .into_any_element(),
        ]
    }

    /// The models to choose between, as a radio group: the arrow keys move the choice, Tab stops at the
    /// chosen one. While a download runs none can be chosen.
    fn model_list(&self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let say = self.model.language;
        let rows = model_list::rows(&self.model);
        let size = rows.len();
        let focus = controls::focus_handles("model-choice", size, window, cx);
        let ids: Vec<&'static str> = rows.iter().map(|row| row.id).collect();
        let choose: OnChoose = {
            let send = cx.listener(move |view, index: &usize, _, cx| {
                if let Some(id) = ids.get(*index)
                    && *id != view.model.model.id
                    && view.model.can_choose_model()
                {
                    view.send(Action::ChooseModel(id), cx);
                }
            });
            std::rc::Rc::new(move |index, window, cx| send(&index, window, cx))
        };
        let group = RadioGroup::new("model-choice")
            .axis(Axis::Vertical)
            .aria_label(say.pick("Talemodell", "Talemodell"))
            .flex()
            .flex_col()
            .rounded(px(5.0))
            .border_1()
            .border_color(p.line)
            .bg(p.surface)
            .children(
                rows.iter()
                    .enumerate()
                    .map(|(index, row)| self.model_option(index, size, row, &focus, &choose, p)),
            );
        let mut list = div().flex().flex_col().gap(px(6.0)).child(group);
        if !self.model.can_choose_model() {
            list = list.child(controls::quiet(model_list::locked_note(say), p));
        }
        list.into_any_element()
    }

    fn model_option(
        &self,
        index: usize,
        size: usize,
        row: &ModelRow,
        focus: &std::rc::Rc<[FocusHandle]>,
        choose: &OnChoose,
        p: &Palette,
    ) -> impl IntoElement {
        let pp = *p;
        let label = format!("{}, {}", row.name, row.line);
        let colour = if row.enabled || row.selected {
            p.text
        } else {
            p.faint
        };
        controls::radio_option(
            "model-choice",
            index,
            size,
            row.selected,
            row.enabled,
            label,
            focus,
            choose,
        )
        .flex()
        .items_center()
        .gap(px(10.0))
        .min_h(px(44.0))
        .px(px(12.0))
        .py(px(5.0))
        .when(index > 0, |option| option.border_t_1().border_color(p.line))
        .when(row.enabled && !row.selected, |option| {
            option.cursor_pointer()
        })
        .focus_visible(move |style| style.shadow(focus_ring(&pp)))
        .child(look::radio(row.selected, row.enabled, p))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(div().text_color(colour).child(row.name))
                        .when(row.beta, |name| name.child(controls::tag("beta", p))),
                )
                .child(
                    div()
                        .text_size(px(SMALL_SIZE))
                        .text_color(p.quiet)
                        .child(row.line.clone()),
                ),
        )
    }

    fn model_step(
        &self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let say = self.model.language;
        let card_info = &self.model.model;
        let view = DownloadView::of(&self.model.download, card_info, say);
        let mut card = controls::card(p)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child(card_info.name),
                    )
                    .child(controls::tag(card_info.licence, p))
                    .child(div().flex_1())
                    .child(controls::quiet(format::size(card_info.size), p)),
            )
            .child(controls::quiet(card_info.credit_in(say), p));

        if let Some(fraction) = view.progress.or(view.busy.then_some(0.0)) {
            card = card.child(div().pt(px(4.0)).child(controls::progress_bar(
                "download",
                fraction,
                view.busy,
                view.status.clone().into(),
                p,
            )));
        }
        let mut status = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .gap(px(6.0))
                    .text_size(px(TEXT_SIZE))
                    .text_color(p.text)
                    .when(view.done, |line| {
                        line.child(div().text_color(p.done).child("✓"))
                    })
                    .child(view.status.clone()),
            );
        if let Some(detail) = &view.detail {
            status = status.child(controls::quiet(detail.clone(), p));
        }
        if let Some(error) = &view.error {
            status = status.child(controls::warning(error.clone(), p));
        }
        let mut row = div().flex().items_start().gap(px(12.0)).child(status);
        if let Some(spec) = &view.button {
            row = row.child(controls::spec_button(
                "download-button",
                spec,
                p,
                self.sending(spec.action, cx),
            ));
        }
        card = card.child(row);

        let intro = say.pick(
            "Skald gjenkjenner talen din her på maskinen. Modellen lastes ned én gang, og ingenting \
             sendes fra maskinen. Du kan bytte senere under Innstillinger › Talemodell.",
            "Skald kjenner att talen din her på maskina. Modellen blir lasta ned éin gong, og \
             ingenting blir sendt frå maskina. Du kan byte seinare under Innstillingar › Talemodell.",
        );
        let mut elements = vec![
            controls::heading(say.pick("Velg talemodell", "Vel talemodell"), p).into_any_element(),
            controls::quiet(intro, p).into_any_element(),
            self.model_list(p, window, cx),
            card.into_any_element(),
            controls::quiet(card_info.origin_in(say), p).into_any_element(),
        ];
        if self.model.no_vulkan {
            elements.push(controls::warning(crate::no_vulkan(say), p).into_any_element());
        }
        elements
    }

    fn permissions_step(&self, p: &Palette, cx: &Context<Self>) -> Vec<AnyElement> {
        let say = self.model.language;
        let mac = self.model.platform == Platform::MacOs;
        let rows = permissions::rows(
            self.model.platform,
            &self.permissions,
            &self.model.listed_as,
            say,
        );
        let all_granted = rows.iter().all(|row| row.granted);
        let mut card = controls::card(p).gap(px(0.0)).p(px(0.0));
        for (index, row) in rows.iter().enumerate() {
            card = card.child(self.permission_row(index, row, p, cx));
        }
        let mut elements = vec![
            controls::heading(say.pick("Gi Skald tilgang", "Gi Skald tilgang"), p)
                .into_any_element(),
            controls::quiet(
                if mac {
                    say.pick(
                        "macOS spør om lov før et program kan bruke mikrofonen og tastaturet.",
                        "macOS spør om lov før eit program kan bruke mikrofonen og tastaturet.",
                    )
                } else {
                    say.pick(
                        "Skald trenger mikrofonen for å høre det du sier.",
                        "Skald treng mikrofonen for å høyre det du seier.",
                    )
                },
                p,
            )
            .into_any_element(),
            card.into_any_element(),
        ];
        if mac && !all_granted {
            if let Some(note) = permissions::started_from_note(&self.model.listed_as, say) {
                elements.push(controls::note(note, p).into_any_element());
            }
            let come_back = permissions::come_back_note(&self.model.listed_as, say);
            elements.push(controls::quiet(come_back, p).into_any_element());
        }
        if mac {
            elements.push(controls::note(permissions::clipboard_note(say), p).into_any_element());
        }
        elements
    }

    fn permission_row(
        &self,
        index: usize,
        row: &PermissionRow,
        p: &Palette,
        cx: &Context<Self>,
    ) -> Div {
        let marker = div()
            .flex_none()
            .size(px(22.0))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(SMALL_SIZE))
            .font_weight(FontWeight::BOLD)
            .map(|marker| {
                if row.granted {
                    marker
                        .bg(p.gold)
                        .border_1()
                        .border_color(p.gold_edge)
                        .text_color(p.on_gold)
                        .child("✓")
                } else {
                    marker
                        .border_1()
                        .border_color(if row.refused { p.ochre } else { p.edge })
                }
            });
        let state_color = if row.granted {
            p.done
        } else if row.refused {
            p.ochre
        } else {
            p.quiet
        };
        let mut text = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_x(px(6.0))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child(row.name),
                    )
                    .child(div().text_color(p.quiet).child(row.purpose)),
            )
            .child(
                div()
                    .text_size(px(SMALL_SIZE))
                    .text_color(state_color)
                    .child(row.state),
            );
        if let Some(hint) = &row.hint {
            text = text.child(controls::quiet(hint.clone(), p));
        }
        let mut line = div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .px(px(14.0))
            .py(px(12.0))
            .when(index > 0, |line| line.border_t_1().border_color(p.line))
            .child(marker)
            .child(text);
        if let Some(spec) = &row.button {
            line = line.child(controls::spec_button(
                ("permission", index),
                spec,
                p,
                self.sending(spec.action, cx),
            ));
        }
        line
    }

    fn test_step(&self, p: &Palette, window: &Window, cx: &Context<Self>) -> Vec<AnyElement> {
        let say = self.model.language;
        let field = self.field.read(cx).value();
        let view = TestView::of(&self.model, &self.permissions, &field);
        let waiting = view.waiting_for.is_some();
        let mut card = controls::card(p)
            .items_center()
            .py(px(28.0))
            .gap(px(12.0))
            .child(
                div()
                    .font_family(skald_ui::fonts::DISPLAY)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(look::TITLE_SIZE))
                    .text_color(if waiting { p.faint } else { p.text })
                    .child(view.instruction.clone()),
            );
        if let Some(waiting_for) = view.waiting_for {
            card = card.child(controls::quiet(waiting_for, p));
        }
        if view.field {
            card = card.child(controls::field(&self.field, p, window, cx));
        }
        if let Some(heard) = &view.heard {
            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.0))
                    .w_full()
                    .child(controls::quiet(
                        say.pick("Skald hørte:", "Skald høyrde:"),
                        p,
                    ))
                    .child(
                        div()
                            .w_full()
                            .px(px(14.0))
                            .py(px(10.0))
                            .rounded(px(4.0))
                            .bg(p.raised)
                            .border_1()
                            .border_color(p.edge)
                            .text_size(px(17.0))
                            .text_color(p.text)
                            .flex()
                            .justify_center()
                            .child(heard.clone()),
                    ),
            );
        }
        if let Some(problem) = &view.problem {
            card = card.child(controls::warning(problem.clone(), p));
        }
        if let Some(status) = &view.status {
            card = card.child(controls::quiet(status.clone(), p));
        }
        if let Some(spec) = &view.button {
            card = card.child(controls::spec_button(
                "test-button",
                spec,
                p,
                self.sending(spec.action, cx),
            ));
        }
        let mut elements = vec![
            controls::heading(say.pick("Prøv en diktering", "Prøv ei diktering"), p)
                .into_any_element(),
            controls::quiet(
                say.pick(
                    "Prøven går hele veien: Skald hører deg, gjenkjenner talen og setter teksten inn \
                     i feltet nedenfor, slik den blir satt inn der markøren står.",
                    "Prøva går heile vegen: Skald høyrer deg, kjenner att talen og set teksten inn i \
                     feltet nedanfor, slik han blir sett inn der markøren står.",
                ),
                p,
            )
            .into_any_element(),
            card.into_any_element(),
        ];
        if waiting {
            let mut links = div().flex().gap(px(8.0));
            if !Step::Model.is_done(&self.model, &self.permissions) {
                links = links.child(controls::button(
                    "to-model",
                    say.pick("Til talemodellen", "Til talemodellen"),
                    false,
                    true,
                    p,
                    self.go_to(Step::Model, cx),
                ));
            }
            if !Step::Permissions.is_done(&self.model, &self.permissions) {
                links = links.child(controls::button(
                    "to-permissions",
                    say.pick("Til tilgangene", "Til tilgangane"),
                    false,
                    true,
                    p,
                    self.go_to(Step::Permissions, cx),
                ));
            }
            elements.push(links.into_any_element());
        }
        elements
    }

    fn footer(&self, p: &Palette, cx: &Context<Self>) -> Div {
        let say = self.model.language;
        let footer = Footer::of(self.step, &self.model, &self.permissions);
        let mut buttons = div().flex().gap(px(8.0));
        if let Some(previous) = self.step.previous(&self.model) {
            buttons = buttons.child(controls::button(
                "back",
                say.pick("Tilbake", "Tilbake"),
                false,
                true,
                p,
                self.go_to(previous, cx),
            ));
        }
        if let Some(next) = self.step.next(&self.model) {
            buttons = buttons.child(controls::button(
                "next",
                say.pick("Neste", "Neste"),
                self.step.is_done(&self.model, &self.permissions),
                true,
                p,
                self.go_to(next, cx),
            ));
        }
        if let Some(finish) = footer.finish {
            buttons = buttons.child(controls::button(
                "done",
                finish.label,
                finish.primary,
                finish.enabled,
                p,
                self.on_click(cx, |view, window, cx| {
                    view.send(Action::Done, cx);
                    window.remove_window();
                }),
            ));
        }
        div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .px(px(look::GUTTER))
            .py(px(14.0))
            .border_t_1()
            .border_color(p.line)
            .bg(p.surface)
            .child(
                div()
                    .flex_1()
                    .text_size(px(SMALL_SIZE))
                    .text_color(p.quiet)
                    .children(footer.download_note),
            )
            .child(buttons)
    }
}

impl Render for FirstRunView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window, cx);
        self.style_field(&p, cx);
        let content = match self.step {
            Step::Welcome => self.welcome_step(&p, cx),
            Step::Model => self.model_step(&p, window, cx),
            Step::Permissions => self.permissions_step(&p, cx),
            Step::Test => self.test_step(&p, window, cx),
        };
        look::window(&p)
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::close))
            .child(self.step_bar(&p, cx))
            .child(
                div()
                    .id("step")
                    .flex_1()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .px(px(look::GUTTER))
                    .pt(px(16.0))
                    .pb(px(20.0))
                    .child(self.header(&p).pb(px(6.0)))
                    .children(content),
            )
            .child(self.footer(&p, cx))
    }
}
