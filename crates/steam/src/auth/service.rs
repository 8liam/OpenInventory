//! Calls to Steam's authentication service from before anyone has signed in.

use std::sync::Arc;

use steam_vent_proto_common::protobuf::Message;
use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_base::CMsgProtoBufHeader;
use steam_vent_proto_steam::steammessages_clientserver_login::{
    CMsgClientHello, CMsgClientLogonResponse,
};
use tokio::time::timeout;

use super::AuthError;
use super::config::{CONNECT_ATTEMPTS, REQUEST_ATTEMPTS, REQUEST_TIMEOUT};
use crate::EResult;
use crate::net::config::{PROTOCOL_VERSION, REALM};
use crate::net::{CmConnector, CmSocket, ConnectError, Link};

/// Job ids have to be positive in Steam's signed 64-bit field.
const JOB_ID_MASK: u64 = i64::MAX as u64;

/// Connects when first needed, and again whenever the CM has gone away.
pub(super) struct ServiceChannel {
    connector: Arc<dyn CmConnector>,
    link: Option<Link>,
}

/// The header of a call that has no session to belong to.
fn call_header(method: &str, job_id: u64) -> CMsgProtoBufHeader {
    CMsgProtoBufHeader {
        steamid: Some(0),
        client_sessionid: Some(0),
        jobid_source: Some(job_id),
        target_job_name: Some(method.to_owned()),
        realm: Some(REALM),
        ..Default::default()
    }
}

/// Waits for the answer to `job_id`. `Ok(Err(_))` means this CM won't answer but another may.
async fn answer<R: Message>(link: &mut Link, job_id: u64) -> Result<Result<R, EResult>, AuthError> {
    while let Some(message) = link.recv().await {
        let message = message?;
        if message.header.jobid_target() == job_id {
            let eresult = EResult(message.header.eresult());
            if eresult != EResult::OK {
                let text = message
                    .header
                    .error_message
                    .clone()
                    .filter(|text| !text.is_empty());
                return Err(AuthError::Refused {
                    eresult,
                    message: text,
                });
            }
            return Ok(Ok(message.decode()?));
        }
        // Nobody is logging on here, so this is the CM sending us away.
        if message.is(EMsg::k_EMsgClientLogOnResponse) {
            let response: CMsgClientLogonResponse = message.decode()?;
            let eresult = EResult(response.eresult());
            if [EResult::TRY_ANOTHER_CM, EResult::SERVICE_UNAVAILABLE].contains(&eresult) {
                return Ok(Err(eresult));
            }
            return Err(AuthError::Refused {
                eresult,
                message: None,
            });
        }
    }
    Ok(Err(EResult::NO_CONNECTION))
}

impl ServiceChannel {
    pub(super) fn new(connector: Arc<dyn CmConnector>) -> Self {
        Self {
            connector,
            link: None,
        }
    }

    pub(super) fn close(&mut self) {
        self.link = None;
    }

    pub(super) async fn call<R: Message>(
        &mut self,
        method: &'static str,
        request: &impl Message,
    ) -> Result<R, AuthError> {
        let mut refusal = EResult::NO_CONNECTION;
        for _ in 0..REQUEST_ATTEMPTS {
            let mut link = match self.link.take() {
                Some(link) => link,
                None => self.open().await?,
            };
            let job_id = getrandom::u64().unwrap_or(1) & JOB_ID_MASK;
            link.send_as(
                EMsg::k_EMsgServiceMethodCallFromClientNonAuthed,
                request,
                &call_header(method, job_id),
            )?;
            let answered = timeout(REQUEST_TIMEOUT, answer(&mut link, job_id))
                .await
                .map_err(|_| AuthError::TimedOut(method))?;
            match answered? {
                Ok(response) => {
                    self.link = Some(link);
                    return Ok(response);
                }
                Err(eresult) => {
                    self.connector.avoid(link.endpoint());
                    refusal = eresult;
                }
            }
        }
        Err(AuthError::Refused {
            eresult: refusal,
            message: None,
        })
    }

    async fn open(&self) -> Result<Link, AuthError> {
        let link = Link::new(self.connect().await?, None);
        let hello = CMsgClientHello {
            protocol_version: Some(PROTOCOL_VERSION),
            ..Default::default()
        };
        let header = CMsgProtoBufHeader {
            steamid: Some(0),
            client_sessionid: Some(0),
            ..Default::default()
        };
        link.send_as(EMsg::k_EMsgClientHello, &hello, &header)?;
        Ok(link)
    }

    async fn connect(&self) -> Result<CmSocket, ConnectError> {
        for _ in 1..CONNECT_ATTEMPTS {
            match self.connector.connect(0).await {
                Err(ConnectError::TimedOut) => {}
                settled => return settled,
            }
        }
        self.connector.connect(0).await
    }
}
