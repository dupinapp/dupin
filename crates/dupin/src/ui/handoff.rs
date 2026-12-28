use dupin_broker::RowField;
use dupin_core::kind::Subject;
use dupin_core::{Action, CommandId, ExtensionRequest, Item, ItemAction};
use dupin_extension_bridge::{Bridge, Generation, PackageId, Permit};
use dupin_extension_host::ActionEffect;
use icu_properties::props::{DefaultIgnorableCodePoint, GeneralCategory};
use icu_properties::{CodePointMapData, CodePointSetData};
use rune::Tx;

use super::Ui;
use super::action_screen::{ActionScreen, ActionStage};
use crate::composition::{row_field, row_kind};
use crate::extensions::Extension;

pub(super) const REFUSED: &str = "The handoff didn't run: an extension in it changed. Search again.";

const SHOWN_CHARS: usize = 500;

pub struct Legible {
    pub start: String,
    pub cut: Option<Cut>,
}

pub struct Cut {
    pub unshown: usize,
    pub end: String,
}

pub fn legible(value: &str) -> Legible {
    let first = value.len() - value.trim_start_matches(' ').len();
    let last = value.trim_end_matches(' ').len();
    let piece = |(at, char): (usize, char)| {
        let unseen = if char == ' ' {
            at < first || at >= last
        } else {
            unseen(char)
        };
        if unseen {
            format!("⟨U+{:04X}⟩", u32::from(char))
        } else {
            char.to_string()
        }
    };
    let whole = fitting(value.char_indices().map(piece), SHOWN_CHARS);
    let count = value.chars().count();
    if whole.len() == count {
        return Legible {
            start: whole.concat(),
            cut: None,
        };
    }
    let start = fitting(value.char_indices().map(piece), SHOWN_CHARS / 2);
    let mut end = fitting(value.char_indices().rev().map(piece), SHOWN_CHARS / 2);
    end.reverse();
    Legible {
        start: start.concat(),
        cut: Some(Cut {
            unshown: count - start.len() - end.len(),
            end: end.concat(),
        }),
    }
}

fn fitting(pieces: impl Iterator<Item = String>, chars: usize) -> Vec<String> {
    pieces
        .scan(0, |width, piece| {
            *width += piece.chars().count();
            (*width <= chars).then_some(piece)
        })
        .collect()
}

fn unseen(char: char) -> bool {
    char == '\u{2800}'
        || CodePointSetData::new::<DefaultIgnorableCodePoint>().contains(char)
        || matches!(
            CodePointMapData::<GeneralCategory>::new().get(char),
            GeneralCategory::Control
                | GeneralCategory::Format
                | GeneralCategory::Unassigned
                | GeneralCategory::PrivateUse
                | GeneralCategory::SpaceSeparator
                | GeneralCategory::LineSeparator
                | GeneralCategory::ParagraphSeparator
        )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Party {
    pub package: PackageId,
    pub generation: Generation,
}

impl Party {
    fn unchanged(&self, bridge: &Bridge) -> bool {
        bridge.generation(&self.package) == Some(self.generation)
    }

    pub fn current(&self, bridge: &Bridge) -> bool {
        self.unchanged(bridge) && bridge.is_enabled(&self.package)
    }
}

pub(super) struct Offer {
    action: String,
    source: Party,
    recipient: Party,
    value: String,
}

impl Offer {
    fn current(&self, bridge: &Bridge) -> bool {
        self.source.current(bridge) && self.recipient.unchanged(bridge)
    }
}

pub(super) struct Transfer {
    pub permit: Permit,
    pub source: Party,
}

impl Transfer {
    pub fn current(&self, bridge: &Bridge, call: Option<Generation>) -> bool {
        call == Some(self.permit.generation()) && bridge.validate(&self.permit) && self.source.current(bridge)
    }
}

pub(super) fn declared_field(extension: &Extension, action: &str, subject: &Subject) -> Option<RowField> {
    extension
        .provides
        .kinds
        .get(&(row_kind(subject), action.to_owned()))
        .map(|provision| provision.field)
}

impl ActionScreen {
    pub fn handed(&self, action_id: &str) -> Option<&str> {
        self.handoffs
            .iter()
            .find(|offer| offer.action == action_id)
            .map(|offer| offer.value.as_str())
    }
}

pub(super) fn is_offered(item: &Item) -> bool {
    item.actions
        .iter()
        .any(|action| action.handoff_recipient().is_some())
}

pub(super) fn accepts(effect: &ActionEffect, owns: impl FnOnce(&str) -> bool) -> bool {
    match effect {
        ActionEffect::Enter { command, .. } => owns(command),
        ActionEffect::Toast { .. } | ActionEffect::Hide | ActionEffect::Paste => true,
        _ => false,
    }
}

impl Ui {
    pub(super) fn handoff_offers(&self, origin: &CommandId, item: &Item) -> Vec<Offer> {
        let Some(source) = self.extensions.searched(origin) else {
            return Vec::new();
        };
        item.actions
            .iter()
            .filter_map(|action| {
                let Some(Action::Extension {
                    extension,
                    request:
                        ExtensionRequest::Kind {
                            action: name,
                            subject,
                            source: Some(_),
                        },
                }) = item.action(&action.id)
                else {
                    return None;
                };
                let extension = self.registered_extension(extension)?;
                let value = row_field(subject, declared_field(&extension, name, subject)?)?;
                let generation = self.extensions.bridge.generation(&extension.package)?;
                Some(Offer {
                    action: action.id.clone(),
                    source: source.clone(),
                    recipient: Party {
                        package: extension.package.clone(),
                        generation,
                    },
                    value,
                })
            })
            .collect()
    }

    pub(super) fn handoff_holds(&self, offers: &[Offer], key: &str, action: &ItemAction) -> bool {
        self.extensions.bridge.reload();
        let shown = self
            .session
            .items()
            .iter()
            .enumerate()
            .find_map(|(index, item)| (self.session.result_key(index) == key).then_some(item));
        shown.and_then(|item| item.item_action(&action.id)) == Some(action)
            && offers
                .iter()
                .any(|offer| offer.action == action.id && offer.current(&self.extensions.bridge))
    }

    pub(super) fn show_action_notice(&mut self, handoff: bool, message: String, tx: &mut Tx) {
        if handoff {
            self.show_handoff_notice(message, tx);
        } else {
            self.show_notice(message, tx);
        }
    }

    pub(super) fn withdraw_stale_handoff(&mut self, tx: &mut Tx) {
        let Some(screen) = &self.action_screen else { return };
        let ActionStage::Confirm { action_id, .. } = &screen.stage else {
            return;
        };
        let stale = screen
            .handoffs
            .iter()
            .any(|offer| offer.action == *action_id && !offer.current(&self.extensions.bridge));
        if stale {
            self.action_screen = None;
            tx.focus("query", false);
            self.show_handoff_notice(REFUSED.into(), tx);
        }
    }
}

#[cfg(test)]
mod tests {
    use dupin_broker::{Broker, Capabilities, Request, Revision, RowField, RowKind};
    use dupin_extension_bridge::{Services, Trigger};

    use super::*;

    #[test]
    fn a_receiver_cannot_install_its_view_or_state_in_the_source() {
        let taken = |effect| accepts(&effect, |id| id == "url-router");
        assert!(!taken(ActionEffect::ReplaceState {
            state: serde_json::json!({"field": "receiver"}),
            toast: None,
        }));
        assert!(!taken(ActionEffect::Pop { toast: None }));
        assert!(!taken(ActionEffect::Refresh { toast: None }));
        assert!(!taken(ActionEffect::FieldErrors {
            errors: Default::default()
        }));
        assert!(taken(ActionEffect::Hide));
        assert!(taken(ActionEffect::Paste));
        let enter = |id: &str| ActionEffect::Enter {
            command: id.into(),
            query: "https://example.org/".into(),
        };
        assert!(taken(enter("url-router")));
        assert!(!taken(enter("another-command")));
    }

    #[test]
    fn a_handoff_expires_when_either_package_changes() {
        let bridge = Bridge::new(
            Broker::new(Default::default(), Default::default()),
            None,
            Services::none(),
        );
        let sender = PackageId::new("bookmarks").unwrap();
        let receiver = PackageId::new("url-router").unwrap();
        let revision = Revision::new("one").unwrap();
        let capabilities = Capabilities::parse(&serde_json::json!({"rows":{"url":["url"]}})).unwrap();
        let scope = capabilities.get(&"rows:url".parse().unwrap()).unwrap().clone();
        for id in [&sender, &receiver] {
            bridge.install(id, revision.clone(), capabilities.clone());
            bridge.set_enabled(id, true).unwrap();
        }
        bridge.allow(&receiver, &revision, &scope, None).unwrap();
        let choose = || Transfer {
            permit: bridge
                .authorize(
                    &receiver,
                    &Request::Rows {
                        kind: RowKind::Url,
                        field: RowField::Url,
                    },
                    Trigger::Activation,
                )
                .unwrap(),
            source: Party {
                package: sender.clone(),
                generation: bridge.generation(&sender).unwrap(),
            },
        };
        let live = |transfer: &Transfer| transfer.current(&bridge, bridge.generation(&receiver));
        let selected = choose();
        assert!(live(&selected));
        bridge.set_enabled(&sender, false).unwrap();
        bridge.set_enabled(&sender, true).unwrap();
        assert!(!live(&selected));
        let reselected = choose();
        assert!(live(&reselected));
        bridge.revoke(&receiver, &scope.key()).unwrap();
        bridge.allow(&receiver, &revision, &scope, None).unwrap();
        assert!(!live(&reselected));
    }
}
