//! The app's own message boxes. They are answered on the main thread, so nothing here waits on it.

use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tokio::sync::oneshot;

use crate::config::APP_NAME;

const FAILURE_EXIT_CODE: i32 = 1;

pub struct Question<'a> {
    pub title: &'a str,
    pub message: String,
    pub detail: &'a str,
    pub accept: &'a str,
    pub decline: &'a str,
}

/// Whether the user accepted. Closing the box declines.
pub async fn ask(app: &AppHandle, question: Question<'_>) -> bool {
    let (answer, answered) = oneshot::channel();
    app.dialog()
        .message(format!("{}\n\n{}", question.message, question.detail))
        .title(question.title)
        .kind(MessageDialogKind::Info)
        .buttons(MessageDialogButtons::OkCancelCustom(
            question.accept.to_owned(),
            question.decline.to_owned(),
        ))
        .show(move |accepted| {
            // Nobody is left to hear it only when the app is quitting.
            let _ = answer.send(accepted);
        });
    answered.await.unwrap_or(false)
}

pub fn tell(app: &AppHandle, message: impl Into<String>, kind: MessageDialogKind) {
    let dialog = app.dialog().message(message).title(APP_NAME).kind(kind);
    dialog.show(|_| {});
}

/// Says what went wrong, then quits.
pub fn fail(app: &AppHandle, message: impl Into<String>) {
    let message = message.into();
    tracing::error!("[desktop] {message}");
    let quitting = app.clone();
    app.dialog()
        .message(message)
        .title(APP_NAME)
        .kind(MessageDialogKind::Error)
        .show(move |_| quitting.exit(FAILURE_EXIT_CODE));
}
