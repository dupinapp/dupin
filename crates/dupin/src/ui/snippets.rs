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
            self.deliver_snippet(snippet, false, tx);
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

    pub(super) fn hand_over(&self, text: RowText, paste: bool, tx: &mut Tx) {
        match text {
            RowText::Template(snippet) => self.deliver_snippet(snippet, paste, tx),
            RowText::Plain(text) => self.finish_snippet(text, paste, tx),
        }
    }

    pub(super) fn hand_over_authorized(
        &self,
        text: RowText,
        permit: dupin_extension_bridge::Permit,
        tx: &mut Tx,
    ) {
        match text {
            RowText::Template(snippet) => self.deliver_snippet_authorized(snippet, permit, tx),
            RowText::Plain(text) => self.paste_text_authorized(text, permit),
        }
    }

    pub(super) fn deliver_snippet(&self, snippet: SnippetRun, paste: bool, tx: &mut Tx) {
        use dupin_core::snippets::{expand, needs_clipboard};

        if needs_clipboard(&snippet.text) {
            let busy = Busy::new(self.running.clone());
            tx.read_clipboard(move |ui: &mut Self, content, tx| {
                let text = expand(&snippet.text, snippet.now, content.text());
                ui.finish_snippet(text, paste, tx);
                drop(busy);
            });
        } else {
            let text = expand(&snippet.text, snippet.now, "");
            self.finish_snippet(text, paste, tx);
        }
    }

    fn deliver_snippet_authorized(
        &self,
        snippet: SnippetRun,
        permit: dupin_extension_bridge::Permit,
        tx: &mut Tx,
    ) {
        use dupin_core::snippets::{expand, needs_clipboard};

        if needs_clipboard(&snippet.text) {
            let busy = Busy::new(self.running.clone());
            tx.read_clipboard(move |ui: &mut Self, content, _tx| {
                let text = expand(&snippet.text, snippet.now, content.text());
                ui.paste_text_authorized(text, permit);
                drop(busy);
            });
        } else {
            self.paste_text_authorized(expand(&snippet.text, snippet.now, ""), permit);
        }
    }

    fn finish_snippet(&self, text: String, paste: bool, tx: &mut Tx) {
        if paste {
            self.paste_text(text);
        } else {
            tx.copy(text);
        }
    }

    pub(super) fn paste_text(&self, text: String) {
        let me = self.me.clone();
        let busy = Busy::new(self.running.clone());
        let key = dupin_mac::paste::key_code();
        std::thread::spawn(move || {
            if let Err(error) = dupin_mac::paste::paste(key, &text) {
                me.update(move |ui, tx| ui.show_notice(error, tx));
            }
            drop(busy);
        });
    }

    fn paste_text_authorized(&self, text: String, permit: dupin_extension_bridge::Permit) {
        let me = self.me.clone();
        let bridge = self.extensions.bridge.clone();
        let busy = Busy::new(self.running.clone());
        let key = dupin_mac::paste::key_code();
        std::thread::spawn(move || {
            if let Err(error) = dupin_mac::paste::paste_authorized(key, &text, || bridge.validate(&permit)) {
                me.update(move |ui, tx| ui.show_notice(error, tx));
            }
            drop(busy);
        });
    }
}
