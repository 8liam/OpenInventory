//! What the JSON body of a write asks for.

use axum::body::Body;
use axum::http::StatusCode;
use futures_util::StreamExt;
use oi_core::accounts::types::{AccountLabel, is_steam_id};
use oi_core::items::types::INVENTORY_LOCATION_ID;
use oi_core::organiser::config::MAX_PLAN_STEPS;
use oi_core::organiser::types::{PlanRequest, PlanRequestStep};
use oi_core::storage::config::storage_limits::{
    ITEM_NOTE_MAX_LENGTH, MAX_ITEMS_PER_TRANSFER, MAX_REQUEST_BYTES, UNIT_NAME_MAX_LENGTH,
};
use oi_core::storage::types::{
    ActivateTerminalRequest, RenameUnitRequest, SetItemNoteRequest, TransferRequest,
};
use oi_core::utils::js_text::js_trim;
use serde::Deserialize;
use serde_json::Value;

use super::config::{ITEM_ID_MAX_DIGITS, MAX_DISCARDED_BYTES, message};
use super::failure::ApiFailure;
use crate::config::is_control_character;
use crate::config::server_limits::BODY_TIMEOUT;
use crate::watchlist::js_length;

/// The whole body, or `None` when it is over the limit. What is over is not kept.
async fn collect(body: Body) -> Result<Option<Vec<u8>>, axum::Error> {
    let mut chunks = body.into_data_stream();
    let (mut size, mut bytes) = (0, Vec::new());
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk?;
        size += chunk.len();
        if size > MAX_DISCARDED_BYTES {
            break;
        }
        if size <= MAX_REQUEST_BYTES {
            bytes.extend_from_slice(&chunk);
        }
    }
    Ok((size <= MAX_REQUEST_BYTES).then_some(bytes))
}

/// Reads the body, up to the size limit.
pub(super) async fn read(body: Body) -> Result<Value, ApiFailure> {
    let bytes = tokio::time::timeout(BODY_TIMEOUT, collect(body))
        .await
        .map_err(|_| ApiFailure::new(StatusCode::REQUEST_TIMEOUT, message::TOO_SLOW))?
        // The client went away or broke off, so hardly anybody reads this.
        .map_err(|_| ApiFailure::bad_request(message::NOT_JSON))?
        .ok_or_else(|| ApiFailure::bad_request(message::TOO_LARGE))?;
    serde_json::from_str(&String::from_utf8_lossy(&bytes))
        .map_err(|_| ApiFailure::bad_request(message::NOT_JSON))
}

fn text<'a>(body: &'a Value, field: &str) -> Option<&'a str> {
    body.get(field)?.as_str()
}

/// Notes attach to real assets only, never to the "inventory" pseudo-location.
fn is_asset_id(id: &str) -> bool {
    (1..=ITEM_ID_MAX_DIGITS).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_digit())
}

/// An asset, or the inventory as a place.
fn is_item_id(id: &str) -> bool {
    id == INVENTORY_LOCATION_ID || is_asset_id(id)
}

/// The account a state-changing request acts on. There is deliberately no default: a move must
/// name its account.
pub(super) fn account_id(body: &Value) -> Result<&str, ApiFailure> {
    text(body, "accountId")
        .filter(|id| is_steam_id(id))
        .ok_or_else(|| ApiFailure::bad_request(message::CHOOSE_ACCOUNT))
}

pub(super) fn transfer(body: &Value) -> Result<TransferRequest, ApiFailure> {
    account_id(body)?;
    TransferRequest::deserialize(body)
        .ok()
        .filter(|request| {
            is_item_id(&request.from)
                && is_item_id(&request.to)
                && request.item_ids.iter().all(|id| is_item_id(id))
        })
        .ok_or_else(|| ApiFailure::bad_request(message::INVALID_TRANSFER))
}

fn is_valid_step(step: &PlanRequestStep) -> bool {
    is_item_id(&step.from)
        && is_item_id(&step.to)
        && (1..=MAX_ITEMS_PER_TRANSFER).contains(&step.item_ids.len())
        && step.item_ids.iter().all(|id| is_item_id(id))
}

pub(super) fn plan(body: &Value) -> Result<PlanRequest, ApiFailure> {
    PlanRequest::deserialize(body)
        .ok()
        .filter(|plan| {
            (1..=MAX_PLAN_STEPS).contains(&plan.steps.len()) && plan.steps.iter().all(is_valid_step)
        })
        .ok_or_else(|| ApiFailure::bad_request(message::INVALID_PLAN))
}

/// An account and one of its Terminals.
pub(super) fn terminal(body: &Value) -> Result<ActivateTerminalRequest, ApiFailure> {
    let account_id = account_id(body)?.to_owned();
    let id = text(body, "id")
        .filter(|id| is_item_id(id))
        .ok_or_else(|| ApiFailure::bad_request(message::INVALID_ACTIVATION))?;
    Ok(ActivateTerminalRequest {
        account_id,
        id: id.to_owned(),
    })
}

/// The offer a request for the next one gives up. The TypeScript app does not send it.
pub(super) fn seen_offer(body: &Value) -> Result<Option<&str>, ApiFailure> {
    let Some(offer) = body.get("offerId") else {
        return Ok(None);
    };
    offer
        .as_str()
        .filter(|id| is_asset_id(id))
        .map(Some)
        .ok_or_else(|| ApiFailure::bad_request(message::INVALID_OFFER))
}

pub(super) fn rename(body: &Value) -> Result<RenameUnitRequest, ApiFailure> {
    let account_id = account_id(body)?.to_owned();
    let id = text(body, "id").filter(|id| is_item_id(id));
    let (Some(id), Some(name)) = (id, text(body, "name")) else {
        return Err(ApiFailure::bad_request(message::INVALID_RENAME));
    };
    let name = js_trim(name);
    if !(1..=UNIT_NAME_MAX_LENGTH).contains(&js_length(name)) || name.contains(is_control_character)
    {
        return Err(ApiFailure::bad_request(format!(
            "Names are 1 to {UNIT_NAME_MAX_LENGTH} characters"
        )));
    }
    Ok(RenameUnitRequest {
        account_id,
        id: id.to_owned(),
        name: name.to_owned(),
    })
}

/// Control characters except tab, newline and carriage return, which a note may hold.
fn is_refused_in_note(character: char) -> bool {
    is_control_character(character) && !matches!(character, '\t' | '\n' | '\r')
}

pub(super) fn item_note(body: &Value) -> Result<SetItemNoteRequest, ApiFailure> {
    let account_id = account_id(body)?.to_owned();
    let id = text(body, "id").filter(|id| is_asset_id(id));
    let (Some(id), Some(note)) = (id, text(body, "note")) else {
        return Err(ApiFailure::bad_request(message::INVALID_NOTE));
    };
    let note = js_trim(note);
    if js_length(note) > ITEM_NOTE_MAX_LENGTH || note.contains(is_refused_in_note) {
        return Err(ApiFailure::bad_request(format!(
            "Notes are up to {ITEM_NOTE_MAX_LENGTH} characters"
        )));
    }
    Ok(SetItemNoteRequest {
        account_id,
        id: id.to_owned(),
        note: note.to_owned(),
    })
}

/// `null` clears the label; leaving it out is a mistake.
pub(super) fn label(body: &Value) -> Result<Option<AccountLabel>, ApiFailure> {
    let label = match body.get("label") {
        Some(Value::Null) => return Ok(None),
        Some(Value::String(label)) => AccountLabel::parse(label),
        _ => None,
    };
    label
        .map(Some)
        .ok_or_else(|| ApiFailure::bad_request(message::UNKNOWN_LABEL))
}
