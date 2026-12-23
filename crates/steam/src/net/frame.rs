//! CM frames: a message number, a header and a protobuf body. A `Multi` frame packs several.

use std::io::Read;

use flate2::read::GzDecoder;
use steam_vent_proto_common::protobuf::{self, Enum, Message};
use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_base::{CMsgMulti, CMsgProtoBufHeader};

use super::config::UNZIPPED_MAX;

/// Set on the message number of frames that have a protobuf header.
pub(crate) const PROTO_MASK: u32 = 0x8000_0000;
/// The job id of messages that neither start nor answer a job.
pub(crate) const NO_JOB: u64 = u64::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FrameError {
    #[error("Steam sent a frame that ends too early")]
    Truncated,
    #[error("Steam sent a frame that cannot be decoded")]
    Protobuf,
    #[error("Steam sent a frame that cannot be unzipped")]
    Gzip,
}

impl From<protobuf::Error> for FrameError {
    fn from(_: protobuf::Error) -> Self {
        Self::Protobuf
    }
}

/// One received message. It has no `Debug`: bodies can hold tokens.
pub(crate) struct NetMessage {
    kind: u32,
    pub(crate) header: CMsgProtoBufHeader,
    body: Vec<u8>,
}

/// Takes `N` bytes off the front of `bytes`.
fn take<const N: usize>(bytes: &mut &[u8]) -> Result<[u8; N], FrameError> {
    let (head, rest) = bytes
        .split_first_chunk::<N>()
        .ok_or(FrameError::Truncated)?;
    *bytes = rest;
    Ok(*head)
}

fn take_u32(bytes: &mut &[u8]) -> Result<u32, FrameError> {
    take(bytes).map(u32::from_le_bytes)
}

fn take_u64(bytes: &mut &[u8]) -> Result<u64, FrameError> {
    take(bytes).map(u64::from_le_bytes)
}

fn take_slice<'a>(bytes: &mut &'a [u8], length: u32) -> Result<&'a [u8], FrameError> {
    let length = usize::try_from(length).map_err(|_| FrameError::Truncated)?;
    let (head, rest) = bytes
        .split_at_checked(length)
        .ok_or(FrameError::Truncated)?;
    *bytes = rest;
    Ok(head)
}

/// The fixed 36-byte header of the few messages that are not protobufs.
fn take_extended_header(bytes: &mut &[u8]) -> Result<CMsgProtoBufHeader, FrameError> {
    take::<3>(bytes)?; // header size (always 36) and version (always 2)
    let jobid_target = take_u64(bytes)?;
    let jobid_source = take_u64(bytes)?;
    take::<1>(bytes)?; // canary (always 239)
    let steamid = take_u64(bytes)?;
    let client_sessionid = i32::from_le_bytes(take(bytes)?);
    Ok(CMsgProtoBufHeader {
        jobid_target: Some(jobid_target),
        jobid_source: Some(jobid_source),
        steamid: Some(steamid),
        client_sessionid: Some(client_sessionid),
        ..Default::default()
    })
}

impl NetMessage {
    pub(crate) fn parse(mut frame: &[u8]) -> Result<Self, FrameError> {
        let raw_kind = take_u32(&mut frame)?;
        let header = if raw_kind & PROTO_MASK == 0 {
            take_extended_header(&mut frame)?
        } else {
            let length = take_u32(&mut frame)?;
            CMsgProtoBufHeader::parse_from_bytes(take_slice(&mut frame, length)?)?
        };
        Ok(Self {
            kind: raw_kind & !PROTO_MASK,
            header,
            body: frame.to_vec(),
        })
    }

    pub(crate) fn is(&self, kind: EMsg) -> bool {
        self.kind == kind.value().cast_unsigned()
    }

    pub(crate) fn decode<M: Message>(&self) -> Result<M, FrameError> {
        Ok(M::parse_from_bytes(&self.body)?)
    }

    /// The messages inside a `Multi`, in the order Steam wrote them.
    pub(crate) fn unpack(&self) -> Result<Vec<Self>, FrameError> {
        let multi: CMsgMulti = self.decode()?;
        let mut unzipped = Vec::new();
        let mut rest = multi.message_body();
        let size = multi.size_unzipped();
        if size > UNZIPPED_MAX {
            return Err(FrameError::Gzip);
        }
        if size > 0 {
            // One more than there should be is enough to see that it is too much.
            let read = GzDecoder::new(rest)
                .take(u64::from(size) + 1)
                .read_to_end(&mut unzipped);
            if read.map_err(|_| FrameError::Gzip)? > size as usize {
                return Err(FrameError::Gzip);
            }
            rest = &unzipped;
        }
        let mut messages = Vec::new();
        while !rest.is_empty() {
            let length = take_u32(&mut rest)?;
            messages.push(Self::parse(take_slice(&mut rest, length)?)?);
        }
        Ok(messages)
    }
}

/// A protobuf message number, header and body, laid out the same for CM and GC messages.
pub(crate) fn encode_frame(
    kind: u32,
    header: &CMsgProtoBufHeader,
    body: &[u8],
) -> Result<Vec<u8>, FrameError> {
    let header = header.write_to_bytes()?;
    let length = u32::try_from(header.len()).map_err(|_| FrameError::Protobuf)?;
    let mut frame = Vec::with_capacity(8 + header.len() + body.len());
    frame.extend_from_slice(&(kind | PROTO_MASK).to_le_bytes());
    frame.extend_from_slice(&length.to_le_bytes());
    frame.extend_from_slice(&header);
    frame.extend_from_slice(body);
    Ok(frame)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::Compression;
    use flate2::write::GzEncoder;

    use super::*;

    #[test]
    fn reads_the_extended_header_of_non_protobuf_messages() {
        let mut frame = 751_u32.to_le_bytes().to_vec();
        frame.extend_from_slice(&[36, 2, 0]);
        frame.extend_from_slice(&7_u64.to_le_bytes());
        frame.extend_from_slice(&8_u64.to_le_bytes());
        frame.push(239);
        frame.extend_from_slice(&76_561_198_000_000_001_u64.to_le_bytes());
        frame.extend_from_slice(&99_i32.to_le_bytes());
        frame.extend_from_slice(b"body");
        let message = NetMessage::parse(&frame).unwrap();
        assert!(message.is(EMsg::k_EMsgClientLogOnResponse));
        assert_eq!(message.header.jobid_target(), 7);
        assert_eq!(message.header.jobid_source(), 8);
        assert_eq!(message.header.steamid(), 76_561_198_000_000_001);
        assert_eq!(message.header.client_sessionid(), 99);
        assert_eq!(message.body, b"body");
    }

    /// A `Multi` with two messages in it that says it unzips to `size`.
    fn zipped(size: impl Fn(u32) -> u32) -> Result<usize, FrameError> {
        let part = encode_frame(5, &CMsgProtoBufHeader::new(), b"body").unwrap();
        let length = u32::try_from(part.len()).unwrap();
        let packed = [&length.to_le_bytes()[..], &part].concat().repeat(2);
        let mut zip = GzEncoder::new(Vec::new(), Compression::default());
        zip.write_all(&packed).unwrap();
        let multi = CMsgMulti {
            size_unzipped: Some(size(u32::try_from(packed.len()).unwrap())),
            message_body: Some(zip.finish().unwrap()),
            ..Default::default()
        };
        let body = multi.write_to_bytes().unwrap();
        let frame = encode_frame(1, &CMsgProtoBufHeader::new(), &body).unwrap();
        let parts = NetMessage::parse(&frame).unwrap().unpack()?;
        Ok(parts.len())
    }

    #[test]
    fn no_more_is_unzipped_than_the_frame_says_and_we_allow() {
        assert_eq!(zipped(|size| size), Ok(2));
        // Half of it is one whole message, so only the size gives it away.
        assert_eq!(zipped(|size| size / 2), Err(FrameError::Gzip));
        assert_eq!(zipped(|size| size - 1), Err(FrameError::Gzip));
        assert_eq!(zipped(|_| UNZIPPED_MAX), Ok(2));
        assert_eq!(zipped(|_| UNZIPPED_MAX + 1), Err(FrameError::Gzip));
    }

    #[test]
    fn frames_cut_short_are_errors_not_panics() {
        let whole = encode_frame(5, &CMsgProtoBufHeader::new(), b"").unwrap();
        for length in 0..whole.len() {
            assert_eq!(
                NetMessage::parse(&whole[..length]).err(),
                Some(FrameError::Truncated)
            );
        }
        let mut lying = whole;
        lying[4] = 200;
        assert_eq!(NetMessage::parse(&lying).err(), Some(FrameError::Truncated));
    }
}
