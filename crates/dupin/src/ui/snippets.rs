use rune::Tx;

use super::{Busy, PendingPaste, Ui};

pub(super) struct SnippetRun {
    text: String,
    now: dupin_core::snippets::LocalTime,
}

impl SnippetRun {
    fn now(text: String) -> Self {
        Self {
            text,
            now: dupin_mac::clock::now(),
        }
    }
}

pub(super) enum Delivery {
    Copy,
    Paste,
    Extension(dupin_extension_bridge::PastePermit),
}

pub(super) enum RowText {
    Plain(String),
    Template(SnippetRun),
}

impl RowText {
    pub(super) fn new(text: String, template: bool) -> Self {
        if template {
            Self::Template(SnippetRun::now(text))
        } else {
            Self::Plain(text)
        }
    }
}

impl Ui {
    pub(crate) fn snippets_changed(&mut self, tx: &mut Tx) {
        let config = self.configuration.values.borrow().clone();
        self.apply_config(&config, tx);
        if self.session.command_id().as_str() == crate::features::snippets::SNIPPETS
            && self.session.depth() == 0
        {
            let effects = self.session.refresh();
            self.apply(effects, tx);
        }
    }

    pub(super) fn run_snippet(&mut self, text: String, paste: bool, tx: &mut Tx) {
        let snippet = SnippetRun::now(text);
        if paste && !rune::tooling::is_headless() && self.may_paste(crate::features::snippets::PASTE_NOTICE) {
            self.paste_after_close = Some(PendingPaste::Snippet(snippet));
        } else {
            self.hand_over(RowText::Template(snippet), Delivery::Copy, tx);
        }
    }

    pub(super) fn may_paste(&mut self, notice: &str) -> bool {
        if dupin_mac::paste::allowed() {
            return true;
        }
        if !dupin_mac::paste::request_once() {
            self.notice_after_close = Some(notice.into());
        }
        false
    }

    pub(super) fn hand_over(&self, text: RowText, delivery: Delivery, tx: &mut Tx) {
        use dupin_core::snippets::{expand, needs_clipboard};

        let text = match text {
            RowText::Plain(text) => text,
            RowText::Template(snippet) if needs_clipboard(&snippet.text) => {
                let busy = Busy::new(self.running.clone());
                tx.read_clipboard(move |ui: &mut Self, content, tx| {
                    let text = expand(&snippet.text, snippet.now, content.text());
                    ui.finish_snippet(text, delivery, tx);
                    drop(busy);
                });
                return;
            }
            RowText::Template(snippet) => expand(&snippet.text, snippet.now, ""),
        };
        self.finish_snippet(text, delivery, tx);
    }

    fn finish_snippet(&self, text: String, delivery: Delivery, tx: &mut Tx) {
        match delivery {
            Delivery::Paste => self.post_paste(Some(text), None),
            Delivery::Extension(permit) if self.extensions.bridge.may_still_paste(&permit) => {
                self.post_paste(Some(text), Some(permit));
            }
            Delivery::Copy | Delivery::Extension(_) => tx.copy(text),
        }
    }
}
