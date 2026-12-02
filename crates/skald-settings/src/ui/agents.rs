//! Agenter, drawn: the intro, then a section each for the command on the PATH, the skill and the MCP
//! server, each command in a box with its own «Kopier».

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClipboardItem, Context, FontWeight, SharedString, div, px, relative};

use super::controls::{Kind, SMALL_SIZE, button, message, section};
use super::general::tab_column;
use super::view::SettingsView;
use crate::agents::{
    AgentsTab, CLAUDE_CODE_EXAMPLE, CLAUDE_CODE_MCP, Command, INSTALL_SKILL, MCP_HEADING,
    MCP_SERVER, PATH_HEADING, SKILL_COMMAND, SKILL_HEADING, intro, mcp_help, path_help, skill_help,
};
use skald_ui::Palette;
use skald_ui::look;

impl SettingsView {
    pub(super) fn render_agents(&mut self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let say = self.model.config.language;
        let tab = AgentsTab::of(&self.setup, say);

        let mut path: Vec<AnyElement> = vec![status(&tab.path.status, tab.path.found, p)];
        if let Some(how) = &tab.path.how {
            path.push(look::help(how.clone(), p).into_any_element());
        }
        if let Some(command) = &tab.path.command {
            path.push(self.command_box(Command::Path, command.clone().into(), p, cx));
        }

        let mut skill_row = div().flex().items_center().gap(px(10.0)).child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .child(status(&tab.skill.status, tab.skill.installed, p)),
        );
        if tab.skill.can_install {
            let on_install = self.on_click(cx, |view, _, cx| view.install_skill(cx));
            skill_row = skill_row.child(
                button("install-skill", INSTALL_SKILL, Kind::Primary, p)
                    .on_click(move |event, window, cx| on_install(event, window, cx)),
            );
        }
        let mut skill: Vec<AnyElement> = vec![skill_row.into_any_element()];
        if let Some(problem) = &self.skill_message {
            skill.push(message(problem.clone(), p).into_any_element());
        }
        skill.push(self.command_box(Command::Skill, SKILL_COMMAND.into(), p, cx));

        tab_column()
            .pt(px(2.0))
            .child(look::help(intro(say), p))
            .child(section(PATH_HEADING, Some(path_help(say)), p, path))
            .child(section(SKILL_HEADING, Some(skill_help(say)), p, skill))
            .child(section(
                MCP_HEADING,
                Some(mcp_help(say)),
                p,
                [
                    self.command_box(Command::McpServer, MCP_SERVER.into(), p, cx),
                    look::help(CLAUDE_CODE_EXAMPLE, p)
                        .mt(px(2.0))
                        .into_any_element(),
                    self.command_box(Command::ClaudeCodeMcp, CLAUDE_CODE_MCP.into(), p, cx),
                ],
            ))
            .into_any_element()
    }

    /// A command on one line in its box, with «Kopier», which says «Kopiert» once it has put the whole
    /// command on the clipboard. Om shows its update command in one too.
    pub(super) fn command_box(
        &self,
        which: Command,
        command: SharedString,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let copied = self.copied_command == Some(which);
        let say = self.model.config.language;
        let text = command.clone();
        let on_copy = self.on_click(cx, move |view, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
            view.copied_command = Some(which);
            cx.notify();
        });
        div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .min_h(px(38.0))
            .pl(px(10.0))
            .pr(px(5.0))
            .py(px(5.0))
            .rounded(px(4.0))
            .bg(p.raised)
            .border_1()
            .border_color(p.edge)
            .child(
                // One line: a command too long for it is cut in the middle on screen, and «Kopier» still
                // copies all of it.
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis_middle()
                    .text_size(px(SMALL_SIZE + 0.5))
                    .line_height(relative(1.3))
                    .text_color(p.text)
                    .child(command),
            )
            .child(
                button(
                    ("copy-command", which as usize),
                    if copied {
                        say.pick("Kopiert", "Kopiert")
                    } else {
                        say.pick("Kopier", "Kopier")
                    },
                    Kind::Secondary,
                    p,
                )
                .bg(p.surface)
                .on_click(move |event, window, cx| on_copy(event, window, cx)),
            )
            .into_any_element()
    }
}

/// Whether something is in place, and where: in bold once it is.
fn status(text: &str, done: bool, p: &Palette) -> AnyElement {
    div()
        .text_color(p.text)
        .when(done, |line| line.font_weight(FontWeight::BOLD))
        .child(text.to_owned())
        .into_any_element()
}
