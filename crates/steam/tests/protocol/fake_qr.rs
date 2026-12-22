//! Steam's side of a QR sign-in.

use steam_vent_proto_common::protobuf::Message;
use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_auth_steamclient::{
    CAuthentication_BeginAuthSessionViaQR_Response as BeginResponse,
    CAuthentication_PollAuthSessionStatus_Request as PollRequest,
};
use steam_vent_proto_steam::steammessages_base::CMsgProtoBufHeader;

use crate::fake_steam::{Cm, Frame};
use crate::goldens;

pub fn answer(cm: &Cm, request: &Frame, body: &impl Message) {
    let header = CMsgProtoBufHeader {
        jobid_target: request.header.jobid_source,
        eresult: Some(1),
        ..Default::default()
    };
    cm.send(&Frame::new(EMsg::k_EMsgServiceMethodResponse, header, body));
}

/// What the recording was given to poll with.
pub fn begun() -> BeginResponse {
    let poll: PollRequest = goldens::frame("qr poll").decode();
    BeginResponse {
        client_id: poll.client_id,
        request_id: poll.request_id,
        challenge_url: Some("https://s.team/q/1/1".into()),
        interval: Some(5.0),
        ..Default::default()
    }
}

pub async fn begin_and_answer(cm: &mut Cm, response: &BeginResponse) {
    assert!(cm.next().await.is(EMsg::k_EMsgClientHello));
    let request = cm.next().await;
    let golden = goldens::frame("qr begin");
    assert_eq!(
        request.header.target_job_name(),
        golden.header.target_job_name()
    );
    answer(cm, &request, response);
}
