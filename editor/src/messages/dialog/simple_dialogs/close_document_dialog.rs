use crate::consts::MAX_DOCUMENT_NAME_LENGTH_IN_DIALOG;
use crate::messages::broadcast::event::EventMessage;
use crate::messages::layout::utility_types::widget_prelude::*;
use crate::messages::prelude::*;

/// A dialog for confirming the closing a document with unsaved changes.
pub struct CloseDocumentDialog {
	pub document_name: String,
	pub document_id: DocumentId,
	/// Whether the dialog offers to save the document, which one still loading can't be.
	pub can_save: bool,
}

impl DialogLayoutHolder for CloseDocumentDialog {
	const ICON: &'static str = "Warning";
	const TITLE: &'static str = "Closing Document";

	fn layout_buttons(&self) -> Layout {
		let document_id = self.document_id;

		let mut widgets = Vec::new();
		if self.can_save {
			widgets.push(
				TextButton::new("Save")
					.emphasized(true)
					.on_update(move |_| {
						DialogMessage::CloseAndThen {
							followups: vec![PortfolioMessage::SelectDocument { document_id }.into(), DocumentMessage::SaveDocument.into()],
						}
						.into()
					})
					.widget_instance(),
			);
		}
		widgets.push(
			TextButton::new("Discard")
				.emphasized(!self.can_save)
				.on_update(move |_| {
					DialogMessage::CloseAndThen {
						followups: vec![EventMessage::ToolAbort.into(), PortfolioMessage::CloseDocument { document_id }.into()],
					}
					.into()
				})
				.widget_instance(),
		);
		widgets.push(TextButton::new("Cancel").on_update(|_| DialogMessage::Close.into()).widget_instance());

		Layout(vec![LayoutGroup::row(widgets)])
	}
}

impl LayoutHolder for CloseDocumentDialog {
	fn layout(&self) -> Layout {
		let max_one_line_length = 40;
		let char_count = self.document_name.chars().count();

		let (name, ellipsis) = if char_count > MAX_DOCUMENT_NAME_LENGTH_IN_DIALOG {
			(self.document_name.chars().take(MAX_DOCUMENT_NAME_LENGTH_IN_DIALOG).collect::<String>(), "…")
		} else {
			(self.document_name.clone(), "")
		};

		let break_lines = if char_count > max_one_line_length { '\n' } else { ' ' };

		Layout(vec![
			LayoutGroup::row(vec![TextLabel::new("Save document before closing it?").bold(true).widget_instance()]),
			LayoutGroup::row(vec![TextLabel::new(format!("\"{name}{ellipsis}\"{break_lines}has unsaved changes")).multiline(true).widget_instance()]),
		])
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn message_text(name: &str) -> String {
		let dialog = CloseDocumentDialog {
			document_name: name.to_string(),
			document_id: DocumentId(1),
			can_save: true,
		};
		let LayoutGroup::Row(row) = &dialog.layout().0[1] else {
			panic!("expected a row containing the document name label");
		};
		let Widget::TextLabel(label) = row.widgets[0].widget.as_ref() else {
			panic!("expected a TextLabel widget");
		};
		label.value.clone()
	}

	#[test]
	fn multibyte_name_crossing_byte_limit_does_not_panic_or_truncate() {
		let name = format!("A{}", "界".repeat(20));
		assert_eq!(name.len(), 61);
		assert_eq!(name.chars().count(), 21);
		assert_eq!(message_text(&name), format!("\"{name}\" has unsaved changes"));
	}

	#[test]
	fn multibyte_name_at_and_beyond_char_limit_wraps_and_truncates_on_char_boundary() {
		let exact = "界".repeat(MAX_DOCUMENT_NAME_LENGTH_IN_DIALOG);
		assert_eq!(message_text(&exact), format!("\"{exact}\"\nhas unsaved changes"));

		let longer = "界".repeat(MAX_DOCUMENT_NAME_LENGTH_IN_DIALOG + 5);
		assert_eq!(message_text(&longer), format!("\"{exact}…\"\nhas unsaved changes"));
	}

	#[test]
	fn line_break_uses_character_count_not_byte_count() {
		let exact = "a".repeat(40);
		assert_eq!(message_text(&exact), format!("\"{exact}\" has unsaved changes"));

		let longer = "a".repeat(41);
		assert_eq!(message_text(&longer), format!("\"{longer}\"\nhas unsaved changes"));
	}
}
