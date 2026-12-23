//! The logon message, with the fields steam-user sets for a remembered Steam client.

use steam_vent_proto_common::protobuf::MessageField;
use steam_vent_proto_steam::steammessages_base::{CMsgIPAddress, cmsg_ipaddress};
use steam_vent_proto_steam::steammessages_clientserver_login::{
    CMsgClientLogon, CMsgClientLogonResponse,
};

use super::config::{CHAT_MODE, LANGUAGE};
use crate::RefreshToken;
use crate::auth::device;
use crate::net::config::PROTOCOL_VERSION;

/// What Steam told us at the last logon and wants back at the next one.
#[derive(Default)]
pub(super) struct Previous {
    cell_id: Option<u32>,
    session_id: Option<u32>,
    client_instance_id: Option<u64>,
}

impl Previous {
    pub(super) fn from_response(response: &CMsgClientLogonResponse, session_id: i32) -> Self {
        Self {
            cell_id: response.cell_id,
            session_id: Some(session_id.cast_unsigned()),
            client_instance_id: response.client_instance_id,
        }
    }

    pub(super) fn cell_id(&self) -> u32 {
        self.cell_id.unwrap_or(0)
    }
}

pub(super) fn logon_message(token: &RefreshToken, previous: &Previous) -> CMsgClientLogon {
    CMsgClientLogon {
        protocol_version: Some(PROTOCOL_VERSION),
        // Remembered logons are the ones a refresh token stays valid for.
        should_remember_password: Some(true),
        // Named access_token, but the CM wants the refresh token.
        access_token: Some(token.expose().to_owned()),
        machine_id: Some(device::machine_id(token.steam_id())),
        machine_name: Some(String::new()),
        client_os_type: Some(device::os_type()),
        client_language: Some(LANGUAGE.to_owned()),
        chat_mode: Some(CHAT_MODE),
        // Otherwise Steam hides a throttle behind a wrong-password error.
        supports_rate_limit_response: Some(true),
        obfuscated_private_ip: MessageField::some(CMsgIPAddress {
            ip: Some(cmsg_ipaddress::Ip::V4(0)),
            ..Default::default()
        }),
        cell_id: previous.cell_id,
        last_session_id: previous.session_id,
        client_instance_id: previous.client_instance_id,
        ..Default::default()
    }
}
