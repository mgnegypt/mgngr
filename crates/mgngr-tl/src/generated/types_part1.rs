/// `updateChatParticipantAdd` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChatParticipantAddConstructor {
    /// Field `chat_id`.
    pub chat_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `inviter_id`.
    pub inviter_id: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `version`.
    pub version: i32,
}
impl UpdateChatParticipantAddConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3dda5451;
}
impl crate::Serialize for UpdateChatParticipantAddConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat_id.serialize(out);
        self.user_id.serialize(out);
        self.inviter_id.serialize(out);
        self.date.serialize(out);
        self.version.serialize(out);
    }
}
impl crate::Deserialize for UpdateChatParticipantAddConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chat_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let inviter_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let version = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { chat_id, user_id, inviter_id, date, version })
    }
}
/// `updateChatParticipantDelete` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChatParticipantDeleteConstructor {
    /// Field `chat_id`.
    pub chat_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `version`.
    pub version: i32,
}
impl UpdateChatParticipantDeleteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe32f3d77;
}
impl crate::Serialize for UpdateChatParticipantDeleteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat_id.serialize(out);
        self.user_id.serialize(out);
        self.version.serialize(out);
    }
}
impl crate::Deserialize for UpdateChatParticipantDeleteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chat_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let version = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { chat_id, user_id, version })
    }
}
/// `updateDcOptions` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDcOptionsConstructor {
    /// Field `dc_options`.
    pub dc_options: Vec<crate::generated::types::DcOption>,
}
impl UpdateDcOptionsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8e5e9873;
}
impl crate::Serialize for UpdateDcOptionsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.dc_options.serialize(out);
    }
}
impl crate::Deserialize for UpdateDcOptionsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let dc_options = <Vec<crate::generated::types::DcOption>>::deserialize_depth(input, depth)?;
        Ok(Self { dc_options })
    }
}
/// `updateNotifySettings` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateNotifySettingsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::NotifyPeer,
    /// Field `notify_settings`.
    pub notify_settings: crate::generated::types::PeerNotifySettings,
}
impl UpdateNotifySettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbec268ef;
}
impl crate::Serialize for UpdateNotifySettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.notify_settings.serialize(out);
    }
}
impl crate::Deserialize for UpdateNotifySettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::NotifyPeer>::deserialize_depth(input, depth)?;
        let notify_settings = <crate::generated::types::PeerNotifySettings>::deserialize_depth(input, depth)?;
        Ok(Self { peer, notify_settings })
    }
}
/// `updateServiceNotification` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateServiceNotificationConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `popup`.
    pub popup: bool,
    /// Field `invert_media`.
    pub invert_media: bool,
    /// Field `inbox_date`.
    pub inbox_date: Option<i32>,
    /// Field `type`.
    pub type_: crate::ByteString,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `media`.
    pub media: crate::generated::types::MessageMedia,
    /// Field `entities`.
    pub entities: Vec<crate::generated::types::MessageEntity>,
}
impl UpdateServiceNotificationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xebe46819;
}
impl crate::Serialize for UpdateServiceNotificationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000007) | if self.popup { 1u32 << 0 } else { 0 } | if self.invert_media { 1u32 << 2 } else { 0 } | if self.inbox_date.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.inbox_date {
            v.serialize(out);
        }
        self.type_.serialize(out);
        self.message.serialize(out);
        self.media.serialize(out);
        self.entities.serialize(out);
    }
}
impl crate::Deserialize for UpdateServiceNotificationConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let popup = flags & (1u32 << 0) != 0;
        let invert_media = flags & (1u32 << 2) != 0;
        let inbox_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let media = <crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?;
        let entities = <Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, popup, invert_media, inbox_date, type_, message, media, entities })
    }
}
/// `updatePrivacy` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePrivacyConstructor {
    /// Field `key`.
    pub key: crate::generated::types::PrivacyKey,
    /// Field `rules`.
    pub rules: Vec<crate::generated::types::PrivacyRule>,
}
impl UpdatePrivacyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xee3b272a;
}
impl crate::Serialize for UpdatePrivacyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.key.serialize(out);
        self.rules.serialize(out);
    }
}
impl crate::Deserialize for UpdatePrivacyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let key = <crate::generated::types::PrivacyKey>::deserialize_depth(input, depth)?;
        let rules = <Vec<crate::generated::types::PrivacyRule>>::deserialize_depth(input, depth)?;
        Ok(Self { key, rules })
    }
}
/// `updateUserPhone` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateUserPhoneConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `phone`.
    pub phone: crate::ByteString,
}
impl UpdateUserPhoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x05492a13;
}
impl crate::Serialize for UpdateUserPhoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.phone.serialize(out);
    }
}
impl crate::Deserialize for UpdateUserPhoneConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let phone = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, phone })
    }
}
/// `updateReadHistoryInbox` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadHistoryInboxConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `folder_id`.
    pub folder_id: Option<i32>,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `max_id`.
    pub max_id: i32,
    /// Field `still_unread_count`.
    pub still_unread_count: i32,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl UpdateReadHistoryInboxConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9e84bc99;
}
impl crate::Serialize for UpdateReadHistoryInboxConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.folder_id.is_some() { 1u32 << 0 } else { 0 } | if self.top_msg_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.folder_id {
            v.serialize(out);
        }
        self.peer.serialize(out);
        if let Some(v) = &self.top_msg_id {
            v.serialize(out);
        }
        self.max_id.serialize(out);
        self.still_unread_count.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdateReadHistoryInboxConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let folder_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let max_id = <i32>::deserialize_depth(input, depth)?;
        let still_unread_count = <i32>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, folder_id, peer, top_msg_id, max_id, still_unread_count, pts, pts_count })
    }
}
/// `updateReadHistoryOutbox` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadHistoryOutboxConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `max_id`.
    pub max_id: i32,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl UpdateReadHistoryOutboxConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2f2f21bf;
}
impl crate::Serialize for UpdateReadHistoryOutboxConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.max_id.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdateReadHistoryOutboxConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let max_id = <i32>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, max_id, pts, pts_count })
    }
}
/// `updateWebPage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateWebPageConstructor {
    /// Field `webpage`.
    pub webpage: crate::generated::types::WebPage,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl UpdateWebPageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7f891213;
}
impl crate::Serialize for UpdateWebPageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.webpage.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdateWebPageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let webpage = <crate::generated::types::WebPage>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { webpage, pts, pts_count })
    }
}
/// `updateReadMessagesContents` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadMessagesContentsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `messages`.
    pub messages: Vec<i32>,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
    /// Field `date`.
    pub date: Option<i32>,
}
impl UpdateReadMessagesContentsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf8227181;
}
impl crate::Serialize for UpdateReadMessagesContentsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.date.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.messages.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
        if let Some(v) = &self.date {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateReadMessagesContentsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        let date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, messages, pts, pts_count, date })
    }
}
/// `updateChannelTooLong` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChannelTooLongConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `pts`.
    pub pts: Option<i32>,
}
impl UpdateChannelTooLongConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x108d941f;
}
impl crate::Serialize for UpdateChannelTooLongConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.pts.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.channel_id.serialize(out);
        if let Some(v) = &self.pts {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateChannelTooLongConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let pts = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, channel_id, pts })
    }
}
/// `updateChannel` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChannelConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
}
impl UpdateChannelConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x635b4c09;
}
impl crate::Serialize for UpdateChannelConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateChannelConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id })
    }
}
/// `updateNewChannelMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateNewChannelMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl UpdateNewChannelMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x62ba04d9;
}
impl crate::Serialize for UpdateNewChannelMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdateNewChannelMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { message, pts, pts_count })
    }
}
/// `updateReadChannelInbox` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadChannelInboxConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `folder_id`.
    pub folder_id: Option<i32>,
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `max_id`.
    pub max_id: i32,
    /// Field `still_unread_count`.
    pub still_unread_count: i32,
    /// Field `pts`.
    pub pts: i32,
}
impl UpdateReadChannelInboxConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x922e6e10;
}
impl crate::Serialize for UpdateReadChannelInboxConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.folder_id.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.folder_id {
            v.serialize(out);
        }
        self.channel_id.serialize(out);
        self.max_id.serialize(out);
        self.still_unread_count.serialize(out);
        self.pts.serialize(out);
    }
}
impl crate::Deserialize for UpdateReadChannelInboxConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let folder_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let max_id = <i32>::deserialize_depth(input, depth)?;
        let still_unread_count = <i32>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, folder_id, channel_id, max_id, still_unread_count, pts })
    }
}
/// `updateDeleteChannelMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDeleteChannelMessagesConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `messages`.
    pub messages: Vec<i32>,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl UpdateDeleteChannelMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc32d5b12;
}
impl crate::Serialize for UpdateDeleteChannelMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
        self.messages.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdateDeleteChannelMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, messages, pts, pts_count })
    }
}
/// `updateChannelMessageViews` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChannelMessageViewsConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `id`.
    pub id: i32,
    /// Field `views`.
    pub views: i32,
}
impl UpdateChannelMessageViewsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf226ac08;
}
impl crate::Serialize for UpdateChannelMessageViewsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
        self.id.serialize(out);
        self.views.serialize(out);
    }
}
impl crate::Deserialize for UpdateChannelMessageViewsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let id = <i32>::deserialize_depth(input, depth)?;
        let views = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, id, views })
    }
}
/// `updateChatParticipantAdmin` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChatParticipantAdminConstructor {
    /// Field `chat_id`.
    pub chat_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `is_admin`.
    pub is_admin: crate::generated::types::Bool,
    /// Field `version`.
    pub version: i32,
}
impl UpdateChatParticipantAdminConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd7ca61a2;
}
impl crate::Serialize for UpdateChatParticipantAdminConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat_id.serialize(out);
        self.user_id.serialize(out);
        self.is_admin.serialize(out);
        self.version.serialize(out);
    }
}
impl crate::Deserialize for UpdateChatParticipantAdminConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chat_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let is_admin = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        let version = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { chat_id, user_id, is_admin, version })
    }
}
/// `updateNewStickerSet` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateNewStickerSetConstructor {
    /// Field `stickerset`.
    pub stickerset: crate::generated::types::messages::StickerSet,
}
impl UpdateNewStickerSetConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x688a30aa;
}
impl crate::Serialize for UpdateNewStickerSetConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.stickerset.serialize(out);
    }
}
impl crate::Deserialize for UpdateNewStickerSetConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let stickerset = <crate::generated::types::messages::StickerSet>::deserialize_depth(input, depth)?;
        Ok(Self { stickerset })
    }
}
/// `updateStickerSetsOrder` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStickerSetsOrderConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `masks`.
    pub masks: bool,
    /// Field `emojis`.
    pub emojis: bool,
    /// Field `order`.
    pub order: Vec<i64>,
}
impl UpdateStickerSetsOrderConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0bb2d201;
}
impl crate::Serialize for UpdateStickerSetsOrderConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.masks { 1u32 << 0 } else { 0 } | if self.emojis { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.order.serialize(out);
    }
}
impl crate::Deserialize for UpdateStickerSetsOrderConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let masks = flags & (1u32 << 0) != 0;
        let emojis = flags & (1u32 << 1) != 0;
        let order = <Vec<i64>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, masks, emojis, order })
    }
}
/// `updateStickerSets` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStickerSetsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `masks`.
    pub masks: bool,
    /// Field `emojis`.
    pub emojis: bool,
}
impl UpdateStickerSetsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x31c24808;
}
impl crate::Serialize for UpdateStickerSetsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.masks { 1u32 << 0 } else { 0 } | if self.emojis { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
    }
}
impl crate::Deserialize for UpdateStickerSetsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let masks = flags & (1u32 << 0) != 0;
        let emojis = flags & (1u32 << 1) != 0;
        Ok(Self { flags, masks, emojis })
    }
}
/// `updateSavedGifs` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateSavedGifsConstructor {
}
impl UpdateSavedGifsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9375341e;
}
impl crate::Serialize for UpdateSavedGifsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateSavedGifsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateBotInlineQuery` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotInlineQueryConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `query`.
    pub query: crate::ByteString,
    /// Field `geo`.
    pub geo: Option<crate::generated::types::GeoPoint>,
    /// Field `peer_type`.
    pub peer_type: Option<crate::generated::types::InlineQueryPeerType>,
    /// Field `offset`.
    pub offset: crate::ByteString,
}
impl UpdateBotInlineQueryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x496f379c;
}
impl crate::Serialize for UpdateBotInlineQueryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.geo.is_some() { 1u32 << 0 } else { 0 } | if self.peer_type.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.query_id.serialize(out);
        self.user_id.serialize(out);
        self.query.serialize(out);
        if let Some(v) = &self.geo {
            v.serialize(out);
        }
        if let Some(v) = &self.peer_type {
            v.serialize(out);
        }
        self.offset.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotInlineQueryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let query = <crate::ByteString>::deserialize_depth(input, depth)?;
        let geo = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?) } else { None };
        let peer_type = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::InlineQueryPeerType>::deserialize_depth(input, depth)?) } else { None };
        let offset = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, query_id, user_id, query, geo, peer_type, offset })
    }
}
/// `updateBotInlineSend` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotInlineSendConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `query`.
    pub query: crate::ByteString,
    /// Field `geo`.
    pub geo: Option<crate::generated::types::GeoPoint>,
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `msg_id`.
    pub msg_id: Option<crate::generated::types::InputBotInlineMessageID>,
}
impl UpdateBotInlineSendConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x12f12a07;
}
impl crate::Serialize for UpdateBotInlineSendConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.geo.is_some() { 1u32 << 0 } else { 0 } | if self.msg_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
        self.query.serialize(out);
        if let Some(v) = &self.geo {
            v.serialize(out);
        }
        self.id.serialize(out);
        if let Some(v) = &self.msg_id {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateBotInlineSendConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let query = <crate::ByteString>::deserialize_depth(input, depth)?;
        let geo = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?) } else { None };
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let msg_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::InputBotInlineMessageID>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, user_id, query, geo, id, msg_id })
    }
}
/// `updateEditChannelMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateEditChannelMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl UpdateEditChannelMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1b3f4df7;
}
impl crate::Serialize for UpdateEditChannelMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdateEditChannelMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { message, pts, pts_count })
    }
}
/// `updateBotCallbackQuery` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotCallbackQueryConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `chat_instance`.
    pub chat_instance: i64,
    /// Field `data`.
    pub data: Option<crate::Bytes>,
    /// Field `game_short_name`.
    pub game_short_name: Option<crate::ByteString>,
}
impl UpdateBotCallbackQueryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb9cfc48d;
}
impl crate::Serialize for UpdateBotCallbackQueryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.data.is_some() { 1u32 << 0 } else { 0 } | if self.game_short_name.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.query_id.serialize(out);
        self.user_id.serialize(out);
        self.peer.serialize(out);
        self.msg_id.serialize(out);
        self.chat_instance.serialize(out);
        if let Some(v) = &self.data {
            v.serialize(out);
        }
        if let Some(v) = &self.game_short_name {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateBotCallbackQueryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let chat_instance = <i64>::deserialize_depth(input, depth)?;
        let data = if flags & (1u32 << 0) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        let game_short_name = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, query_id, user_id, peer, msg_id, chat_instance, data, game_short_name })
    }
}
/// `updateEditMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateEditMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl UpdateEditMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe40370a3;
}
impl crate::Serialize for UpdateEditMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdateEditMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { message, pts, pts_count })
    }
}
/// `updateInlineBotCallbackQuery` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateInlineBotCallbackQueryConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `msg_id`.
    pub msg_id: crate::generated::types::InputBotInlineMessageID,
    /// Field `chat_instance`.
    pub chat_instance: i64,
    /// Field `data`.
    pub data: Option<crate::Bytes>,
    /// Field `game_short_name`.
    pub game_short_name: Option<crate::ByteString>,
}
impl UpdateInlineBotCallbackQueryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x691e9052;
}
impl crate::Serialize for UpdateInlineBotCallbackQueryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.data.is_some() { 1u32 << 0 } else { 0 } | if self.game_short_name.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.query_id.serialize(out);
        self.user_id.serialize(out);
        self.msg_id.serialize(out);
        self.chat_instance.serialize(out);
        if let Some(v) = &self.data {
            v.serialize(out);
        }
        if let Some(v) = &self.game_short_name {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateInlineBotCallbackQueryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let msg_id = <crate::generated::types::InputBotInlineMessageID>::deserialize_depth(input, depth)?;
        let chat_instance = <i64>::deserialize_depth(input, depth)?;
        let data = if flags & (1u32 << 0) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        let game_short_name = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, query_id, user_id, msg_id, chat_instance, data, game_short_name })
    }
}
/// `updateReadChannelOutbox` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadChannelOutboxConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `max_id`.
    pub max_id: i32,
}
impl UpdateReadChannelOutboxConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb75f99a9;
}
impl crate::Serialize for UpdateReadChannelOutboxConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
        self.max_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateReadChannelOutboxConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let max_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, max_id })
    }
}
/// `updateDraftMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDraftMessageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `saved_peer_id`.
    pub saved_peer_id: Option<crate::generated::types::Peer>,
    /// Field `draft`.
    pub draft: crate::generated::types::DraftMessage,
}
impl UpdateDraftMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xedfc111e;
}
impl crate::Serialize for UpdateDraftMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.top_msg_id.is_some() { 1u32 << 0 } else { 0 } | if self.saved_peer_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        if let Some(v) = &self.top_msg_id {
            v.serialize(out);
        }
        if let Some(v) = &self.saved_peer_id {
            v.serialize(out);
        }
        self.draft.serialize(out);
    }
}
impl crate::Deserialize for UpdateDraftMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let saved_peer_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let draft = <crate::generated::types::DraftMessage>::deserialize_depth(input, depth)?;
        Ok(Self { flags, peer, top_msg_id, saved_peer_id, draft })
    }
}
/// `updateReadFeaturedStickers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadFeaturedStickersConstructor {
}
impl UpdateReadFeaturedStickersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x571d2742;
}
impl crate::Serialize for UpdateReadFeaturedStickersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateReadFeaturedStickersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateRecentStickers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateRecentStickersConstructor {
}
impl UpdateRecentStickersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9a422c20;
}
impl crate::Serialize for UpdateRecentStickersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateRecentStickersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateConfig` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateConfigConstructor {
}
impl UpdateConfigConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa229dd06;
}
impl crate::Serialize for UpdateConfigConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateConfigConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updatePtsChanged` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePtsChangedConstructor {
}
impl UpdatePtsChangedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3354678f;
}
impl crate::Serialize for UpdatePtsChangedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdatePtsChangedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateChannelWebPage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChannelWebPageConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `webpage`.
    pub webpage: crate::generated::types::WebPage,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl UpdateChannelWebPageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2f2ba99f;
}
impl crate::Serialize for UpdateChannelWebPageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
        self.webpage.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdateChannelWebPageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let webpage = <crate::generated::types::WebPage>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, webpage, pts, pts_count })
    }
}
/// `updateDialogPinned` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDialogPinnedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `folder_id`.
    pub folder_id: Option<i32>,
    /// Field `peer`.
    pub peer: crate::generated::types::DialogPeer,
}
impl UpdateDialogPinnedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6e6fe51c;
}
impl crate::Serialize for UpdateDialogPinnedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.pinned { 1u32 << 0 } else { 0 } | if self.folder_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.folder_id {
            v.serialize(out);
        }
        self.peer.serialize(out);
    }
}
impl crate::Deserialize for UpdateDialogPinnedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let pinned = flags & (1u32 << 0) != 0;
        let folder_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let peer = <crate::generated::types::DialogPeer>::deserialize_depth(input, depth)?;
        Ok(Self { flags, pinned, folder_id, peer })
    }
}
/// `updatePinnedDialogs` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePinnedDialogsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `folder_id`.
    pub folder_id: Option<i32>,
    /// Field `order`.
    pub order: Option<Vec<crate::generated::types::DialogPeer>>,
}
impl UpdatePinnedDialogsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfa0f3ca2;
}
impl crate::Serialize for UpdatePinnedDialogsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.folder_id.is_some() { 1u32 << 1 } else { 0 } | if self.order.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.folder_id {
            v.serialize(out);
        }
        if let Some(v) = &self.order {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdatePinnedDialogsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let folder_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let order = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::DialogPeer>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, folder_id, order })
    }
}
/// `updateBotWebhookJSON` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotWebhookJSONConstructor {
    /// Field `data`.
    pub data: crate::generated::types::DataJSON,
}
impl UpdateBotWebhookJSONConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8317c0c3;
}
impl crate::Serialize for UpdateBotWebhookJSONConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.data.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotWebhookJSONConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let data = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        Ok(Self { data })
    }
}
/// `updateBotWebhookJSONQuery` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotWebhookJSONQueryConstructor {
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `data`.
    pub data: crate::generated::types::DataJSON,
    /// Field `timeout`.
    pub timeout: i32,
}
impl UpdateBotWebhookJSONQueryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9b9240a6;
}
impl crate::Serialize for UpdateBotWebhookJSONQueryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.query_id.serialize(out);
        self.data.serialize(out);
        self.timeout.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotWebhookJSONQueryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let data = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        let timeout = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { query_id, data, timeout })
    }
}
/// `updateBotShippingQuery` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotShippingQueryConstructor {
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `payload`.
    pub payload: crate::Bytes,
    /// Field `shipping_address`.
    pub shipping_address: crate::generated::types::PostAddress,
}
impl UpdateBotShippingQueryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb5aefd7d;
}
impl crate::Serialize for UpdateBotShippingQueryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.query_id.serialize(out);
        self.user_id.serialize(out);
        self.payload.serialize(out);
        self.shipping_address.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotShippingQueryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let payload = <crate::Bytes>::deserialize_depth(input, depth)?;
        let shipping_address = <crate::generated::types::PostAddress>::deserialize_depth(input, depth)?;
        Ok(Self { query_id, user_id, payload, shipping_address })
    }
}
/// `updateBotPrecheckoutQuery` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotPrecheckoutQueryConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `payload`.
    pub payload: crate::Bytes,
    /// Field `info`.
    pub info: Option<crate::generated::types::PaymentRequestedInfo>,
    /// Field `shipping_option_id`.
    pub shipping_option_id: Option<crate::ByteString>,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `total_amount`.
    pub total_amount: i64,
}
impl UpdateBotPrecheckoutQueryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8caa9a96;
}
impl crate::Serialize for UpdateBotPrecheckoutQueryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.info.is_some() { 1u32 << 0 } else { 0 } | if self.shipping_option_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.query_id.serialize(out);
        self.user_id.serialize(out);
        self.payload.serialize(out);
        if let Some(v) = &self.info {
            v.serialize(out);
        }
        if let Some(v) = &self.shipping_option_id {
            v.serialize(out);
        }
        self.currency.serialize(out);
        self.total_amount.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotPrecheckoutQueryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let payload = <crate::Bytes>::deserialize_depth(input, depth)?;
        let info = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::PaymentRequestedInfo>::deserialize_depth(input, depth)?) } else { None };
        let shipping_option_id = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let total_amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { flags, query_id, user_id, payload, info, shipping_option_id, currency, total_amount })
    }
}
/// `updatePhoneCall` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePhoneCallConstructor {
    /// Field `phone_call`.
    pub phone_call: crate::generated::types::PhoneCall,
}
impl UpdatePhoneCallConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xab0f6b1e;
}
impl crate::Serialize for UpdatePhoneCallConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.phone_call.serialize(out);
    }
}
impl crate::Deserialize for UpdatePhoneCallConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let phone_call = <crate::generated::types::PhoneCall>::deserialize_depth(input, depth)?;
        Ok(Self { phone_call })
    }
}
/// `updateLangPackTooLong` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateLangPackTooLongConstructor {
    /// Field `lang_code`.
    pub lang_code: crate::ByteString,
}
impl UpdateLangPackTooLongConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x46560264;
}
impl crate::Serialize for UpdateLangPackTooLongConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.lang_code.serialize(out);
    }
}
impl crate::Deserialize for UpdateLangPackTooLongConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let lang_code = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { lang_code })
    }
}
/// `updateLangPack` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateLangPackConstructor {
    /// Field `difference`.
    pub difference: crate::generated::types::LangPackDifference,
}
impl UpdateLangPackConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x56022f4d;
}
impl crate::Serialize for UpdateLangPackConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.difference.serialize(out);
    }
}
impl crate::Deserialize for UpdateLangPackConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let difference = <crate::generated::types::LangPackDifference>::deserialize_depth(input, depth)?;
        Ok(Self { difference })
    }
}
/// `updateFavedStickers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateFavedStickersConstructor {
}
impl UpdateFavedStickersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe511996d;
}
impl crate::Serialize for UpdateFavedStickersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateFavedStickersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateChannelReadMessagesContents` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChannelReadMessagesContentsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `saved_peer_id`.
    pub saved_peer_id: Option<crate::generated::types::Peer>,
    /// Field `messages`.
    pub messages: Vec<i32>,
}
impl UpdateChannelReadMessagesContentsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x25f324f7;
}
impl crate::Serialize for UpdateChannelReadMessagesContentsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.top_msg_id.is_some() { 1u32 << 0 } else { 0 } | if self.saved_peer_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.channel_id.serialize(out);
        if let Some(v) = &self.top_msg_id {
            v.serialize(out);
        }
        if let Some(v) = &self.saved_peer_id {
            v.serialize(out);
        }
        self.messages.serialize(out);
    }
}
impl crate::Deserialize for UpdateChannelReadMessagesContentsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let saved_peer_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, channel_id, top_msg_id, saved_peer_id, messages })
    }
}
/// `updateContactsReset` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateContactsResetConstructor {
}
impl UpdateContactsResetConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7084a7be;
}
impl crate::Serialize for UpdateContactsResetConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateContactsResetConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateChannelAvailableMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChannelAvailableMessagesConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `available_min_id`.
    pub available_min_id: i32,
}
impl UpdateChannelAvailableMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb23fc698;
}
impl crate::Serialize for UpdateChannelAvailableMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
        self.available_min_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateChannelAvailableMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let available_min_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, available_min_id })
    }
}
/// `updateDialogUnreadMark` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDialogUnreadMarkConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `unread`.
    pub unread: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::DialogPeer,
    /// Field `saved_peer_id`.
    pub saved_peer_id: Option<crate::generated::types::Peer>,
}
impl UpdateDialogUnreadMarkConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb658f23e;
}
impl crate::Serialize for UpdateDialogUnreadMarkConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.unread { 1u32 << 0 } else { 0 } | if self.saved_peer_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        if let Some(v) = &self.saved_peer_id {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateDialogUnreadMarkConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let unread = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::DialogPeer>::deserialize_depth(input, depth)?;
        let saved_peer_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, unread, peer, saved_peer_id })
    }
}
/// `updateMessagePoll` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateMessagePollConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `peer`.
    pub peer: Option<crate::generated::types::Peer>,
    /// Field `msg_id`.
    pub msg_id: Option<i32>,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `poll_id`.
    pub poll_id: i64,
    /// Field `poll`.
    pub poll: Option<crate::generated::types::Poll>,
    /// Field `results`.
    pub results: crate::generated::types::PollResults,
}
impl UpdateMessagePollConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd64c522b;
}
impl crate::Serialize for UpdateMessagePollConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000007) | if self.peer.is_some() { 1u32 << 1 } else { 0 } | if self.msg_id.is_some() { 1u32 << 1 } else { 0 } | if self.top_msg_id.is_some() { 1u32 << 2 } else { 0 } | if self.poll.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.peer {
            v.serialize(out);
        }
        if let Some(v) = &self.msg_id {
            v.serialize(out);
        }
        if let Some(v) = &self.top_msg_id {
            v.serialize(out);
        }
        self.poll_id.serialize(out);
        if let Some(v) = &self.poll {
            v.serialize(out);
        }
        self.results.serialize(out);
    }
}
impl crate::Deserialize for UpdateMessagePollConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let peer = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let msg_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let top_msg_id = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let poll_id = <i64>::deserialize_depth(input, depth)?;
        let poll = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Poll>::deserialize_depth(input, depth)?) } else { None };
        let results = <crate::generated::types::PollResults>::deserialize_depth(input, depth)?;
        Ok(Self { flags, peer, msg_id, top_msg_id, poll_id, poll, results })
    }
}
/// `updateChatDefaultBannedRights` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChatDefaultBannedRightsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `default_banned_rights`.
    pub default_banned_rights: crate::generated::types::ChatBannedRights,
    /// Field `version`.
    pub version: i32,
}
impl UpdateChatDefaultBannedRightsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x54c01850;
}
impl crate::Serialize for UpdateChatDefaultBannedRightsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.default_banned_rights.serialize(out);
        self.version.serialize(out);
    }
}
impl crate::Deserialize for UpdateChatDefaultBannedRightsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let default_banned_rights = <crate::generated::types::ChatBannedRights>::deserialize_depth(input, depth)?;
        let version = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, default_banned_rights, version })
    }
}
/// `updateFolderPeers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateFolderPeersConstructor {
    /// Field `folder_peers`.
    pub folder_peers: Vec<crate::generated::types::FolderPeer>,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl UpdateFolderPeersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x19360dc0;
}
impl crate::Serialize for UpdateFolderPeersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.folder_peers.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdateFolderPeersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let folder_peers = <Vec<crate::generated::types::FolderPeer>>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { folder_peers, pts, pts_count })
    }
}
/// `updatePeerSettings` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePeerSettingsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `settings`.
    pub settings: crate::generated::types::PeerSettings,
}
impl UpdatePeerSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6a7e7366;
}
impl crate::Serialize for UpdatePeerSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.settings.serialize(out);
    }
}
impl crate::Deserialize for UpdatePeerSettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let settings = <crate::generated::types::PeerSettings>::deserialize_depth(input, depth)?;
        Ok(Self { peer, settings })
    }
}
/// `updatePeerLocated` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePeerLocatedConstructor {
    /// Field `peers`.
    pub peers: Vec<crate::generated::types::PeerLocated>,
}
impl UpdatePeerLocatedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb4afcfb0;
}
impl crate::Serialize for UpdatePeerLocatedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peers.serialize(out);
    }
}
impl crate::Deserialize for UpdatePeerLocatedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peers = <Vec<crate::generated::types::PeerLocated>>::deserialize_depth(input, depth)?;
        Ok(Self { peers })
    }
}
/// `updateNewScheduledMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateNewScheduledMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl UpdateNewScheduledMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x39a51dfb;
}
impl crate::Serialize for UpdateNewScheduledMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
    }
}
impl crate::Deserialize for UpdateNewScheduledMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        Ok(Self { message })
    }
}
/// `updateDeleteScheduledMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDeleteScheduledMessagesConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `messages`.
    pub messages: Vec<i32>,
    /// Field `sent_messages`.
    pub sent_messages: Option<Vec<i32>>,
}
impl UpdateDeleteScheduledMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf2a71983;
}
impl crate::Serialize for UpdateDeleteScheduledMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.sent_messages.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.messages.serialize(out);
        if let Some(v) = &self.sent_messages {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateDeleteScheduledMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        let sent_messages = if flags & (1u32 << 0) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, peer, messages, sent_messages })
    }
}
/// `updateTheme` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateThemeConstructor {
    /// Field `theme`.
    pub theme: crate::generated::types::Theme,
}
impl UpdateThemeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8216fba3;
}
impl crate::Serialize for UpdateThemeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.theme.serialize(out);
    }
}
impl crate::Deserialize for UpdateThemeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let theme = <crate::generated::types::Theme>::deserialize_depth(input, depth)?;
        Ok(Self { theme })
    }
}
/// `updateGeoLiveViewed` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateGeoLiveViewedConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `msg_id`.
    pub msg_id: i32,
}
impl UpdateGeoLiveViewedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x871fb939;
}
impl crate::Serialize for UpdateGeoLiveViewedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.msg_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateGeoLiveViewedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, msg_id })
    }
}
/// `updateLoginToken` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateLoginTokenConstructor {
}
impl UpdateLoginTokenConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x564fe691;
}
impl crate::Serialize for UpdateLoginTokenConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateLoginTokenConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateMessagePollVote` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateMessagePollVoteConstructor {
    /// Field `poll_id`.
    pub poll_id: i64,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `options`.
    pub options: Vec<crate::Bytes>,
    /// Field `positions`.
    pub positions: Vec<i32>,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateMessagePollVoteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7699f014;
}
impl crate::Serialize for UpdateMessagePollVoteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.poll_id.serialize(out);
        self.peer.serialize(out);
        self.options.serialize(out);
        self.positions.serialize(out);
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateMessagePollVoteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let poll_id = <i64>::deserialize_depth(input, depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let options = <Vec<crate::Bytes>>::deserialize_depth(input, depth)?;
        let positions = <Vec<i32>>::deserialize_depth(input, depth)?;
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { poll_id, peer, options, positions, qts })
    }
}
/// `updateDialogFilter` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDialogFilterConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `id`.
    pub id: i32,
    /// Field `filter`.
    pub filter: Option<crate::generated::types::DialogFilter>,
}
impl UpdateDialogFilterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x26ffde7d;
}
impl crate::Serialize for UpdateDialogFilterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.filter.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        if let Some(v) = &self.filter {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateDialogFilterConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let id = <i32>::deserialize_depth(input, depth)?;
        let filter = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::DialogFilter>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, id, filter })
    }
}
/// `updateDialogFilterOrder` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDialogFilterOrderConstructor {
    /// Field `order`.
    pub order: Vec<i32>,
}
impl UpdateDialogFilterOrderConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa5d72105;
}
impl crate::Serialize for UpdateDialogFilterOrderConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.order.serialize(out);
    }
}
impl crate::Deserialize for UpdateDialogFilterOrderConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let order = <Vec<i32>>::deserialize_depth(input, depth)?;
        Ok(Self { order })
    }
}
/// `updateDialogFilters` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDialogFiltersConstructor {
}
impl UpdateDialogFiltersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3504914f;
}
impl crate::Serialize for UpdateDialogFiltersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateDialogFiltersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updatePhoneCallSignalingData` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePhoneCallSignalingDataConstructor {
    /// Field `phone_call_id`.
    pub phone_call_id: i64,
    /// Field `data`.
    pub data: crate::Bytes,
}
impl UpdatePhoneCallSignalingDataConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2661bf09;
}
impl crate::Serialize for UpdatePhoneCallSignalingDataConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.phone_call_id.serialize(out);
        self.data.serialize(out);
    }
}
impl crate::Deserialize for UpdatePhoneCallSignalingDataConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let phone_call_id = <i64>::deserialize_depth(input, depth)?;
        let data = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { phone_call_id, data })
    }
}
/// `updateChannelMessageForwards` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChannelMessageForwardsConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `id`.
    pub id: i32,
    /// Field `forwards`.
    pub forwards: i32,
}
impl UpdateChannelMessageForwardsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd29a27f4;
}
impl crate::Serialize for UpdateChannelMessageForwardsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
        self.id.serialize(out);
        self.forwards.serialize(out);
    }
}
impl crate::Deserialize for UpdateChannelMessageForwardsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let id = <i32>::deserialize_depth(input, depth)?;
        let forwards = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, id, forwards })
    }
}
/// `updateReadChannelDiscussionInbox` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadChannelDiscussionInboxConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `top_msg_id`.
    pub top_msg_id: i32,
    /// Field `read_max_id`.
    pub read_max_id: i32,
    /// Field `broadcast_id`.
    pub broadcast_id: Option<i64>,
    /// Field `broadcast_post`.
    pub broadcast_post: Option<i32>,
}
impl UpdateReadChannelDiscussionInboxConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd6b19546;
}
impl crate::Serialize for UpdateReadChannelDiscussionInboxConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.broadcast_id.is_some() { 1u32 << 0 } else { 0 } | if self.broadcast_post.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.channel_id.serialize(out);
        self.top_msg_id.serialize(out);
        self.read_max_id.serialize(out);
        if let Some(v) = &self.broadcast_id {
            v.serialize(out);
        }
        if let Some(v) = &self.broadcast_post {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateReadChannelDiscussionInboxConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let top_msg_id = <i32>::deserialize_depth(input, depth)?;
        let read_max_id = <i32>::deserialize_depth(input, depth)?;
        let broadcast_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let broadcast_post = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, channel_id, top_msg_id, read_max_id, broadcast_id, broadcast_post })
    }
}
/// `updateReadChannelDiscussionOutbox` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadChannelDiscussionOutboxConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `top_msg_id`.
    pub top_msg_id: i32,
    /// Field `read_max_id`.
    pub read_max_id: i32,
}
impl UpdateReadChannelDiscussionOutboxConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x695c9e7c;
}
impl crate::Serialize for UpdateReadChannelDiscussionOutboxConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
        self.top_msg_id.serialize(out);
        self.read_max_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateReadChannelDiscussionOutboxConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let top_msg_id = <i32>::deserialize_depth(input, depth)?;
        let read_max_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, top_msg_id, read_max_id })
    }
}
/// `updatePeerBlocked` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePeerBlockedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `blocked`.
    pub blocked: bool,
    /// Field `blocked_my_stories_from`.
    pub blocked_my_stories_from: bool,
    /// Field `peer_id`.
    pub peer_id: crate::generated::types::Peer,
}
impl UpdatePeerBlockedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xebe07752;
}
impl crate::Serialize for UpdatePeerBlockedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.blocked { 1u32 << 0 } else { 0 } | if self.blocked_my_stories_from { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer_id.serialize(out);
    }
}
impl crate::Deserialize for UpdatePeerBlockedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let blocked = flags & (1u32 << 0) != 0;
        let blocked_my_stories_from = flags & (1u32 << 1) != 0;
        let peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        Ok(Self { flags, blocked, blocked_my_stories_from, peer_id })
    }
}
/// `updateChannelUserTyping` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChannelUserTypingConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `from_id`.
    pub from_id: crate::generated::types::Peer,
    /// Field `action`.
    pub action: crate::generated::types::SendMessageAction,
}
impl UpdateChannelUserTypingConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8c88c923;
}
impl crate::Serialize for UpdateChannelUserTypingConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.top_msg_id.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.channel_id.serialize(out);
        if let Some(v) = &self.top_msg_id {
            v.serialize(out);
        }
        self.from_id.serialize(out);
        self.action.serialize(out);
    }
}
impl crate::Deserialize for UpdateChannelUserTypingConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let from_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let action = <crate::generated::types::SendMessageAction>::deserialize_depth(input, depth)?;
        Ok(Self { flags, channel_id, top_msg_id, from_id, action })
    }
}
/// `updatePinnedMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePinnedMessagesConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `messages`.
    pub messages: Vec<i32>,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl UpdatePinnedMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xed85eab5;
}
impl crate::Serialize for UpdatePinnedMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.pinned { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.messages.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdatePinnedMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let pinned = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, pinned, peer, messages, pts, pts_count })
    }
}
/// `updatePinnedChannelMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePinnedChannelMessagesConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `messages`.
    pub messages: Vec<i32>,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl UpdatePinnedChannelMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5bb98608;
}
impl crate::Serialize for UpdatePinnedChannelMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.pinned { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.channel_id.serialize(out);
        self.messages.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdatePinnedChannelMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let pinned = flags & (1u32 << 0) != 0;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, pinned, channel_id, messages, pts, pts_count })
    }
}
/// `updateChat` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChatConstructor {
    /// Field `chat_id`.
    pub chat_id: i64,
}
impl UpdateChatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf89a6a4e;
}
impl crate::Serialize for UpdateChatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateChatConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chat_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { chat_id })
    }
}
/// `updateGroupCallParticipants` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateGroupCallParticipantsConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
    /// Field `participants`.
    pub participants: Vec<crate::generated::types::GroupCallParticipant>,
    /// Field `version`.
    pub version: i32,
}
impl UpdateGroupCallParticipantsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf2ebdb4e;
}
impl crate::Serialize for UpdateGroupCallParticipantsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.call.serialize(out);
        self.participants.serialize(out);
        self.version.serialize(out);
    }
}
impl crate::Deserialize for UpdateGroupCallParticipantsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let call = <crate::generated::types::InputGroupCall>::deserialize_depth(input, depth)?;
        let participants = <Vec<crate::generated::types::GroupCallParticipant>>::deserialize_depth(input, depth)?;
        let version = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { call, participants, version })
    }
}
/// `updateGroupCall` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateGroupCallConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `live_story`.
    pub live_story: bool,
    /// Field `peer`.
    pub peer: Option<crate::generated::types::Peer>,
    /// Field `call`.
    pub call: crate::generated::types::GroupCall,
}
impl UpdateGroupCallConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9d2216e0;
}
impl crate::Serialize for UpdateGroupCallConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000006) | if self.live_story { 1u32 << 2 } else { 0 } | if self.peer.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.peer {
            v.serialize(out);
        }
        self.call.serialize(out);
    }
}
impl crate::Deserialize for UpdateGroupCallConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let live_story = flags & (1u32 << 2) != 0;
        let peer = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let call = <crate::generated::types::GroupCall>::deserialize_depth(input, depth)?;
        Ok(Self { flags, live_story, peer, call })
    }
}
/// `updatePeerHistoryTTL` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePeerHistoryTTLConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `ttl_period`.
    pub ttl_period: Option<i32>,
}
impl UpdatePeerHistoryTTLConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbb9bb9a5;
}
impl crate::Serialize for UpdatePeerHistoryTTLConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.ttl_period.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        if let Some(v) = &self.ttl_period {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdatePeerHistoryTTLConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let ttl_period = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, peer, ttl_period })
    }
}
/// `updateChatParticipant` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChatParticipantConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `chat_id`.
    pub chat_id: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `actor_id`.
    pub actor_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `prev_participant`.
    pub prev_participant: Option<crate::generated::types::ChatParticipant>,
    /// Field `new_participant`.
    pub new_participant: Option<crate::generated::types::ChatParticipant>,
    /// Field `invite`.
    pub invite: Option<crate::generated::types::ExportedChatInvite>,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateChatParticipantConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd087663a;
}
impl crate::Serialize for UpdateChatParticipantConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000007) | if self.prev_participant.is_some() { 1u32 << 0 } else { 0 } | if self.new_participant.is_some() { 1u32 << 1 } else { 0 } | if self.invite.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.chat_id.serialize(out);
        self.date.serialize(out);
        self.actor_id.serialize(out);
        self.user_id.serialize(out);
        if let Some(v) = &self.prev_participant {
            v.serialize(out);
        }
        if let Some(v) = &self.new_participant {
            v.serialize(out);
        }
        if let Some(v) = &self.invite {
            v.serialize(out);
        }
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateChatParticipantConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let chat_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let actor_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let prev_participant = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::ChatParticipant>::deserialize_depth(input, depth)?) } else { None };
        let new_participant = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ChatParticipant>::deserialize_depth(input, depth)?) } else { None };
        let invite = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?) } else { None };
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, chat_id, date, actor_id, user_id, prev_participant, new_participant, invite, qts })
    }
}
/// `updateChannelParticipant` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChannelParticipantConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `via_chatlist`.
    pub via_chatlist: bool,
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `actor_id`.
    pub actor_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `prev_participant`.
    pub prev_participant: Option<crate::generated::types::ChannelParticipant>,
    /// Field `new_participant`.
    pub new_participant: Option<crate::generated::types::ChannelParticipant>,
    /// Field `invite`.
    pub invite: Option<crate::generated::types::ExportedChatInvite>,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateChannelParticipantConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x985d3abb;
}
impl crate::Serialize for UpdateChannelParticipantConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000f) | if self.via_chatlist { 1u32 << 3 } else { 0 } | if self.prev_participant.is_some() { 1u32 << 0 } else { 0 } | if self.new_participant.is_some() { 1u32 << 1 } else { 0 } | if self.invite.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.channel_id.serialize(out);
        self.date.serialize(out);
        self.actor_id.serialize(out);
        self.user_id.serialize(out);
        if let Some(v) = &self.prev_participant {
            v.serialize(out);
        }
        if let Some(v) = &self.new_participant {
            v.serialize(out);
        }
        if let Some(v) = &self.invite {
            v.serialize(out);
        }
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateChannelParticipantConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let via_chatlist = flags & (1u32 << 3) != 0;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let actor_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let prev_participant = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::ChannelParticipant>::deserialize_depth(input, depth)?) } else { None };
        let new_participant = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ChannelParticipant>::deserialize_depth(input, depth)?) } else { None };
        let invite = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?) } else { None };
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, via_chatlist, channel_id, date, actor_id, user_id, prev_participant, new_participant, invite, qts })
    }
}
/// `updateBotStopped` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotStoppedConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `stopped`.
    pub stopped: crate::generated::types::Bool,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateBotStoppedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc4870a49;
}
impl crate::Serialize for UpdateBotStoppedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.date.serialize(out);
        self.stopped.serialize(out);
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotStoppedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let stopped = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, date, stopped, qts })
    }
}
/// `updateGroupCallConnection` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateGroupCallConnectionConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `presentation`.
    pub presentation: bool,
    /// Field `params`.
    pub params: crate::generated::types::DataJSON,
}
impl UpdateGroupCallConnectionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0b783982;
}
impl crate::Serialize for UpdateGroupCallConnectionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.presentation { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.params.serialize(out);
    }
}
impl crate::Deserialize for UpdateGroupCallConnectionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let presentation = flags & (1u32 << 0) != 0;
        let params = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        Ok(Self { flags, presentation, params })
    }
}
/// `updateBotCommands` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotCommandsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `commands`.
    pub commands: Vec<crate::generated::types::BotCommand>,
}
impl UpdateBotCommandsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4d712f2e;
}
impl crate::Serialize for UpdateBotCommandsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.bot_id.serialize(out);
        self.commands.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotCommandsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let bot_id = <i64>::deserialize_depth(input, depth)?;
        let commands = <Vec<crate::generated::types::BotCommand>>::deserialize_depth(input, depth)?;
        Ok(Self { peer, bot_id, commands })
    }
}
/// `updatePendingJoinRequests` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePendingJoinRequestsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `requests_pending`.
    pub requests_pending: i32,
    /// Field `recent_requesters`.
    pub recent_requesters: Vec<i64>,
}
impl UpdatePendingJoinRequestsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7063c3db;
}
impl crate::Serialize for UpdatePendingJoinRequestsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.requests_pending.serialize(out);
        self.recent_requesters.serialize(out);
    }
}
impl crate::Deserialize for UpdatePendingJoinRequestsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let requests_pending = <i32>::deserialize_depth(input, depth)?;
        let recent_requesters = <Vec<i64>>::deserialize_depth(input, depth)?;
        Ok(Self { peer, requests_pending, recent_requesters })
    }
}
/// `updateBotChatInviteRequester` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotChatInviteRequesterConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `about`.
    pub about: crate::ByteString,
    /// Field `invite`.
    pub invite: crate::generated::types::ExportedChatInvite,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateBotChatInviteRequesterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x11dfa986;
}
impl crate::Serialize for UpdateBotChatInviteRequesterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.date.serialize(out);
        self.user_id.serialize(out);
        self.about.serialize(out);
        self.invite.serialize(out);
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotChatInviteRequesterConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let about = <crate::ByteString>::deserialize_depth(input, depth)?;
        let invite = <crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?;
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, date, user_id, about, invite, qts })
    }
}
/// `updateMessageReactions` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateMessageReactionsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `saved_peer_id`.
    pub saved_peer_id: Option<crate::generated::types::Peer>,
    /// Field `reactions`.
    pub reactions: crate::generated::types::MessageReactions,
}
impl UpdateMessageReactionsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1e297bfa;
}
impl crate::Serialize for UpdateMessageReactionsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.top_msg_id.is_some() { 1u32 << 0 } else { 0 } | if self.saved_peer_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.msg_id.serialize(out);
        if let Some(v) = &self.top_msg_id {
            v.serialize(out);
        }
        if let Some(v) = &self.saved_peer_id {
            v.serialize(out);
        }
        self.reactions.serialize(out);
    }
}
impl crate::Deserialize for UpdateMessageReactionsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let saved_peer_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let reactions = <crate::generated::types::MessageReactions>::deserialize_depth(input, depth)?;
        Ok(Self { flags, peer, msg_id, top_msg_id, saved_peer_id, reactions })
    }
}
/// `updateAttachMenuBots` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateAttachMenuBotsConstructor {
}
impl UpdateAttachMenuBotsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x17b7a20b;
}
impl crate::Serialize for UpdateAttachMenuBotsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateAttachMenuBotsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateWebViewResultSent` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateWebViewResultSentConstructor {
    /// Field `query_id`.
    pub query_id: i64,
}
impl UpdateWebViewResultSentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1592b79d;
}
impl crate::Serialize for UpdateWebViewResultSentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.query_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateWebViewResultSentConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let query_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { query_id })
    }
}
/// `updateBotMenuButton` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotMenuButtonConstructor {
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `button`.
    pub button: crate::generated::types::BotMenuButton,
}
impl UpdateBotMenuButtonConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x14b85813;
}
impl crate::Serialize for UpdateBotMenuButtonConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.bot_id.serialize(out);
        self.button.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotMenuButtonConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let bot_id = <i64>::deserialize_depth(input, depth)?;
        let button = <crate::generated::types::BotMenuButton>::deserialize_depth(input, depth)?;
        Ok(Self { bot_id, button })
    }
}
/// `updateSavedRingtones` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateSavedRingtonesConstructor {
}
impl UpdateSavedRingtonesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x74d8be99;
}
impl crate::Serialize for UpdateSavedRingtonesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateSavedRingtonesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateTranscribedAudio` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateTranscribedAudioConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `pending`.
    pub pending: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `transcription_id`.
    pub transcription_id: i64,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl UpdateTranscribedAudioConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0084cd5a;
}
impl crate::Serialize for UpdateTranscribedAudioConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.pending { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.msg_id.serialize(out);
        self.transcription_id.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for UpdateTranscribedAudioConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let pending = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let transcription_id = <i64>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, pending, peer, msg_id, transcription_id, text })
    }
}
/// `updateReadFeaturedEmojiStickers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadFeaturedEmojiStickersConstructor {
}
impl UpdateReadFeaturedEmojiStickersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfb4c496c;
}
impl crate::Serialize for UpdateReadFeaturedEmojiStickersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateReadFeaturedEmojiStickersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateUserEmojiStatus` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateUserEmojiStatusConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `emoji_status`.
    pub emoji_status: crate::generated::types::EmojiStatus,
}
impl UpdateUserEmojiStatusConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x28373599;
}
impl crate::Serialize for UpdateUserEmojiStatusConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.emoji_status.serialize(out);
    }
}
impl crate::Deserialize for UpdateUserEmojiStatusConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let emoji_status = <crate::generated::types::EmojiStatus>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, emoji_status })
    }
}
/// `updateRecentEmojiStatuses` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateRecentEmojiStatusesConstructor {
}
impl UpdateRecentEmojiStatusesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x30f443db;
}
impl crate::Serialize for UpdateRecentEmojiStatusesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateRecentEmojiStatusesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateRecentReactions` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateRecentReactionsConstructor {
}
impl UpdateRecentReactionsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6f7863f4;
}
impl crate::Serialize for UpdateRecentReactionsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateRecentReactionsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateMoveStickerSetToTop` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateMoveStickerSetToTopConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `masks`.
    pub masks: bool,
    /// Field `emojis`.
    pub emojis: bool,
    /// Field `stickerset`.
    pub stickerset: i64,
}
impl UpdateMoveStickerSetToTopConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x86fccf85;
}
impl crate::Serialize for UpdateMoveStickerSetToTopConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.masks { 1u32 << 0 } else { 0 } | if self.emojis { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.stickerset.serialize(out);
    }
}
impl crate::Deserialize for UpdateMoveStickerSetToTopConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let masks = flags & (1u32 << 0) != 0;
        let emojis = flags & (1u32 << 1) != 0;
        let stickerset = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { flags, masks, emojis, stickerset })
    }
}
/// `updateMessageExtendedMedia` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateMessageExtendedMediaConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `extended_media`.
    pub extended_media: Vec<crate::generated::types::MessageExtendedMedia>,
}
impl UpdateMessageExtendedMediaConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd5a41724;
}
impl crate::Serialize for UpdateMessageExtendedMediaConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.msg_id.serialize(out);
        self.extended_media.serialize(out);
    }
}
impl crate::Deserialize for UpdateMessageExtendedMediaConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let extended_media = <Vec<crate::generated::types::MessageExtendedMedia>>::deserialize_depth(input, depth)?;
        Ok(Self { peer, msg_id, extended_media })
    }
}
/// `updateUser` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateUserConstructor {
    /// Field `user_id`.
    pub user_id: i64,
}
impl UpdateUserConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x20529438;
}
impl crate::Serialize for UpdateUserConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateUserConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { user_id })
    }
}
/// `updateAutoSaveSettings` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateAutoSaveSettingsConstructor {
}
impl UpdateAutoSaveSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xec05b097;
}
impl crate::Serialize for UpdateAutoSaveSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateAutoSaveSettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateStory` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStoryConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `story`.
    pub story: crate::generated::types::StoryItem,
}
impl UpdateStoryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x75b3b798;
}
impl crate::Serialize for UpdateStoryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.story.serialize(out);
    }
}
impl crate::Deserialize for UpdateStoryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let story = <crate::generated::types::StoryItem>::deserialize_depth(input, depth)?;
        Ok(Self { peer, story })
    }
}
/// `updateReadStories` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadStoriesConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `max_id`.
    pub max_id: i32,
}
impl UpdateReadStoriesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf74e932b;
}
impl crate::Serialize for UpdateReadStoriesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.max_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateReadStoriesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let max_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, max_id })
    }
}
/// `updateStoryID` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStoryIDConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `random_id`.
    pub random_id: i64,
}
impl UpdateStoryIDConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1bf335b9;
}
impl crate::Serialize for UpdateStoryIDConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.random_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateStoryIDConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i32>::deserialize_depth(input, depth)?;
        let random_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { id, random_id })
    }
}
/// `updateStoriesStealthMode` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStoriesStealthModeConstructor {
    /// Field `stealth_mode`.
    pub stealth_mode: crate::generated::types::StoriesStealthMode,
}
impl UpdateStoriesStealthModeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2c084dc1;
}
impl crate::Serialize for UpdateStoriesStealthModeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.stealth_mode.serialize(out);
    }
}
impl crate::Deserialize for UpdateStoriesStealthModeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let stealth_mode = <crate::generated::types::StoriesStealthMode>::deserialize_depth(input, depth)?;
        Ok(Self { stealth_mode })
    }
}
/// `updateSentStoryReaction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateSentStoryReactionConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `story_id`.
    pub story_id: i32,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
}
impl UpdateSentStoryReactionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7d627683;
}
impl crate::Serialize for UpdateSentStoryReactionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.story_id.serialize(out);
        self.reaction.serialize(out);
    }
}
impl crate::Deserialize for UpdateSentStoryReactionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let story_id = <i32>::deserialize_depth(input, depth)?;
        let reaction = <crate::generated::types::Reaction>::deserialize_depth(input, depth)?;
        Ok(Self { peer, story_id, reaction })
    }
}
/// `updateBotChatBoost` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotChatBoostConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `boost`.
    pub boost: crate::generated::types::Boost,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateBotChatBoostConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x904dd49c;
}
impl crate::Serialize for UpdateBotChatBoostConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.boost.serialize(out);
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotChatBoostConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let boost = <crate::generated::types::Boost>::deserialize_depth(input, depth)?;
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, boost, qts })
    }
}
/// `updateChannelViewForumAsMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChannelViewForumAsMessagesConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `enabled`.
    pub enabled: crate::generated::types::Bool,
}
impl UpdateChannelViewForumAsMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x07b68920;
}
impl crate::Serialize for UpdateChannelViewForumAsMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
        self.enabled.serialize(out);
    }
}
impl crate::Deserialize for UpdateChannelViewForumAsMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let enabled = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, enabled })
    }
}
/// `updatePeerWallpaper` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePeerWallpaperConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `wallpaper_overridden`.
    pub wallpaper_overridden: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `wallpaper`.
    pub wallpaper: Option<crate::generated::types::WallPaper>,
}
impl UpdatePeerWallpaperConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xae3f101d;
}
impl crate::Serialize for UpdatePeerWallpaperConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.wallpaper_overridden { 1u32 << 1 } else { 0 } | if self.wallpaper.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        if let Some(v) = &self.wallpaper {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdatePeerWallpaperConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let wallpaper_overridden = flags & (1u32 << 1) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let wallpaper = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::WallPaper>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, wallpaper_overridden, peer, wallpaper })
    }
}
/// `updateBotMessageReaction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotMessageReactionConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `actor`.
    pub actor: crate::generated::types::Peer,
    /// Field `old_reactions`.
    pub old_reactions: Vec<crate::generated::types::Reaction>,
    /// Field `new_reactions`.
    pub new_reactions: Vec<crate::generated::types::Reaction>,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateBotMessageReactionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xac21d3ce;
}
impl crate::Serialize for UpdateBotMessageReactionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.msg_id.serialize(out);
        self.date.serialize(out);
        self.actor.serialize(out);
        self.old_reactions.serialize(out);
        self.new_reactions.serialize(out);
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotMessageReactionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let actor = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let old_reactions = <Vec<crate::generated::types::Reaction>>::deserialize_depth(input, depth)?;
        let new_reactions = <Vec<crate::generated::types::Reaction>>::deserialize_depth(input, depth)?;
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, msg_id, date, actor, old_reactions, new_reactions, qts })
    }
}
/// `updateBotMessageReactions` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotMessageReactionsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `reactions`.
    pub reactions: Vec<crate::generated::types::ReactionCount>,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateBotMessageReactionsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x09cb7759;
}
impl crate::Serialize for UpdateBotMessageReactionsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.msg_id.serialize(out);
        self.date.serialize(out);
        self.reactions.serialize(out);
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotMessageReactionsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let reactions = <Vec<crate::generated::types::ReactionCount>>::deserialize_depth(input, depth)?;
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, msg_id, date, reactions, qts })
    }
}
/// `updateSavedDialogPinned` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateSavedDialogPinnedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::DialogPeer,
}
impl UpdateSavedDialogPinnedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xaeaf9e74;
}
impl crate::Serialize for UpdateSavedDialogPinnedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.pinned { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
    }
}
impl crate::Deserialize for UpdateSavedDialogPinnedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let pinned = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::DialogPeer>::deserialize_depth(input, depth)?;
        Ok(Self { flags, pinned, peer })
    }
}
/// `updatePinnedSavedDialogs` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePinnedSavedDialogsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `order`.
    pub order: Option<Vec<crate::generated::types::DialogPeer>>,
}
impl UpdatePinnedSavedDialogsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x686c85a6;
}
impl crate::Serialize for UpdatePinnedSavedDialogsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.order.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.order {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdatePinnedSavedDialogsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let order = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::DialogPeer>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, order })
    }
}
/// `updateSavedReactionTags` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateSavedReactionTagsConstructor {
}
impl UpdateSavedReactionTagsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x39c67432;
}
impl crate::Serialize for UpdateSavedReactionTagsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateSavedReactionTagsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateSmsJob` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateSmsJobConstructor {
    /// Field `job_id`.
    pub job_id: crate::ByteString,
}
impl UpdateSmsJobConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf16269d4;
}
impl crate::Serialize for UpdateSmsJobConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.job_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateSmsJobConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let job_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { job_id })
    }
}
/// `updateQuickReplies` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateQuickRepliesConstructor {
    /// Field `quick_replies`.
    pub quick_replies: Vec<crate::generated::types::QuickReply>,
}
impl UpdateQuickRepliesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf9470ab2;
}
impl crate::Serialize for UpdateQuickRepliesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.quick_replies.serialize(out);
    }
}
impl crate::Deserialize for UpdateQuickRepliesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let quick_replies = <Vec<crate::generated::types::QuickReply>>::deserialize_depth(input, depth)?;
        Ok(Self { quick_replies })
    }
}
/// `updateNewQuickReply` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateNewQuickReplyConstructor {
    /// Field `quick_reply`.
    pub quick_reply: crate::generated::types::QuickReply,
}
impl UpdateNewQuickReplyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf53da717;
}
impl crate::Serialize for UpdateNewQuickReplyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.quick_reply.serialize(out);
    }
}
impl crate::Deserialize for UpdateNewQuickReplyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let quick_reply = <crate::generated::types::QuickReply>::deserialize_depth(input, depth)?;
        Ok(Self { quick_reply })
    }
}
/// `updateDeleteQuickReply` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDeleteQuickReplyConstructor {
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
}
impl UpdateDeleteQuickReplyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x53e6f1ec;
}
impl crate::Serialize for UpdateDeleteQuickReplyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.shortcut_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateDeleteQuickReplyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let shortcut_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { shortcut_id })
    }
}
/// `updateQuickReplyMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateQuickReplyMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl UpdateQuickReplyMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3e050d0f;
}
impl crate::Serialize for UpdateQuickReplyMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
    }
}
impl crate::Deserialize for UpdateQuickReplyMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        Ok(Self { message })
    }
}
/// `updateDeleteQuickReplyMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDeleteQuickReplyMessagesConstructor {
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
    /// Field `messages`.
    pub messages: Vec<i32>,
}
impl UpdateDeleteQuickReplyMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x566fe7cd;
}
impl crate::Serialize for UpdateDeleteQuickReplyMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.shortcut_id.serialize(out);
        self.messages.serialize(out);
    }
}
impl crate::Deserialize for UpdateDeleteQuickReplyMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let shortcut_id = <i32>::deserialize_depth(input, depth)?;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        Ok(Self { shortcut_id, messages })
    }
}
/// `updateBotBusinessConnect` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotBusinessConnectConstructor {
    /// Field `connection`.
    pub connection: crate::generated::types::BotBusinessConnection,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateBotBusinessConnectConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8ae5c97a;
}
impl crate::Serialize for UpdateBotBusinessConnectConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.connection.serialize(out);
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotBusinessConnectConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let connection = <crate::generated::types::BotBusinessConnection>::deserialize_depth(input, depth)?;
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { connection, qts })
    }
}
/// `updateBotNewBusinessMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotNewBusinessMessageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `connection_id`.
    pub connection_id: crate::ByteString,
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `reply_to_message`.
    pub reply_to_message: Option<crate::generated::types::Message>,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateBotNewBusinessMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9ddb347c;
}
impl crate::Serialize for UpdateBotNewBusinessMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.reply_to_message.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.connection_id.serialize(out);
        self.message.serialize(out);
        if let Some(v) = &self.reply_to_message {
            v.serialize(out);
        }
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotNewBusinessMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let connection_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let reply_to_message = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Message>::deserialize_depth(input, depth)?) } else { None };
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, connection_id, message, reply_to_message, qts })
    }
}
/// `updateBotEditBusinessMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotEditBusinessMessageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `connection_id`.
    pub connection_id: crate::ByteString,
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `reply_to_message`.
    pub reply_to_message: Option<crate::generated::types::Message>,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateBotEditBusinessMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x07df587c;
}
impl crate::Serialize for UpdateBotEditBusinessMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.reply_to_message.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.connection_id.serialize(out);
        self.message.serialize(out);
        if let Some(v) = &self.reply_to_message {
            v.serialize(out);
        }
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotEditBusinessMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let connection_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let reply_to_message = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Message>::deserialize_depth(input, depth)?) } else { None };
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, connection_id, message, reply_to_message, qts })
    }
}
/// `updateBotDeleteBusinessMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotDeleteBusinessMessageConstructor {
    /// Field `connection_id`.
    pub connection_id: crate::ByteString,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `messages`.
    pub messages: Vec<i32>,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateBotDeleteBusinessMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa02a982e;
}
impl crate::Serialize for UpdateBotDeleteBusinessMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.connection_id.serialize(out);
        self.peer.serialize(out);
        self.messages.serialize(out);
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotDeleteBusinessMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let connection_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { connection_id, peer, messages, qts })
    }
}
/// `updateNewStoryReaction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateNewStoryReactionConstructor {
    /// Field `story_id`.
    pub story_id: i32,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
}
impl UpdateNewStoryReactionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1824e40b;
}
impl crate::Serialize for UpdateNewStoryReactionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.story_id.serialize(out);
        self.peer.serialize(out);
        self.reaction.serialize(out);
    }
}
impl crate::Deserialize for UpdateNewStoryReactionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let story_id = <i32>::deserialize_depth(input, depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let reaction = <crate::generated::types::Reaction>::deserialize_depth(input, depth)?;
        Ok(Self { story_id, peer, reaction })
    }
}
/// `updateStarsBalance` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStarsBalanceConstructor {
    /// Field `balance`.
    pub balance: crate::generated::types::StarsAmount,
}
impl UpdateStarsBalanceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4e80a379;
}
impl crate::Serialize for UpdateStarsBalanceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.balance.serialize(out);
    }
}
impl crate::Deserialize for UpdateStarsBalanceConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let balance = <crate::generated::types::StarsAmount>::deserialize_depth(input, depth)?;
        Ok(Self { balance })
    }
}
/// `updateBusinessBotCallbackQuery` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBusinessBotCallbackQueryConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `connection_id`.
    pub connection_id: crate::ByteString,
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `reply_to_message`.
    pub reply_to_message: Option<crate::generated::types::Message>,
    /// Field `chat_instance`.
    pub chat_instance: i64,
    /// Field `data`.
    pub data: Option<crate::Bytes>,
}
impl UpdateBusinessBotCallbackQueryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1ea2fda7;
}
impl crate::Serialize for UpdateBusinessBotCallbackQueryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000005) | if self.reply_to_message.is_some() { 1u32 << 2 } else { 0 } | if self.data.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.query_id.serialize(out);
        self.user_id.serialize(out);
        self.connection_id.serialize(out);
        self.message.serialize(out);
        if let Some(v) = &self.reply_to_message {
            v.serialize(out);
        }
        self.chat_instance.serialize(out);
        if let Some(v) = &self.data {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateBusinessBotCallbackQueryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let connection_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let reply_to_message = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::Message>::deserialize_depth(input, depth)?) } else { None };
        let chat_instance = <i64>::deserialize_depth(input, depth)?;
        let data = if flags & (1u32 << 0) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, query_id, user_id, connection_id, message, reply_to_message, chat_instance, data })
    }
}
/// `updateStarsRevenueStatus` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStarsRevenueStatusConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `status`.
    pub status: crate::generated::types::StarsRevenueStatus,
}
impl UpdateStarsRevenueStatusConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa584b019;
}
impl crate::Serialize for UpdateStarsRevenueStatusConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.status.serialize(out);
    }
}
impl crate::Deserialize for UpdateStarsRevenueStatusConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let status = <crate::generated::types::StarsRevenueStatus>::deserialize_depth(input, depth)?;
        Ok(Self { peer, status })
    }
}
/// `updateBotPurchasedPaidMedia` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotPurchasedPaidMediaConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `payload`.
    pub payload: crate::ByteString,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateBotPurchasedPaidMediaConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x283bd312;
}
impl crate::Serialize for UpdateBotPurchasedPaidMediaConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.payload.serialize(out);
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotPurchasedPaidMediaConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let payload = <crate::ByteString>::deserialize_depth(input, depth)?;
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, payload, qts })
    }
}
/// `updatePaidReactionPrivacy` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePaidReactionPrivacyConstructor {
    /// Field `private`.
    pub private: crate::generated::types::PaidReactionPrivacy,
}
impl UpdatePaidReactionPrivacyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8b725fce;
}
impl crate::Serialize for UpdatePaidReactionPrivacyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.private.serialize(out);
    }
}
impl crate::Deserialize for UpdatePaidReactionPrivacyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let private = <crate::generated::types::PaidReactionPrivacy>::deserialize_depth(input, depth)?;
        Ok(Self { private })
    }
}
/// `updateSentPhoneCode` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateSentPhoneCodeConstructor {
    /// Field `sent_code`.
    pub sent_code: crate::generated::types::auth::SentCode,
}
impl UpdateSentPhoneCodeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x504aa18f;
}
impl crate::Serialize for UpdateSentPhoneCodeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.sent_code.serialize(out);
    }
}
impl crate::Deserialize for UpdateSentPhoneCodeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let sent_code = <crate::generated::types::auth::SentCode>::deserialize_depth(input, depth)?;
        Ok(Self { sent_code })
    }
}
/// `updateGroupCallChainBlocks` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateGroupCallChainBlocksConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
    /// Field `sub_chain_id`.
    pub sub_chain_id: i32,
    /// Field `blocks`.
    pub blocks: Vec<crate::Bytes>,
    /// Field `next_offset`.
    pub next_offset: i32,
}
impl UpdateGroupCallChainBlocksConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa477288f;
}
impl crate::Serialize for UpdateGroupCallChainBlocksConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.call.serialize(out);
        self.sub_chain_id.serialize(out);
        self.blocks.serialize(out);
        self.next_offset.serialize(out);
    }
}
impl crate::Deserialize for UpdateGroupCallChainBlocksConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let call = <crate::generated::types::InputGroupCall>::deserialize_depth(input, depth)?;
        let sub_chain_id = <i32>::deserialize_depth(input, depth)?;
        let blocks = <Vec<crate::Bytes>>::deserialize_depth(input, depth)?;
        let next_offset = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { call, sub_chain_id, blocks, next_offset })
    }
}
/// `updateReadMonoForumInbox` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadMonoForumInboxConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `saved_peer_id`.
    pub saved_peer_id: crate::generated::types::Peer,
    /// Field `read_max_id`.
    pub read_max_id: i32,
}
impl UpdateReadMonoForumInboxConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x77b0e372;
}
impl crate::Serialize for UpdateReadMonoForumInboxConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
        self.saved_peer_id.serialize(out);
        self.read_max_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateReadMonoForumInboxConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let saved_peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let read_max_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, saved_peer_id, read_max_id })
    }
}
/// `updateReadMonoForumOutbox` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateReadMonoForumOutboxConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `saved_peer_id`.
    pub saved_peer_id: crate::generated::types::Peer,
    /// Field `read_max_id`.
    pub read_max_id: i32,
}
impl UpdateReadMonoForumOutboxConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa4a79376;
}
impl crate::Serialize for UpdateReadMonoForumOutboxConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
        self.saved_peer_id.serialize(out);
        self.read_max_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateReadMonoForumOutboxConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let saved_peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let read_max_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, saved_peer_id, read_max_id })
    }
}
/// `updateMonoForumNoPaidException` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateMonoForumNoPaidExceptionConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `exception`.
    pub exception: bool,
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `saved_peer_id`.
    pub saved_peer_id: crate::generated::types::Peer,
}
impl UpdateMonoForumNoPaidExceptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9f812b08;
}
impl crate::Serialize for UpdateMonoForumNoPaidExceptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.exception { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.channel_id.serialize(out);
        self.saved_peer_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateMonoForumNoPaidExceptionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let exception = flags & (1u32 << 0) != 0;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let saved_peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        Ok(Self { flags, exception, channel_id, saved_peer_id })
    }
}
/// `updateGroupCallMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateGroupCallMessageConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
    /// Field `message`.
    pub message: crate::generated::types::GroupCallMessage,
}
impl UpdateGroupCallMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd8326f0d;
}
impl crate::Serialize for UpdateGroupCallMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.call.serialize(out);
        self.message.serialize(out);
    }
}
impl crate::Deserialize for UpdateGroupCallMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let call = <crate::generated::types::InputGroupCall>::deserialize_depth(input, depth)?;
        let message = <crate::generated::types::GroupCallMessage>::deserialize_depth(input, depth)?;
        Ok(Self { call, message })
    }
}
/// `updateGroupCallEncryptedMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateGroupCallEncryptedMessageConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
    /// Field `from_id`.
    pub from_id: crate::generated::types::Peer,
    /// Field `encrypted_message`.
    pub encrypted_message: crate::Bytes,
}
impl UpdateGroupCallEncryptedMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc957a766;
}
impl crate::Serialize for UpdateGroupCallEncryptedMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.call.serialize(out);
        self.from_id.serialize(out);
        self.encrypted_message.serialize(out);
    }
}
impl crate::Deserialize for UpdateGroupCallEncryptedMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let call = <crate::generated::types::InputGroupCall>::deserialize_depth(input, depth)?;
        let from_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let encrypted_message = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { call, from_id, encrypted_message })
    }
}
/// `updatePinnedForumTopic` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePinnedForumTopicConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `topic_id`.
    pub topic_id: i32,
}
impl UpdatePinnedForumTopicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x683b2c52;
}
impl crate::Serialize for UpdatePinnedForumTopicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.pinned { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.topic_id.serialize(out);
    }
}
impl crate::Deserialize for UpdatePinnedForumTopicConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let pinned = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let topic_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, pinned, peer, topic_id })
    }
}
/// `updatePinnedForumTopics` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePinnedForumTopicsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `order`.
    pub order: Option<Vec<i32>>,
}
impl UpdatePinnedForumTopicsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdef143d0;
}
impl crate::Serialize for UpdatePinnedForumTopicsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.order.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        if let Some(v) = &self.order {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdatePinnedForumTopicsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let order = if flags & (1u32 << 0) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, peer, order })
    }
}
/// `updateDeleteGroupCallMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateDeleteGroupCallMessagesConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
    /// Field `messages`.
    pub messages: Vec<i32>,
}
impl UpdateDeleteGroupCallMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3e85e92c;
}
impl crate::Serialize for UpdateDeleteGroupCallMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.call.serialize(out);
        self.messages.serialize(out);
    }
}
impl crate::Deserialize for UpdateDeleteGroupCallMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let call = <crate::generated::types::InputGroupCall>::deserialize_depth(input, depth)?;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        Ok(Self { call, messages })
    }
}
/// `updateStarGiftAuctionState` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStarGiftAuctionStateConstructor {
    /// Field `gift_id`.
    pub gift_id: i64,
    /// Field `state`.
    pub state: crate::generated::types::StarGiftAuctionState,
}
impl UpdateStarGiftAuctionStateConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x48e246c2;
}
impl crate::Serialize for UpdateStarGiftAuctionStateConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.gift_id.serialize(out);
        self.state.serialize(out);
    }
}
impl crate::Deserialize for UpdateStarGiftAuctionStateConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let gift_id = <i64>::deserialize_depth(input, depth)?;
        let state = <crate::generated::types::StarGiftAuctionState>::deserialize_depth(input, depth)?;
        Ok(Self { gift_id, state })
    }
}
/// `updateStarGiftAuctionUserState` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStarGiftAuctionUserStateConstructor {
    /// Field `gift_id`.
    pub gift_id: i64,
    /// Field `user_state`.
    pub user_state: crate::generated::types::StarGiftAuctionUserState,
}
impl UpdateStarGiftAuctionUserStateConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdc58f31e;
}
impl crate::Serialize for UpdateStarGiftAuctionUserStateConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.gift_id.serialize(out);
        self.user_state.serialize(out);
    }
}
impl crate::Deserialize for UpdateStarGiftAuctionUserStateConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let gift_id = <i64>::deserialize_depth(input, depth)?;
        let user_state = <crate::generated::types::StarGiftAuctionUserState>::deserialize_depth(input, depth)?;
        Ok(Self { gift_id, user_state })
    }
}
/// `updateEmojiGameInfo` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateEmojiGameInfoConstructor {
    /// Field `info`.
    pub info: crate::generated::types::messages::EmojiGameInfo,
}
impl UpdateEmojiGameInfoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfb9c547a;
}
impl crate::Serialize for UpdateEmojiGameInfoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.info.serialize(out);
    }
}
impl crate::Deserialize for UpdateEmojiGameInfoConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let info = <crate::generated::types::messages::EmojiGameInfo>::deserialize_depth(input, depth)?;
        Ok(Self { info })
    }
}
/// `updateStarGiftCraftFail` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStarGiftCraftFailConstructor {
}
impl UpdateStarGiftCraftFailConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xac072444;
}
impl crate::Serialize for UpdateStarGiftCraftFailConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateStarGiftCraftFailConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateChatParticipantRank` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateChatParticipantRankConstructor {
    /// Field `chat_id`.
    pub chat_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `rank`.
    pub rank: crate::ByteString,
    /// Field `version`.
    pub version: i32,
}
impl UpdateChatParticipantRankConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbd8367b9;
}
impl crate::Serialize for UpdateChatParticipantRankConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat_id.serialize(out);
        self.user_id.serialize(out);
        self.rank.serialize(out);
        self.version.serialize(out);
    }
}
impl crate::Deserialize for UpdateChatParticipantRankConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chat_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let rank = <crate::ByteString>::deserialize_depth(input, depth)?;
        let version = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { chat_id, user_id, rank, version })
    }
}
/// `updateManagedBot` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateManagedBotConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateManagedBotConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4880ed9a;
}
impl crate::Serialize for UpdateManagedBotConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.bot_id.serialize(out);
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateManagedBotConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let bot_id = <i64>::deserialize_depth(input, depth)?;
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, bot_id, qts })
    }
}
/// `updateBotGuestChatQuery` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBotGuestChatQueryConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `reference_messages`.
    pub reference_messages: Option<Vec<crate::generated::types::Message>>,
    /// Field `qts`.
    pub qts: i32,
}
impl UpdateBotGuestChatQueryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcdd4093d;
}
impl crate::Serialize for UpdateBotGuestChatQueryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.reference_messages.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.query_id.serialize(out);
        self.message.serialize(out);
        if let Some(v) = &self.reference_messages {
            v.serialize(out);
        }
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateBotGuestChatQueryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let reference_messages = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::Message>>::deserialize_depth(input, depth)?) } else { None };
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, query_id, message, reference_messages, qts })
    }
}
/// `updateAiComposeTones` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateAiComposeTonesConstructor {
}
impl UpdateAiComposeTonesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8c0f91fb;
}
impl crate::Serialize for UpdateAiComposeTonesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdateAiComposeTonesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updatesTooLong` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatesTooLongConstructor {
}
impl UpdatesTooLongConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe317af7e;
}
impl crate::Serialize for UpdatesTooLongConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UpdatesTooLongConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `updateShortMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateShortMessageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `out`.
    pub out: bool,
    /// Field `mentioned`.
    pub mentioned: bool,
    /// Field `media_unread`.
    pub media_unread: bool,
    /// Field `silent`.
    pub silent: bool,
    /// Field `id`.
    pub id: i32,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `fwd_from`.
    pub fwd_from: Option<crate::generated::types::MessageFwdHeader>,
    /// Field `via_bot_id`.
    pub via_bot_id: Option<i64>,
    /// Field `reply_to`.
    pub reply_to: Option<crate::generated::types::MessageReplyHeader>,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `ttl_period`.
    pub ttl_period: Option<i32>,
}
impl UpdateShortMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x313bc7f8;
}
impl crate::Serialize for UpdateShortMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x020028be) | if self.out { 1u32 << 1 } else { 0 } | if self.mentioned { 1u32 << 4 } else { 0 } | if self.media_unread { 1u32 << 5 } else { 0 } | if self.silent { 1u32 << 13 } else { 0 } | if self.fwd_from.is_some() { 1u32 << 2 } else { 0 } | if self.via_bot_id.is_some() { 1u32 << 11 } else { 0 } | if self.reply_to.is_some() { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 7 } else { 0 } | if self.ttl_period.is_some() { 1u32 << 25 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.user_id.serialize(out);
        self.message.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.fwd_from {
            v.serialize(out);
        }
        if let Some(v) = &self.via_bot_id {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_to {
            v.serialize(out);
        }
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        if let Some(v) = &self.ttl_period {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateShortMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let out = flags & (1u32 << 1) != 0;
        let mentioned = flags & (1u32 << 4) != 0;
        let media_unread = flags & (1u32 << 5) != 0;
        let silent = flags & (1u32 << 13) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let fwd_from = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::MessageFwdHeader>::deserialize_depth(input, depth)?) } else { None };
        let via_bot_id = if flags & (1u32 << 11) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let reply_to = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::MessageReplyHeader>::deserialize_depth(input, depth)?) } else { None };
        let entities = if flags & (1u32 << 7) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let ttl_period = if flags & (1u32 << 25) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, out, mentioned, media_unread, silent, id, user_id, message, pts, pts_count, date, fwd_from, via_bot_id, reply_to, entities, ttl_period })
    }
}
/// `updateShortChatMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateShortChatMessageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `out`.
    pub out: bool,
    /// Field `mentioned`.
    pub mentioned: bool,
    /// Field `media_unread`.
    pub media_unread: bool,
    /// Field `silent`.
    pub silent: bool,
    /// Field `id`.
    pub id: i32,
    /// Field `from_id`.
    pub from_id: i64,
    /// Field `chat_id`.
    pub chat_id: i64,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `fwd_from`.
    pub fwd_from: Option<crate::generated::types::MessageFwdHeader>,
    /// Field `via_bot_id`.
    pub via_bot_id: Option<i64>,
    /// Field `reply_to`.
    pub reply_to: Option<crate::generated::types::MessageReplyHeader>,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `ttl_period`.
    pub ttl_period: Option<i32>,
}
impl UpdateShortChatMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4d6deea5;
}
impl crate::Serialize for UpdateShortChatMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x020028be) | if self.out { 1u32 << 1 } else { 0 } | if self.mentioned { 1u32 << 4 } else { 0 } | if self.media_unread { 1u32 << 5 } else { 0 } | if self.silent { 1u32 << 13 } else { 0 } | if self.fwd_from.is_some() { 1u32 << 2 } else { 0 } | if self.via_bot_id.is_some() { 1u32 << 11 } else { 0 } | if self.reply_to.is_some() { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 7 } else { 0 } | if self.ttl_period.is_some() { 1u32 << 25 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.from_id.serialize(out);
        self.chat_id.serialize(out);
        self.message.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.fwd_from {
            v.serialize(out);
        }
        if let Some(v) = &self.via_bot_id {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_to {
            v.serialize(out);
        }
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        if let Some(v) = &self.ttl_period {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateShortChatMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let out = flags & (1u32 << 1) != 0;
        let mentioned = flags & (1u32 << 4) != 0;
        let media_unread = flags & (1u32 << 5) != 0;
        let silent = flags & (1u32 << 13) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let from_id = <i64>::deserialize_depth(input, depth)?;
        let chat_id = <i64>::deserialize_depth(input, depth)?;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let fwd_from = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::MessageFwdHeader>::deserialize_depth(input, depth)?) } else { None };
        let via_bot_id = if flags & (1u32 << 11) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let reply_to = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::MessageReplyHeader>::deserialize_depth(input, depth)?) } else { None };
        let entities = if flags & (1u32 << 7) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let ttl_period = if flags & (1u32 << 25) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, out, mentioned, media_unread, silent, id, from_id, chat_id, message, pts, pts_count, date, fwd_from, via_bot_id, reply_to, entities, ttl_period })
    }
}
/// `updateShort` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateShortConstructor {
    /// Field `update`.
    pub update: crate::generated::types::Update,
    /// Field `date`.
    pub date: i32,
}
impl UpdateShortConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x78d4dec1;
}
impl crate::Serialize for UpdateShortConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.update.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for UpdateShortConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let update = <crate::generated::types::Update>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { update, date })
    }
}
/// `updatesCombined` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatesCombinedConstructor {
    /// Field `updates`.
    pub updates: Vec<crate::generated::types::Update>,
    /// Field `users`.
    pub users: Vec<crate::generated::types::User>,
    /// Field `chats`.
    pub chats: Vec<crate::generated::types::Chat>,
    /// Field `date`.
    pub date: i32,
    /// Field `seq_start`.
    pub seq_start: i32,
    /// Field `seq`.
    pub seq: i32,
}
impl UpdatesCombinedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x725b04c3;
}
impl crate::Serialize for UpdatesCombinedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.updates.serialize(out);
        self.users.serialize(out);
        self.chats.serialize(out);
        self.date.serialize(out);
        self.seq_start.serialize(out);
        self.seq.serialize(out);
    }
}
impl crate::Deserialize for UpdatesCombinedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let updates = <Vec<crate::generated::types::Update>>::deserialize_depth(input, depth)?;
        let users = <Vec<crate::generated::types::User>>::deserialize_depth(input, depth)?;
        let chats = <Vec<crate::generated::types::Chat>>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let seq_start = <i32>::deserialize_depth(input, depth)?;
        let seq = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { updates, users, chats, date, seq_start, seq })
    }
}
/// `updates` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatesConstructor {
    /// Field `updates`.
    pub updates: Vec<crate::generated::types::Update>,
    /// Field `users`.
    pub users: Vec<crate::generated::types::User>,
    /// Field `chats`.
    pub chats: Vec<crate::generated::types::Chat>,
    /// Field `date`.
    pub date: i32,
    /// Field `seq`.
    pub seq: i32,
}
impl UpdatesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x74ae4240;
}
impl crate::Serialize for UpdatesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.updates.serialize(out);
        self.users.serialize(out);
        self.chats.serialize(out);
        self.date.serialize(out);
        self.seq.serialize(out);
    }
}
impl crate::Deserialize for UpdatesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let updates = <Vec<crate::generated::types::Update>>::deserialize_depth(input, depth)?;
        let users = <Vec<crate::generated::types::User>>::deserialize_depth(input, depth)?;
        let chats = <Vec<crate::generated::types::Chat>>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let seq = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { updates, users, chats, date, seq })
    }
}
/// `updateShortSentMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateShortSentMessageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `out`.
    pub out: bool,
    /// Field `id`.
    pub id: i32,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `media`.
    pub media: Option<crate::generated::types::MessageMedia>,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `ttl_period`.
    pub ttl_period: Option<i32>,
}
impl UpdateShortSentMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9015e101;
}
impl crate::Serialize for UpdateShortSentMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x02000282) | if self.out { 1u32 << 1 } else { 0 } | if self.media.is_some() { 1u32 << 9 } else { 0 } | if self.entities.is_some() { 1u32 << 7 } else { 0 } | if self.ttl_period.is_some() { 1u32 << 25 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.media {
            v.serialize(out);
        }
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        if let Some(v) = &self.ttl_period {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateShortSentMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let out = flags & (1u32 << 1) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let media = if flags & (1u32 << 9) != 0 { Some(<crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?) } else { None };
        let entities = if flags & (1u32 << 7) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let ttl_period = if flags & (1u32 << 25) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, out, id, pts, pts_count, date, media, entities, ttl_period })
    }
}
/// `dcOption` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DcOptionConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `ipv6`.
    pub ipv6: bool,
    /// Field `media_only`.
    pub media_only: bool,
    /// Field `tcpo_only`.
    pub tcpo_only: bool,
    /// Field `cdn`.
    pub cdn: bool,
    /// Field `static`.
    pub static_: bool,
    /// Field `this_port_only`.
    pub this_port_only: bool,
    /// Field `id`.
    pub id: i32,
    /// Field `ip_address`.
    pub ip_address: crate::ByteString,
    /// Field `port`.
    pub port: i32,
    /// Field `secret`.
    pub secret: Option<crate::Bytes>,
}
impl DcOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x18b7a10d;
}
impl crate::Serialize for DcOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000043f) | if self.ipv6 { 1u32 << 0 } else { 0 } | if self.media_only { 1u32 << 1 } else { 0 } | if self.tcpo_only { 1u32 << 2 } else { 0 } | if self.cdn { 1u32 << 3 } else { 0 } | if self.static_ { 1u32 << 4 } else { 0 } | if self.this_port_only { 1u32 << 5 } else { 0 } | if self.secret.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.ip_address.serialize(out);
        self.port.serialize(out);
        if let Some(v) = &self.secret {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for DcOptionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let ipv6 = flags & (1u32 << 0) != 0;
        let media_only = flags & (1u32 << 1) != 0;
        let tcpo_only = flags & (1u32 << 2) != 0;
        let cdn = flags & (1u32 << 3) != 0;
        let static_ = flags & (1u32 << 4) != 0;
        let this_port_only = flags & (1u32 << 5) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let ip_address = <crate::ByteString>::deserialize_depth(input, depth)?;
        let port = <i32>::deserialize_depth(input, depth)?;
        let secret = if flags & (1u32 << 10) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, ipv6, media_only, tcpo_only, cdn, static_, this_port_only, id, ip_address, port, secret })
    }
}
/// `config` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ConfigConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `default_p2p_contacts`.
    pub default_p2p_contacts: bool,
    /// Field `preload_featured_stickers`.
    pub preload_featured_stickers: bool,
    /// Field `revoke_pm_inbox`.
    pub revoke_pm_inbox: bool,
    /// Field `blocked_mode`.
    pub blocked_mode: bool,
    /// Field `force_try_ipv6`.
    pub force_try_ipv6: bool,
    /// Field `date`.
    pub date: i32,
    /// Field `expires`.
    pub expires: i32,
    /// Field `test_mode`.
    pub test_mode: crate::generated::types::Bool,
    /// Field `this_dc`.
    pub this_dc: i32,
    /// Field `dc_options`.
    pub dc_options: Vec<crate::generated::types::DcOption>,
    /// Field `dc_txt_domain_name`.
    pub dc_txt_domain_name: crate::ByteString,
    /// Field `chat_size_max`.
    pub chat_size_max: i32,
    /// Field `megagroup_size_max`.
    pub megagroup_size_max: i32,
    /// Field `forwarded_count_max`.
    pub forwarded_count_max: i32,
    /// Field `online_update_period_ms`.
    pub online_update_period_ms: i32,
    /// Field `offline_blur_timeout_ms`.
    pub offline_blur_timeout_ms: i32,
    /// Field `offline_idle_timeout_ms`.
    pub offline_idle_timeout_ms: i32,
    /// Field `online_cloud_timeout_ms`.
    pub online_cloud_timeout_ms: i32,
    /// Field `notify_cloud_delay_ms`.
    pub notify_cloud_delay_ms: i32,
    /// Field `notify_default_delay_ms`.
    pub notify_default_delay_ms: i32,
    /// Field `push_chat_period_ms`.
    pub push_chat_period_ms: i32,
    /// Field `push_chat_limit`.
    pub push_chat_limit: i32,
    /// Field `edit_time_limit`.
    pub edit_time_limit: i32,
    /// Field `revoke_time_limit`.
    pub revoke_time_limit: i32,
    /// Field `revoke_pm_time_limit`.
    pub revoke_pm_time_limit: i32,
    /// Field `rating_e_decay`.
    pub rating_e_decay: i32,
    /// Field `stickers_recent_limit`.
    pub stickers_recent_limit: i32,
    /// Field `channels_read_media_period`.
    pub channels_read_media_period: i32,
    /// Field `tmp_sessions`.
    pub tmp_sessions: Option<i32>,
    /// Field `call_receive_timeout_ms`.
    pub call_receive_timeout_ms: i32,
    /// Field `call_ring_timeout_ms`.
    pub call_ring_timeout_ms: i32,
    /// Field `call_connect_timeout_ms`.
    pub call_connect_timeout_ms: i32,
    /// Field `call_packet_timeout_ms`.
    pub call_packet_timeout_ms: i32,
    /// Field `me_url_prefix`.
    pub me_url_prefix: crate::ByteString,
    /// Field `autoupdate_url_prefix`.
    pub autoupdate_url_prefix: Option<crate::ByteString>,
    /// Field `gif_search_username`.
    pub gif_search_username: Option<crate::ByteString>,
    /// Field `venue_search_username`.
    pub venue_search_username: Option<crate::ByteString>,
    /// Field `img_search_username`.
    pub img_search_username: Option<crate::ByteString>,
    /// Field `static_maps_provider`.
    pub static_maps_provider: Option<crate::ByteString>,
    /// Field `caption_length_max`.
    pub caption_length_max: i32,
    /// Field `message_length_max`.
    pub message_length_max: i32,
    /// Field `webfile_dc_id`.
    pub webfile_dc_id: i32,
    /// Field `suggested_lang_code`.
    pub suggested_lang_code: Option<crate::ByteString>,
    /// Field `lang_pack_version`.
    pub lang_pack_version: Option<i32>,
    /// Field `base_lang_pack_version`.
    pub base_lang_pack_version: Option<i32>,
    /// Field `reactions_default`.
    pub reactions_default: Option<crate::generated::types::Reaction>,
    /// Field `autologin_token`.
    pub autologin_token: Option<crate::ByteString>,
}
impl ConfigConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcc1a241e;
}
impl crate::Serialize for ConfigConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0001dfdd) | if self.default_p2p_contacts { 1u32 << 3 } else { 0 } | if self.preload_featured_stickers { 1u32 << 4 } else { 0 } | if self.revoke_pm_inbox { 1u32 << 6 } else { 0 } | if self.blocked_mode { 1u32 << 8 } else { 0 } | if self.force_try_ipv6 { 1u32 << 14 } else { 0 } | if self.tmp_sessions.is_some() { 1u32 << 0 } else { 0 } | if self.autoupdate_url_prefix.is_some() { 1u32 << 7 } else { 0 } | if self.gif_search_username.is_some() { 1u32 << 9 } else { 0 } | if self.venue_search_username.is_some() { 1u32 << 10 } else { 0 } | if self.img_search_username.is_some() { 1u32 << 11 } else { 0 } | if self.static_maps_provider.is_some() { 1u32 << 12 } else { 0 } | if self.suggested_lang_code.is_some() { 1u32 << 2 } else { 0 } | if self.lang_pack_version.is_some() { 1u32 << 2 } else { 0 } | if self.base_lang_pack_version.is_some() { 1u32 << 2 } else { 0 } | if self.reactions_default.is_some() { 1u32 << 15 } else { 0 } | if self.autologin_token.is_some() { 1u32 << 16 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.date.serialize(out);
        self.expires.serialize(out);
        self.test_mode.serialize(out);
        self.this_dc.serialize(out);
        self.dc_options.serialize(out);
        self.dc_txt_domain_name.serialize(out);
        self.chat_size_max.serialize(out);
        self.megagroup_size_max.serialize(out);
        self.forwarded_count_max.serialize(out);
        self.online_update_period_ms.serialize(out);
        self.offline_blur_timeout_ms.serialize(out);
        self.offline_idle_timeout_ms.serialize(out);
        self.online_cloud_timeout_ms.serialize(out);
        self.notify_cloud_delay_ms.serialize(out);
        self.notify_default_delay_ms.serialize(out);
        self.push_chat_period_ms.serialize(out);
        self.push_chat_limit.serialize(out);
        self.edit_time_limit.serialize(out);
        self.revoke_time_limit.serialize(out);
        self.revoke_pm_time_limit.serialize(out);
        self.rating_e_decay.serialize(out);
        self.stickers_recent_limit.serialize(out);
        self.channels_read_media_period.serialize(out);
        if let Some(v) = &self.tmp_sessions {
            v.serialize(out);
        }
        self.call_receive_timeout_ms.serialize(out);
        self.call_ring_timeout_ms.serialize(out);
        self.call_connect_timeout_ms.serialize(out);
        self.call_packet_timeout_ms.serialize(out);
        self.me_url_prefix.serialize(out);
        if let Some(v) = &self.autoupdate_url_prefix {
            v.serialize(out);
        }
        if let Some(v) = &self.gif_search_username {
            v.serialize(out);
        }
        if let Some(v) = &self.venue_search_username {
            v.serialize(out);
        }
        if let Some(v) = &self.img_search_username {
            v.serialize(out);
        }
        if let Some(v) = &self.static_maps_provider {
            v.serialize(out);
        }
        self.caption_length_max.serialize(out);
        self.message_length_max.serialize(out);
        self.webfile_dc_id.serialize(out);
        if let Some(v) = &self.suggested_lang_code {
            v.serialize(out);
        }
        if let Some(v) = &self.lang_pack_version {
            v.serialize(out);
        }
        if let Some(v) = &self.base_lang_pack_version {
            v.serialize(out);
        }
        if let Some(v) = &self.reactions_default {
            v.serialize(out);
        }
        if let Some(v) = &self.autologin_token {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ConfigConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let default_p2p_contacts = flags & (1u32 << 3) != 0;
        let preload_featured_stickers = flags & (1u32 << 4) != 0;
        let revoke_pm_inbox = flags & (1u32 << 6) != 0;
        let blocked_mode = flags & (1u32 << 8) != 0;
        let force_try_ipv6 = flags & (1u32 << 14) != 0;
        let date = <i32>::deserialize_depth(input, depth)?;
        let expires = <i32>::deserialize_depth(input, depth)?;
        let test_mode = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        let this_dc = <i32>::deserialize_depth(input, depth)?;
        let dc_options = <Vec<crate::generated::types::DcOption>>::deserialize_depth(input, depth)?;
        let dc_txt_domain_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let chat_size_max = <i32>::deserialize_depth(input, depth)?;
        let megagroup_size_max = <i32>::deserialize_depth(input, depth)?;
        let forwarded_count_max = <i32>::deserialize_depth(input, depth)?;
        let online_update_period_ms = <i32>::deserialize_depth(input, depth)?;
        let offline_blur_timeout_ms = <i32>::deserialize_depth(input, depth)?;
        let offline_idle_timeout_ms = <i32>::deserialize_depth(input, depth)?;
        let online_cloud_timeout_ms = <i32>::deserialize_depth(input, depth)?;
        let notify_cloud_delay_ms = <i32>::deserialize_depth(input, depth)?;
        let notify_default_delay_ms = <i32>::deserialize_depth(input, depth)?;
        let push_chat_period_ms = <i32>::deserialize_depth(input, depth)?;
        let push_chat_limit = <i32>::deserialize_depth(input, depth)?;
        let edit_time_limit = <i32>::deserialize_depth(input, depth)?;
        let revoke_time_limit = <i32>::deserialize_depth(input, depth)?;
        let revoke_pm_time_limit = <i32>::deserialize_depth(input, depth)?;
        let rating_e_decay = <i32>::deserialize_depth(input, depth)?;
        let stickers_recent_limit = <i32>::deserialize_depth(input, depth)?;
        let channels_read_media_period = <i32>::deserialize_depth(input, depth)?;
        let tmp_sessions = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let call_receive_timeout_ms = <i32>::deserialize_depth(input, depth)?;
        let call_ring_timeout_ms = <i32>::deserialize_depth(input, depth)?;
        let call_connect_timeout_ms = <i32>::deserialize_depth(input, depth)?;
        let call_packet_timeout_ms = <i32>::deserialize_depth(input, depth)?;
        let me_url_prefix = <crate::ByteString>::deserialize_depth(input, depth)?;
        let autoupdate_url_prefix = if flags & (1u32 << 7) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let gif_search_username = if flags & (1u32 << 9) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let venue_search_username = if flags & (1u32 << 10) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let img_search_username = if flags & (1u32 << 11) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let static_maps_provider = if flags & (1u32 << 12) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let caption_length_max = <i32>::deserialize_depth(input, depth)?;
        let message_length_max = <i32>::deserialize_depth(input, depth)?;
        let webfile_dc_id = <i32>::deserialize_depth(input, depth)?;
        let suggested_lang_code = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let lang_pack_version = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let base_lang_pack_version = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reactions_default = if flags & (1u32 << 15) != 0 { Some(<crate::generated::types::Reaction>::deserialize_depth(input, depth)?) } else { None };
        let autologin_token = if flags & (1u32 << 16) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, default_p2p_contacts, preload_featured_stickers, revoke_pm_inbox, blocked_mode, force_try_ipv6, date, expires, test_mode, this_dc, dc_options, dc_txt_domain_name, chat_size_max, megagroup_size_max, forwarded_count_max, online_update_period_ms, offline_blur_timeout_ms, offline_idle_timeout_ms, online_cloud_timeout_ms, notify_cloud_delay_ms, notify_default_delay_ms, push_chat_period_ms, push_chat_limit, edit_time_limit, revoke_time_limit, revoke_pm_time_limit, rating_e_decay, stickers_recent_limit, channels_read_media_period, tmp_sessions, call_receive_timeout_ms, call_ring_timeout_ms, call_connect_timeout_ms, call_packet_timeout_ms, me_url_prefix, autoupdate_url_prefix, gif_search_username, venue_search_username, img_search_username, static_maps_provider, caption_length_max, message_length_max, webfile_dc_id, suggested_lang_code, lang_pack_version, base_lang_pack_version, reactions_default, autologin_token })
    }
}
/// `nearestDc` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct NearestDcConstructor {
    /// Field `country`.
    pub country: crate::ByteString,
    /// Field `this_dc`.
    pub this_dc: i32,
    /// Field `nearest_dc`.
    pub nearest_dc: i32,
}
impl NearestDcConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8e1a1775;
}
impl crate::Serialize for NearestDcConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.country.serialize(out);
        self.this_dc.serialize(out);
        self.nearest_dc.serialize(out);
    }
}
impl crate::Deserialize for NearestDcConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let country = <crate::ByteString>::deserialize_depth(input, depth)?;
        let this_dc = <i32>::deserialize_depth(input, depth)?;
        let nearest_dc = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { country, this_dc, nearest_dc })
    }
}
/// `encryptedChatEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EncryptedChatEmptyConstructor {
    /// Field `id`.
    pub id: i32,
}
impl EncryptedChatEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xab7ec0a0;
}
impl crate::Serialize for EncryptedChatEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
    }
}
impl crate::Deserialize for EncryptedChatEmptyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { id })
    }
}
/// `encryptedChatWaiting` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EncryptedChatWaitingConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `admin_id`.
    pub admin_id: i64,
    /// Field `participant_id`.
    pub participant_id: i64,
}
impl EncryptedChatWaitingConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x66b25953;
}
impl crate::Serialize for EncryptedChatWaitingConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.date.serialize(out);
        self.admin_id.serialize(out);
        self.participant_id.serialize(out);
    }
}
impl crate::Deserialize for EncryptedChatWaitingConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i32>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let participant_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { id, access_hash, date, admin_id, participant_id })
    }
}
/// `encryptedChatRequested` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EncryptedChatRequestedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `folder_id`.
    pub folder_id: Option<i32>,
    /// Field `id`.
    pub id: i32,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `admin_id`.
    pub admin_id: i64,
    /// Field `participant_id`.
    pub participant_id: i64,
    /// Field `g_a`.
    pub g_a: crate::Bytes,
}
impl EncryptedChatRequestedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x48f1d94c;
}
impl crate::Serialize for EncryptedChatRequestedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.folder_id.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.folder_id {
            v.serialize(out);
        }
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.date.serialize(out);
        self.admin_id.serialize(out);
        self.participant_id.serialize(out);
        self.g_a.serialize(out);
    }
}
impl crate::Deserialize for EncryptedChatRequestedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let folder_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let id = <i32>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let participant_id = <i64>::deserialize_depth(input, depth)?;
        let g_a = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { flags, folder_id, id, access_hash, date, admin_id, participant_id, g_a })
    }
}
/// `encryptedChat` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EncryptedChatConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `admin_id`.
    pub admin_id: i64,
    /// Field `participant_id`.
    pub participant_id: i64,
    /// Field `g_a_or_b`.
    pub g_a_or_b: crate::Bytes,
    /// Field `key_fingerprint`.
    pub key_fingerprint: i64,
}
impl EncryptedChatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x61f0d4c7;
}
impl crate::Serialize for EncryptedChatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.date.serialize(out);
        self.admin_id.serialize(out);
        self.participant_id.serialize(out);
        self.g_a_or_b.serialize(out);
        self.key_fingerprint.serialize(out);
    }
}
impl crate::Deserialize for EncryptedChatConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i32>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let participant_id = <i64>::deserialize_depth(input, depth)?;
        let g_a_or_b = <crate::Bytes>::deserialize_depth(input, depth)?;
        let key_fingerprint = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { id, access_hash, date, admin_id, participant_id, g_a_or_b, key_fingerprint })
    }
}
/// `encryptedChatDiscarded` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EncryptedChatDiscardedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `history_deleted`.
    pub history_deleted: bool,
    /// Field `id`.
    pub id: i32,
}
impl EncryptedChatDiscardedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1e1c7c45;
}
impl crate::Serialize for EncryptedChatDiscardedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.history_deleted { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
    }
}
impl crate::Deserialize for EncryptedChatDiscardedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let history_deleted = flags & (1u32 << 0) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, history_deleted, id })
    }
}
/// `inputEncryptedChat` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputEncryptedChatConstructor {
    /// Field `chat_id`.
    pub chat_id: i32,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl InputEncryptedChatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf141b5e1;
}
impl crate::Serialize for InputEncryptedChatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat_id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputEncryptedChatConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chat_id = <i32>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { chat_id, access_hash })
    }
}
/// `encryptedFileEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EncryptedFileEmptyConstructor {
}
impl EncryptedFileEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc21f497e;
}
impl crate::Serialize for EncryptedFileEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for EncryptedFileEmptyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `encryptedFile` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EncryptedFileConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `size`.
    pub size: i64,
    /// Field `dc_id`.
    pub dc_id: i32,
    /// Field `key_fingerprint`.
    pub key_fingerprint: i32,
}
impl EncryptedFileConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa8008cd8;
}
impl crate::Serialize for EncryptedFileConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.size.serialize(out);
        self.dc_id.serialize(out);
        self.key_fingerprint.serialize(out);
    }
}
impl crate::Deserialize for EncryptedFileConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let size = <i64>::deserialize_depth(input, depth)?;
        let dc_id = <i32>::deserialize_depth(input, depth)?;
        let key_fingerprint = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { id, access_hash, size, dc_id, key_fingerprint })
    }
}
/// `inputEncryptedFileEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputEncryptedFileEmptyConstructor {
}
impl InputEncryptedFileEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1837c364;
}
impl crate::Serialize for InputEncryptedFileEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputEncryptedFileEmptyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputEncryptedFileUploaded` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputEncryptedFileUploadedConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `parts`.
    pub parts: i32,
    /// Field `md5_checksum`.
    pub md5_checksum: crate::ByteString,
    /// Field `key_fingerprint`.
    pub key_fingerprint: i32,
}
impl InputEncryptedFileUploadedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x64bd0306;
}
impl crate::Serialize for InputEncryptedFileUploadedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.parts.serialize(out);
        self.md5_checksum.serialize(out);
        self.key_fingerprint.serialize(out);
    }
}
impl crate::Deserialize for InputEncryptedFileUploadedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i64>::deserialize_depth(input, depth)?;
        let parts = <i32>::deserialize_depth(input, depth)?;
        let md5_checksum = <crate::ByteString>::deserialize_depth(input, depth)?;
        let key_fingerprint = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { id, parts, md5_checksum, key_fingerprint })
    }
}
/// `inputEncryptedFile` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputEncryptedFileConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl InputEncryptedFileConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5a17b5e5;
}
impl crate::Serialize for InputEncryptedFileConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputEncryptedFileConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { id, access_hash })
    }
}
/// `inputEncryptedFileBigUploaded` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputEncryptedFileBigUploadedConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `parts`.
    pub parts: i32,
    /// Field `key_fingerprint`.
    pub key_fingerprint: i32,
}
impl InputEncryptedFileBigUploadedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2dc173c8;
}
impl crate::Serialize for InputEncryptedFileBigUploadedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.parts.serialize(out);
        self.key_fingerprint.serialize(out);
    }
}
impl crate::Deserialize for InputEncryptedFileBigUploadedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i64>::deserialize_depth(input, depth)?;
        let parts = <i32>::deserialize_depth(input, depth)?;
        let key_fingerprint = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { id, parts, key_fingerprint })
    }
}
/// `encryptedMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EncryptedMessageConstructor {
    /// Field `random_id`.
    pub random_id: i64,
    /// Field `chat_id`.
    pub chat_id: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `bytes`.
    pub bytes: crate::Bytes,
    /// Field `file`.
    pub file: crate::generated::types::EncryptedFile,
}
impl EncryptedMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xed18c118;
}
impl crate::Serialize for EncryptedMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.random_id.serialize(out);
        self.chat_id.serialize(out);
        self.date.serialize(out);
        self.bytes.serialize(out);
        self.file.serialize(out);
    }
}
impl crate::Deserialize for EncryptedMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let random_id = <i64>::deserialize_depth(input, depth)?;
        let chat_id = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let bytes = <crate::Bytes>::deserialize_depth(input, depth)?;
        let file = <crate::generated::types::EncryptedFile>::deserialize_depth(input, depth)?;
        Ok(Self { random_id, chat_id, date, bytes, file })
    }
}
/// `encryptedMessageService` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EncryptedMessageServiceConstructor {
    /// Field `random_id`.
    pub random_id: i64,
    /// Field `chat_id`.
    pub chat_id: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `bytes`.
    pub bytes: crate::Bytes,
}
impl EncryptedMessageServiceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x23734b06;
}
impl crate::Serialize for EncryptedMessageServiceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.random_id.serialize(out);
        self.chat_id.serialize(out);
        self.date.serialize(out);
        self.bytes.serialize(out);
    }
}
impl crate::Deserialize for EncryptedMessageServiceConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let random_id = <i64>::deserialize_depth(input, depth)?;
        let chat_id = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let bytes = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { random_id, chat_id, date, bytes })
    }
}
/// `inputDocumentEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputDocumentEmptyConstructor {
}
impl InputDocumentEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x72f0eaae;
}
impl crate::Serialize for InputDocumentEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputDocumentEmptyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputDocument` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputDocumentConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `file_reference`.
    pub file_reference: crate::Bytes,
}
impl InputDocumentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1abfb575;
}
impl crate::Serialize for InputDocumentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.file_reference.serialize(out);
    }
}
impl crate::Deserialize for InputDocumentConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let file_reference = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { id, access_hash, file_reference })
    }
}
/// `documentEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentEmptyConstructor {
    /// Field `id`.
    pub id: i64,
}
impl DocumentEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x36f8c871;
}
impl crate::Serialize for DocumentEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
    }
}
impl crate::Deserialize for DocumentEmptyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { id })
    }
}
/// `document` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `file_reference`.
    pub file_reference: crate::Bytes,
    /// Field `date`.
    pub date: i32,
    /// Field `mime_type`.
    pub mime_type: crate::ByteString,
    /// Field `size`.
    pub size: i64,
    /// Field `thumbs`.
    pub thumbs: Option<Vec<crate::generated::types::PhotoSize>>,
    /// Field `video_thumbs`.
    pub video_thumbs: Option<Vec<crate::generated::types::VideoSize>>,
    /// Field `dc_id`.
    pub dc_id: i32,
    /// Field `attributes`.
    pub attributes: Vec<crate::generated::types::DocumentAttribute>,
}
impl DocumentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8fd4c4d8;
}
impl crate::Serialize for DocumentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.thumbs.is_some() { 1u32 << 0 } else { 0 } | if self.video_thumbs.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.file_reference.serialize(out);
        self.date.serialize(out);
        self.mime_type.serialize(out);
        self.size.serialize(out);
        if let Some(v) = &self.thumbs {
            v.serialize(out);
        }
        if let Some(v) = &self.video_thumbs {
            v.serialize(out);
        }
        self.dc_id.serialize(out);
        self.attributes.serialize(out);
    }
}
impl crate::Deserialize for DocumentConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let file_reference = <crate::Bytes>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let mime_type = <crate::ByteString>::deserialize_depth(input, depth)?;
        let size = <i64>::deserialize_depth(input, depth)?;
        let thumbs = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::PhotoSize>>::deserialize_depth(input, depth)?) } else { None };
        let video_thumbs = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::VideoSize>>::deserialize_depth(input, depth)?) } else { None };
        let dc_id = <i32>::deserialize_depth(input, depth)?;
        let attributes = <Vec<crate::generated::types::DocumentAttribute>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, id, access_hash, file_reference, date, mime_type, size, thumbs, video_thumbs, dc_id, attributes })
    }
}
/// `notifyPeer` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct NotifyPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
}
impl NotifyPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9fd40bd8;
}
impl crate::Serialize for NotifyPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
    }
}
impl crate::Deserialize for NotifyPeerConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        Ok(Self { peer })
    }
}
/// `notifyUsers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct NotifyUsersConstructor {
}
impl NotifyUsersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb4c83b4c;
}
impl crate::Serialize for NotifyUsersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for NotifyUsersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `notifyChats` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct NotifyChatsConstructor {
}
impl NotifyChatsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc007cec3;
}
impl crate::Serialize for NotifyChatsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for NotifyChatsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `notifyBroadcasts` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct NotifyBroadcastsConstructor {
}
impl NotifyBroadcastsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd612e8ef;
}
impl crate::Serialize for NotifyBroadcastsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for NotifyBroadcastsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `notifyForumTopic` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct NotifyForumTopicConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `top_msg_id`.
    pub top_msg_id: i32,
}
impl NotifyForumTopicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x226e6308;
}
impl crate::Serialize for NotifyForumTopicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.top_msg_id.serialize(out);
    }
}
impl crate::Deserialize for NotifyForumTopicConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let top_msg_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, top_msg_id })
    }
}
/// `sendMessageTypingAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageTypingActionConstructor {
}
impl SendMessageTypingActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x16bf744e;
}
impl crate::Serialize for SendMessageTypingActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SendMessageTypingActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `sendMessageCancelAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageCancelActionConstructor {
}
impl SendMessageCancelActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfd5ec8f5;
}
impl crate::Serialize for SendMessageCancelActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SendMessageCancelActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `sendMessageRecordVideoAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageRecordVideoActionConstructor {
}
impl SendMessageRecordVideoActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa187d66f;
}
impl crate::Serialize for SendMessageRecordVideoActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SendMessageRecordVideoActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `sendMessageUploadVideoAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageUploadVideoActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl SendMessageUploadVideoActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe9763aec;
}
impl crate::Serialize for SendMessageUploadVideoActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.progress.serialize(out);
    }
}
impl crate::Deserialize for SendMessageUploadVideoActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let progress = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { progress })
    }
}
/// `sendMessageRecordAudioAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageRecordAudioActionConstructor {
}
impl SendMessageRecordAudioActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd52f73f7;
}
impl crate::Serialize for SendMessageRecordAudioActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SendMessageRecordAudioActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `sendMessageUploadAudioAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageUploadAudioActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl SendMessageUploadAudioActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf351d7ab;
}
impl crate::Serialize for SendMessageUploadAudioActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.progress.serialize(out);
    }
}
impl crate::Deserialize for SendMessageUploadAudioActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let progress = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { progress })
    }
}
/// `sendMessageUploadPhotoAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageUploadPhotoActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl SendMessageUploadPhotoActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd1d34a26;
}
impl crate::Serialize for SendMessageUploadPhotoActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.progress.serialize(out);
    }
}
impl crate::Deserialize for SendMessageUploadPhotoActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let progress = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { progress })
    }
}
/// `sendMessageUploadDocumentAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageUploadDocumentActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl SendMessageUploadDocumentActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xaa0cd9e4;
}
impl crate::Serialize for SendMessageUploadDocumentActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.progress.serialize(out);
    }
}
impl crate::Deserialize for SendMessageUploadDocumentActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let progress = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { progress })
    }
}
/// `sendMessageGeoLocationAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageGeoLocationActionConstructor {
}
impl SendMessageGeoLocationActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x176f8ba1;
}
impl crate::Serialize for SendMessageGeoLocationActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SendMessageGeoLocationActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `sendMessageChooseContactAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageChooseContactActionConstructor {
}
impl SendMessageChooseContactActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x628cbc6f;
}
impl crate::Serialize for SendMessageChooseContactActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SendMessageChooseContactActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `sendMessageGamePlayAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageGamePlayActionConstructor {
}
impl SendMessageGamePlayActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdd6a8f48;
}
impl crate::Serialize for SendMessageGamePlayActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SendMessageGamePlayActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `sendMessageRecordRoundAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageRecordRoundActionConstructor {
}
impl SendMessageRecordRoundActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x88f27fbc;
}
impl crate::Serialize for SendMessageRecordRoundActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SendMessageRecordRoundActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `sendMessageUploadRoundAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageUploadRoundActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl SendMessageUploadRoundActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x243e1c66;
}
impl crate::Serialize for SendMessageUploadRoundActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.progress.serialize(out);
    }
}
impl crate::Deserialize for SendMessageUploadRoundActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let progress = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { progress })
    }
}
/// `speakingInGroupCallAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeakingInGroupCallActionConstructor {
}
impl SpeakingInGroupCallActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd92c2285;
}
impl crate::Serialize for SpeakingInGroupCallActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SpeakingInGroupCallActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `sendMessageHistoryImportAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageHistoryImportActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl SendMessageHistoryImportActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdbda9246;
}
impl crate::Serialize for SendMessageHistoryImportActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.progress.serialize(out);
    }
}
impl crate::Deserialize for SendMessageHistoryImportActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let progress = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { progress })
    }
}
/// `sendMessageChooseStickerAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageChooseStickerActionConstructor {
}
impl SendMessageChooseStickerActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb05ac6b1;
}
impl crate::Serialize for SendMessageChooseStickerActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SendMessageChooseStickerActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `sendMessageEmojiInteraction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageEmojiInteractionConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `interaction`.
    pub interaction: crate::generated::types::DataJSON,
}
impl SendMessageEmojiInteractionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x25972bcb;
}
impl crate::Serialize for SendMessageEmojiInteractionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.emoticon.serialize(out);
        self.msg_id.serialize(out);
        self.interaction.serialize(out);
    }
}
impl crate::Deserialize for SendMessageEmojiInteractionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let emoticon = <crate::ByteString>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let interaction = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        Ok(Self { emoticon, msg_id, interaction })
    }
}
/// `sendMessageEmojiInteractionSeen` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageEmojiInteractionSeenConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
}
impl SendMessageEmojiInteractionSeenConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb665902e;
}
impl crate::Serialize for SendMessageEmojiInteractionSeenConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.emoticon.serialize(out);
    }
}
impl crate::Deserialize for SendMessageEmojiInteractionSeenConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let emoticon = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { emoticon })
    }
}
/// `sendMessageTextDraftAction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendMessageTextDraftActionConstructor {
    /// Field `random_id`.
    pub random_id: i64,
    /// Field `text`.
    pub text: crate::generated::types::TextWithEntities,
}
impl SendMessageTextDraftActionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x376d975c;
}
impl crate::Serialize for SendMessageTextDraftActionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.random_id.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for SendMessageTextDraftActionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let random_id = <i64>::deserialize_depth(input, depth)?;
        let text = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        Ok(Self { random_id, text })
    }
}
/// `inputPrivacyKeyStatusTimestamp` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyStatusTimestampConstructor {
}
impl InputPrivacyKeyStatusTimestampConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4f96cb18;
}
impl crate::Serialize for InputPrivacyKeyStatusTimestampConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyStatusTimestampConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyChatInvite` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyChatInviteConstructor {
}
impl InputPrivacyKeyChatInviteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbdfb0426;
}
impl crate::Serialize for InputPrivacyKeyChatInviteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyChatInviteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyPhoneCall` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyPhoneCallConstructor {
}
impl InputPrivacyKeyPhoneCallConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfabadc5f;
}
impl crate::Serialize for InputPrivacyKeyPhoneCallConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyPhoneCallConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyPhoneP2P` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyPhoneP2PConstructor {
}
impl InputPrivacyKeyPhoneP2PConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdb9e70d2;
}
impl crate::Serialize for InputPrivacyKeyPhoneP2PConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyPhoneP2PConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyForwards` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyForwardsConstructor {
}
impl InputPrivacyKeyForwardsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa4dd4c08;
}
impl crate::Serialize for InputPrivacyKeyForwardsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyForwardsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyProfilePhoto` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyProfilePhotoConstructor {
}
impl InputPrivacyKeyProfilePhotoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5719bacc;
}
impl crate::Serialize for InputPrivacyKeyProfilePhotoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyProfilePhotoConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyPhoneNumber` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyPhoneNumberConstructor {
}
impl InputPrivacyKeyPhoneNumberConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0352dafa;
}
impl crate::Serialize for InputPrivacyKeyPhoneNumberConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyPhoneNumberConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyAddedByPhone` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyAddedByPhoneConstructor {
}
impl InputPrivacyKeyAddedByPhoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd1219bdd;
}
impl crate::Serialize for InputPrivacyKeyAddedByPhoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyAddedByPhoneConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyVoiceMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyVoiceMessagesConstructor {
}
impl InputPrivacyKeyVoiceMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xaee69d68;
}
impl crate::Serialize for InputPrivacyKeyVoiceMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyVoiceMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyAbout` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyAboutConstructor {
}
impl InputPrivacyKeyAboutConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3823cc40;
}
impl crate::Serialize for InputPrivacyKeyAboutConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyAboutConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyBirthday` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyBirthdayConstructor {
}
impl InputPrivacyKeyBirthdayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd65a11cc;
}
impl crate::Serialize for InputPrivacyKeyBirthdayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyBirthdayConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyStarGiftsAutoSave` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyStarGiftsAutoSaveConstructor {
}
impl InputPrivacyKeyStarGiftsAutoSaveConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe1732341;
}
impl crate::Serialize for InputPrivacyKeyStarGiftsAutoSaveConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyStarGiftsAutoSaveConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeyNoPaidMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeyNoPaidMessagesConstructor {
}
impl InputPrivacyKeyNoPaidMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbdc597b4;
}
impl crate::Serialize for InputPrivacyKeyNoPaidMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeyNoPaidMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyKeySavedMusic` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyKeySavedMusicConstructor {
}
impl InputPrivacyKeySavedMusicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4dbe9226;
}
impl crate::Serialize for InputPrivacyKeySavedMusicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyKeySavedMusicConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyStatusTimestamp` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyStatusTimestampConstructor {
}
impl PrivacyKeyStatusTimestampConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbc2eab30;
}
impl crate::Serialize for PrivacyKeyStatusTimestampConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyStatusTimestampConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyChatInvite` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyChatInviteConstructor {
}
impl PrivacyKeyChatInviteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x500e6dfa;
}
impl crate::Serialize for PrivacyKeyChatInviteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyChatInviteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyPhoneCall` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyPhoneCallConstructor {
}
impl PrivacyKeyPhoneCallConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3d662b7b;
}
impl crate::Serialize for PrivacyKeyPhoneCallConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyPhoneCallConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyPhoneP2P` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyPhoneP2PConstructor {
}
impl PrivacyKeyPhoneP2PConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x39491cc8;
}
impl crate::Serialize for PrivacyKeyPhoneP2PConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyPhoneP2PConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyForwards` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyForwardsConstructor {
}
impl PrivacyKeyForwardsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x69ec56a3;
}
impl crate::Serialize for PrivacyKeyForwardsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyForwardsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyProfilePhoto` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyProfilePhotoConstructor {
}
impl PrivacyKeyProfilePhotoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x96151fed;
}
impl crate::Serialize for PrivacyKeyProfilePhotoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyProfilePhotoConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyPhoneNumber` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyPhoneNumberConstructor {
}
impl PrivacyKeyPhoneNumberConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd19ae46d;
}
impl crate::Serialize for PrivacyKeyPhoneNumberConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyPhoneNumberConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyAddedByPhone` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyAddedByPhoneConstructor {
}
impl PrivacyKeyAddedByPhoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x42ffd42b;
}
impl crate::Serialize for PrivacyKeyAddedByPhoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyAddedByPhoneConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyVoiceMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyVoiceMessagesConstructor {
}
impl PrivacyKeyVoiceMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0697f414;
}
impl crate::Serialize for PrivacyKeyVoiceMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyVoiceMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyAbout` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyAboutConstructor {
}
impl PrivacyKeyAboutConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa486b761;
}
impl crate::Serialize for PrivacyKeyAboutConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyAboutConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyBirthday` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyBirthdayConstructor {
}
impl PrivacyKeyBirthdayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2000a518;
}
impl crate::Serialize for PrivacyKeyBirthdayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyBirthdayConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyStarGiftsAutoSave` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyStarGiftsAutoSaveConstructor {
}
impl PrivacyKeyStarGiftsAutoSaveConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2ca4fdf8;
}
impl crate::Serialize for PrivacyKeyStarGiftsAutoSaveConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyStarGiftsAutoSaveConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeyNoPaidMessages` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeyNoPaidMessagesConstructor {
}
impl PrivacyKeyNoPaidMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x17d348d2;
}
impl crate::Serialize for PrivacyKeyNoPaidMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeyNoPaidMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyKeySavedMusic` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyKeySavedMusicConstructor {
}
impl PrivacyKeySavedMusicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xff7a571b;
}
impl crate::Serialize for PrivacyKeySavedMusicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyKeySavedMusicConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyValueAllowContacts` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueAllowContactsConstructor {
}
impl InputPrivacyValueAllowContactsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0d09e07b;
}
impl crate::Serialize for InputPrivacyValueAllowContactsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyValueAllowContactsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyValueAllowAll` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueAllowAllConstructor {
}
impl InputPrivacyValueAllowAllConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x184b35ce;
}
impl crate::Serialize for InputPrivacyValueAllowAllConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyValueAllowAllConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyValueAllowUsers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueAllowUsersConstructor {
    /// Field `users`.
    pub users: Vec<crate::generated::types::InputUser>,
}
impl InputPrivacyValueAllowUsersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x131cc67f;
}
impl crate::Serialize for InputPrivacyValueAllowUsersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.users.serialize(out);
    }
}
impl crate::Deserialize for InputPrivacyValueAllowUsersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let users = <Vec<crate::generated::types::InputUser>>::deserialize_depth(input, depth)?;
        Ok(Self { users })
    }
}
/// `inputPrivacyValueDisallowContacts` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueDisallowContactsConstructor {
}
impl InputPrivacyValueDisallowContactsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0ba52007;
}
impl crate::Serialize for InputPrivacyValueDisallowContactsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyValueDisallowContactsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyValueDisallowAll` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueDisallowAllConstructor {
}
impl InputPrivacyValueDisallowAllConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd66b66c9;
}
impl crate::Serialize for InputPrivacyValueDisallowAllConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyValueDisallowAllConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyValueDisallowUsers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueDisallowUsersConstructor {
    /// Field `users`.
    pub users: Vec<crate::generated::types::InputUser>,
}
impl InputPrivacyValueDisallowUsersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x90110467;
}
impl crate::Serialize for InputPrivacyValueDisallowUsersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.users.serialize(out);
    }
}
impl crate::Deserialize for InputPrivacyValueDisallowUsersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let users = <Vec<crate::generated::types::InputUser>>::deserialize_depth(input, depth)?;
        Ok(Self { users })
    }
}
/// `inputPrivacyValueAllowChatParticipants` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueAllowChatParticipantsConstructor {
    /// Field `chats`.
    pub chats: Vec<i64>,
}
impl InputPrivacyValueAllowChatParticipantsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x840649cf;
}
impl crate::Serialize for InputPrivacyValueAllowChatParticipantsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chats.serialize(out);
    }
}
impl crate::Deserialize for InputPrivacyValueAllowChatParticipantsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chats = <Vec<i64>>::deserialize_depth(input, depth)?;
        Ok(Self { chats })
    }
}
/// `inputPrivacyValueDisallowChatParticipants` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueDisallowChatParticipantsConstructor {
    /// Field `chats`.
    pub chats: Vec<i64>,
}
impl InputPrivacyValueDisallowChatParticipantsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe94f0f86;
}
impl crate::Serialize for InputPrivacyValueDisallowChatParticipantsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chats.serialize(out);
    }
}
impl crate::Deserialize for InputPrivacyValueDisallowChatParticipantsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chats = <Vec<i64>>::deserialize_depth(input, depth)?;
        Ok(Self { chats })
    }
}
/// `inputPrivacyValueAllowCloseFriends` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueAllowCloseFriendsConstructor {
}
impl InputPrivacyValueAllowCloseFriendsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2f453e49;
}
impl crate::Serialize for InputPrivacyValueAllowCloseFriendsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyValueAllowCloseFriendsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyValueAllowPremium` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueAllowPremiumConstructor {
}
impl InputPrivacyValueAllowPremiumConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x77cdc9f1;
}
impl crate::Serialize for InputPrivacyValueAllowPremiumConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyValueAllowPremiumConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyValueAllowBots` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueAllowBotsConstructor {
}
impl InputPrivacyValueAllowBotsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5a4fcce5;
}
impl crate::Serialize for InputPrivacyValueAllowBotsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyValueAllowBotsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputPrivacyValueDisallowBots` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPrivacyValueDisallowBotsConstructor {
}
impl InputPrivacyValueDisallowBotsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc4e57915;
}
impl crate::Serialize for InputPrivacyValueDisallowBotsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputPrivacyValueDisallowBotsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyValueAllowContacts` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueAllowContactsConstructor {
}
impl PrivacyValueAllowContactsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfffe1bac;
}
impl crate::Serialize for PrivacyValueAllowContactsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyValueAllowContactsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyValueAllowAll` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueAllowAllConstructor {
}
impl PrivacyValueAllowAllConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x65427b82;
}
impl crate::Serialize for PrivacyValueAllowAllConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyValueAllowAllConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyValueAllowUsers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueAllowUsersConstructor {
    /// Field `users`.
    pub users: Vec<i64>,
}
impl PrivacyValueAllowUsersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb8905fb2;
}
impl crate::Serialize for PrivacyValueAllowUsersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.users.serialize(out);
    }
}
impl crate::Deserialize for PrivacyValueAllowUsersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let users = <Vec<i64>>::deserialize_depth(input, depth)?;
        Ok(Self { users })
    }
}
/// `privacyValueDisallowContacts` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueDisallowContactsConstructor {
}
impl PrivacyValueDisallowContactsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf888fa1a;
}
impl crate::Serialize for PrivacyValueDisallowContactsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyValueDisallowContactsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyValueDisallowAll` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueDisallowAllConstructor {
}
impl PrivacyValueDisallowAllConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8b73e763;
}
impl crate::Serialize for PrivacyValueDisallowAllConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyValueDisallowAllConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyValueDisallowUsers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueDisallowUsersConstructor {
    /// Field `users`.
    pub users: Vec<i64>,
}
impl PrivacyValueDisallowUsersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe4621141;
}
impl crate::Serialize for PrivacyValueDisallowUsersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.users.serialize(out);
    }
}
impl crate::Deserialize for PrivacyValueDisallowUsersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let users = <Vec<i64>>::deserialize_depth(input, depth)?;
        Ok(Self { users })
    }
}
/// `privacyValueAllowChatParticipants` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueAllowChatParticipantsConstructor {
    /// Field `chats`.
    pub chats: Vec<i64>,
}
impl PrivacyValueAllowChatParticipantsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6b134e8e;
}
impl crate::Serialize for PrivacyValueAllowChatParticipantsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chats.serialize(out);
    }
}
impl crate::Deserialize for PrivacyValueAllowChatParticipantsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chats = <Vec<i64>>::deserialize_depth(input, depth)?;
        Ok(Self { chats })
    }
}
/// `privacyValueDisallowChatParticipants` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueDisallowChatParticipantsConstructor {
    /// Field `chats`.
    pub chats: Vec<i64>,
}
impl PrivacyValueDisallowChatParticipantsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x41c87565;
}
impl crate::Serialize for PrivacyValueDisallowChatParticipantsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chats.serialize(out);
    }
}
impl crate::Deserialize for PrivacyValueDisallowChatParticipantsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chats = <Vec<i64>>::deserialize_depth(input, depth)?;
        Ok(Self { chats })
    }
}
/// `privacyValueAllowCloseFriends` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueAllowCloseFriendsConstructor {
}
impl PrivacyValueAllowCloseFriendsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf7e8d89b;
}
impl crate::Serialize for PrivacyValueAllowCloseFriendsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyValueAllowCloseFriendsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyValueAllowPremium` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueAllowPremiumConstructor {
}
impl PrivacyValueAllowPremiumConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xece9814b;
}
impl crate::Serialize for PrivacyValueAllowPremiumConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyValueAllowPremiumConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyValueAllowBots` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueAllowBotsConstructor {
}
impl PrivacyValueAllowBotsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x21461b5d;
}
impl crate::Serialize for PrivacyValueAllowBotsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyValueAllowBotsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `privacyValueDisallowBots` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacyValueDisallowBotsConstructor {
}
impl PrivacyValueDisallowBotsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf6a5f82f;
}
impl crate::Serialize for PrivacyValueDisallowBotsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PrivacyValueDisallowBotsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `accountDaysTTL` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct AccountDaysTTLConstructor {
    /// Field `days`.
    pub days: i32,
}
impl AccountDaysTTLConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb8d0afdf;
}
impl crate::Serialize for AccountDaysTTLConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.days.serialize(out);
    }
}
impl crate::Deserialize for AccountDaysTTLConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let days = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { days })
    }
}
/// `documentAttributeImageSize` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentAttributeImageSizeConstructor {
    /// Field `w`.
    pub w: i32,
    /// Field `h`.
    pub h: i32,
}
impl DocumentAttributeImageSizeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6c37c15c;
}
impl crate::Serialize for DocumentAttributeImageSizeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.w.serialize(out);
        self.h.serialize(out);
    }
}
impl crate::Deserialize for DocumentAttributeImageSizeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let w = <i32>::deserialize_depth(input, depth)?;
        let h = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { w, h })
    }
}
/// `documentAttributeAnimated` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentAttributeAnimatedConstructor {
}
impl DocumentAttributeAnimatedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x11b58939;
}
impl crate::Serialize for DocumentAttributeAnimatedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for DocumentAttributeAnimatedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `documentAttributeSticker` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentAttributeStickerConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `mask`.
    pub mask: bool,
    /// Field `alt`.
    pub alt: crate::ByteString,
    /// Field `stickerset`.
    pub stickerset: crate::generated::types::InputStickerSet,
    /// Field `mask_coords`.
    pub mask_coords: Option<crate::generated::types::MaskCoords>,
}
impl DocumentAttributeStickerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6319d612;
}
impl crate::Serialize for DocumentAttributeStickerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.mask { 1u32 << 1 } else { 0 } | if self.mask_coords.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.alt.serialize(out);
        self.stickerset.serialize(out);
        if let Some(v) = &self.mask_coords {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for DocumentAttributeStickerConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let mask = flags & (1u32 << 1) != 0;
        let alt = <crate::ByteString>::deserialize_depth(input, depth)?;
        let stickerset = <crate::generated::types::InputStickerSet>::deserialize_depth(input, depth)?;
        let mask_coords = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::MaskCoords>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, mask, alt, stickerset, mask_coords })
    }
}
/// `documentAttributeVideo` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentAttributeVideoConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `round_message`.
    pub round_message: bool,
    /// Field `supports_streaming`.
    pub supports_streaming: bool,
    /// Field `nosound`.
    pub nosound: bool,
    /// Field `duration`.
    pub duration: f64,
    /// Field `w`.
    pub w: i32,
    /// Field `h`.
    pub h: i32,
    /// Field `preload_prefix_size`.
    pub preload_prefix_size: Option<i32>,
    /// Field `video_start_ts`.
    pub video_start_ts: Option<f64>,
    /// Field `video_codec`.
    pub video_codec: Option<crate::ByteString>,
}
impl DocumentAttributeVideoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x43c57c48;
}
impl crate::Serialize for DocumentAttributeVideoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000003f) | if self.round_message { 1u32 << 0 } else { 0 } | if self.supports_streaming { 1u32 << 1 } else { 0 } | if self.nosound { 1u32 << 3 } else { 0 } | if self.preload_prefix_size.is_some() { 1u32 << 2 } else { 0 } | if self.video_start_ts.is_some() { 1u32 << 4 } else { 0 } | if self.video_codec.is_some() { 1u32 << 5 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.duration.serialize(out);
        self.w.serialize(out);
        self.h.serialize(out);
        if let Some(v) = &self.preload_prefix_size {
            v.serialize(out);
        }
        if let Some(v) = &self.video_start_ts {
            v.serialize(out);
        }
        if let Some(v) = &self.video_codec {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for DocumentAttributeVideoConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let round_message = flags & (1u32 << 0) != 0;
        let supports_streaming = flags & (1u32 << 1) != 0;
        let nosound = flags & (1u32 << 3) != 0;
        let duration = <f64>::deserialize_depth(input, depth)?;
        let w = <i32>::deserialize_depth(input, depth)?;
        let h = <i32>::deserialize_depth(input, depth)?;
        let preload_prefix_size = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let video_start_ts = if flags & (1u32 << 4) != 0 { Some(<f64>::deserialize_depth(input, depth)?) } else { None };
        let video_codec = if flags & (1u32 << 5) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, round_message, supports_streaming, nosound, duration, w, h, preload_prefix_size, video_start_ts, video_codec })
    }
}
/// `documentAttributeAudio` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentAttributeAudioConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `voice`.
    pub voice: bool,
    /// Field `duration`.
    pub duration: i32,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `performer`.
    pub performer: Option<crate::ByteString>,
    /// Field `waveform`.
    pub waveform: Option<crate::Bytes>,
}
impl DocumentAttributeAudioConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9852f9c6;
}
impl crate::Serialize for DocumentAttributeAudioConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000407) | if self.voice { 1u32 << 10 } else { 0 } | if self.title.is_some() { 1u32 << 0 } else { 0 } | if self.performer.is_some() { 1u32 << 1 } else { 0 } | if self.waveform.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.duration.serialize(out);
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.performer {
            v.serialize(out);
        }
        if let Some(v) = &self.waveform {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for DocumentAttributeAudioConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let voice = flags & (1u32 << 10) != 0;
        let duration = <i32>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let performer = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let waveform = if flags & (1u32 << 2) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, voice, duration, title, performer, waveform })
    }
}
/// `documentAttributeFilename` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentAttributeFilenameConstructor {
    /// Field `file_name`.
    pub file_name: crate::ByteString,
}
impl DocumentAttributeFilenameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x15590068;
}
impl crate::Serialize for DocumentAttributeFilenameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.file_name.serialize(out);
    }
}
impl crate::Deserialize for DocumentAttributeFilenameConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let file_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { file_name })
    }
}
/// `documentAttributeHasStickers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentAttributeHasStickersConstructor {
}
impl DocumentAttributeHasStickersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9801d2f7;
}
impl crate::Serialize for DocumentAttributeHasStickersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for DocumentAttributeHasStickersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `documentAttributeCustomEmoji` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentAttributeCustomEmojiConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `free`.
    pub free: bool,
    /// Field `text_color`.
    pub text_color: bool,
    /// Field `alt`.
    pub alt: crate::ByteString,
    /// Field `stickerset`.
    pub stickerset: crate::generated::types::InputStickerSet,
}
impl DocumentAttributeCustomEmojiConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfd149899;
}
impl crate::Serialize for DocumentAttributeCustomEmojiConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.free { 1u32 << 0 } else { 0 } | if self.text_color { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.alt.serialize(out);
        self.stickerset.serialize(out);
    }
}
impl crate::Deserialize for DocumentAttributeCustomEmojiConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let free = flags & (1u32 << 0) != 0;
        let text_color = flags & (1u32 << 1) != 0;
        let alt = <crate::ByteString>::deserialize_depth(input, depth)?;
        let stickerset = <crate::generated::types::InputStickerSet>::deserialize_depth(input, depth)?;
        Ok(Self { flags, free, text_color, alt, stickerset })
    }
}
/// `stickerPack` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StickerPackConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
    /// Field `documents`.
    pub documents: Vec<i64>,
}
impl StickerPackConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x12b299d4;
}
impl crate::Serialize for StickerPackConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.emoticon.serialize(out);
        self.documents.serialize(out);
    }
}
impl crate::Deserialize for StickerPackConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let emoticon = <crate::ByteString>::deserialize_depth(input, depth)?;
        let documents = <Vec<i64>>::deserialize_depth(input, depth)?;
        Ok(Self { emoticon, documents })
    }
}
/// `webPageEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebPageEmptyConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `id`.
    pub id: i64,
    /// Field `url`.
    pub url: Option<crate::ByteString>,
}
impl WebPageEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x211a1788;
}
impl crate::Serialize for WebPageEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.url.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        if let Some(v) = &self.url {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for WebPageEmptyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let id = <i64>::deserialize_depth(input, depth)?;
        let url = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, id, url })
    }
}
/// `webPagePending` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebPagePendingConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `id`.
    pub id: i64,
    /// Field `url`.
    pub url: Option<crate::ByteString>,
    /// Field `date`.
    pub date: i32,
}
impl WebPagePendingConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb0d13e47;
}
impl crate::Serialize for WebPagePendingConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.url.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        if let Some(v) = &self.url {
            v.serialize(out);
        }
        self.date.serialize(out);
    }
}
impl crate::Deserialize for WebPagePendingConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let id = <i64>::deserialize_depth(input, depth)?;
        let url = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, id, url, date })
    }
}
/// `webPage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebPageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `has_large_media`.
    pub has_large_media: bool,
    /// Field `video_cover_photo`.
    pub video_cover_photo: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `display_url`.
    pub display_url: crate::ByteString,
    /// Field `hash`.
    pub hash: i32,
    /// Field `type`.
    pub type_: Option<crate::ByteString>,
    /// Field `site_name`.
    pub site_name: Option<crate::ByteString>,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `description`.
    pub description: Option<crate::ByteString>,
    /// Field `photo`.
    pub photo: Option<crate::generated::types::Photo>,
    /// Field `embed_url`.
    pub embed_url: Option<crate::ByteString>,
    /// Field `embed_type`.
    pub embed_type: Option<crate::ByteString>,
    /// Field `embed_width`.
    pub embed_width: Option<i32>,
    /// Field `embed_height`.
    pub embed_height: Option<i32>,
    /// Field `duration`.
    pub duration: Option<i32>,
    /// Field `author`.
    pub author: Option<crate::ByteString>,
    /// Field `document`.
    pub document: Option<crate::generated::types::Document>,
    /// Field `cached_page`.
    pub cached_page: Option<crate::generated::types::Page>,
    /// Field `attributes`.
    pub attributes: Option<Vec<crate::generated::types::WebPageAttribute>>,
}
impl WebPageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe89c45b2;
}
impl crate::Serialize for WebPageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x000077ff) | if self.has_large_media { 1u32 << 13 } else { 0 } | if self.video_cover_photo { 1u32 << 14 } else { 0 } | if self.type_.is_some() { 1u32 << 0 } else { 0 } | if self.site_name.is_some() { 1u32 << 1 } else { 0 } | if self.title.is_some() { 1u32 << 2 } else { 0 } | if self.description.is_some() { 1u32 << 3 } else { 0 } | if self.photo.is_some() { 1u32 << 4 } else { 0 } | if self.embed_url.is_some() { 1u32 << 5 } else { 0 } | if self.embed_type.is_some() { 1u32 << 5 } else { 0 } | if self.embed_width.is_some() { 1u32 << 6 } else { 0 } | if self.embed_height.is_some() { 1u32 << 6 } else { 0 } | if self.duration.is_some() { 1u32 << 7 } else { 0 } | if self.author.is_some() { 1u32 << 8 } else { 0 } | if self.document.is_some() { 1u32 << 9 } else { 0 } | if self.cached_page.is_some() { 1u32 << 10 } else { 0 } | if self.attributes.is_some() { 1u32 << 12 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.url.serialize(out);
        self.display_url.serialize(out);
        self.hash.serialize(out);
        if let Some(v) = &self.type_ {
            v.serialize(out);
        }
        if let Some(v) = &self.site_name {
            v.serialize(out);
        }
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.description {
            v.serialize(out);
        }
        if let Some(v) = &self.photo {
            v.serialize(out);
        }
        if let Some(v) = &self.embed_url {
            v.serialize(out);
        }
        if let Some(v) = &self.embed_type {
            v.serialize(out);
        }
        if let Some(v) = &self.embed_width {
            v.serialize(out);
        }
        if let Some(v) = &self.embed_height {
            v.serialize(out);
        }
        if let Some(v) = &self.duration {
            v.serialize(out);
        }
        if let Some(v) = &self.author {
            v.serialize(out);
        }
        if let Some(v) = &self.document {
            v.serialize(out);
        }
        if let Some(v) = &self.cached_page {
            v.serialize(out);
        }
        if let Some(v) = &self.attributes {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for WebPageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let has_large_media = flags & (1u32 << 13) != 0;
        let video_cover_photo = flags & (1u32 << 14) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let display_url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let hash = <i32>::deserialize_depth(input, depth)?;
        let type_ = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let site_name = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let title = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let photo = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        let embed_url = if flags & (1u32 << 5) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let embed_type = if flags & (1u32 << 5) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let embed_width = if flags & (1u32 << 6) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let embed_height = if flags & (1u32 << 6) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let duration = if flags & (1u32 << 7) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let author = if flags & (1u32 << 8) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let document = if flags & (1u32 << 9) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        let cached_page = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::Page>::deserialize_depth(input, depth)?) } else { None };
        let attributes = if flags & (1u32 << 12) != 0 { Some(<Vec<crate::generated::types::WebPageAttribute>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, has_large_media, video_cover_photo, id, url, display_url, hash, type_, site_name, title, description, photo, embed_url, embed_type, embed_width, embed_height, duration, author, document, cached_page, attributes })
    }
}
/// `webPageNotModified` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebPageNotModifiedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `cached_page_views`.
    pub cached_page_views: Option<i32>,
}
impl WebPageNotModifiedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7311ca11;
}
impl crate::Serialize for WebPageNotModifiedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.cached_page_views.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.cached_page_views {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for WebPageNotModifiedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let cached_page_views = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, cached_page_views })
    }
}
/// `authorization` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct AuthorizationConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `current`.
    pub current: bool,
    /// Field `official_app`.
    pub official_app: bool,
    /// Field `password_pending`.
    pub password_pending: bool,
    /// Field `encrypted_requests_disabled`.
    pub encrypted_requests_disabled: bool,
    /// Field `call_requests_disabled`.
    pub call_requests_disabled: bool,
    /// Field `unconfirmed`.
    pub unconfirmed: bool,
    /// Field `hash`.
    pub hash: i64,
    /// Field `device_model`.
    pub device_model: crate::ByteString,
    /// Field `platform`.
    pub platform: crate::ByteString,
    /// Field `system_version`.
    pub system_version: crate::ByteString,
    /// Field `api_id`.
    pub api_id: i32,
    /// Field `app_name`.
    pub app_name: crate::ByteString,
    /// Field `app_version`.
    pub app_version: crate::ByteString,
    /// Field `date_created`.
    pub date_created: i32,
    /// Field `date_active`.
    pub date_active: i32,
    /// Field `ip`.
    pub ip: crate::ByteString,
    /// Field `country`.
    pub country: crate::ByteString,
    /// Field `region`.
    pub region: crate::ByteString,
}
impl AuthorizationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xad01d61d;
}
impl crate::Serialize for AuthorizationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000003f) | if self.current { 1u32 << 0 } else { 0 } | if self.official_app { 1u32 << 1 } else { 0 } | if self.password_pending { 1u32 << 2 } else { 0 } | if self.encrypted_requests_disabled { 1u32 << 3 } else { 0 } | if self.call_requests_disabled { 1u32 << 4 } else { 0 } | if self.unconfirmed { 1u32 << 5 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.hash.serialize(out);
        self.device_model.serialize(out);
        self.platform.serialize(out);
        self.system_version.serialize(out);
        self.api_id.serialize(out);
        self.app_name.serialize(out);
        self.app_version.serialize(out);
        self.date_created.serialize(out);
        self.date_active.serialize(out);
        self.ip.serialize(out);
        self.country.serialize(out);
        self.region.serialize(out);
    }
}
impl crate::Deserialize for AuthorizationConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let current = flags & (1u32 << 0) != 0;
        let official_app = flags & (1u32 << 1) != 0;
        let password_pending = flags & (1u32 << 2) != 0;
        let encrypted_requests_disabled = flags & (1u32 << 3) != 0;
        let call_requests_disabled = flags & (1u32 << 4) != 0;
        let unconfirmed = flags & (1u32 << 5) != 0;
        let hash = <i64>::deserialize_depth(input, depth)?;
        let device_model = <crate::ByteString>::deserialize_depth(input, depth)?;
        let platform = <crate::ByteString>::deserialize_depth(input, depth)?;
        let system_version = <crate::ByteString>::deserialize_depth(input, depth)?;
        let api_id = <i32>::deserialize_depth(input, depth)?;
        let app_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let app_version = <crate::ByteString>::deserialize_depth(input, depth)?;
        let date_created = <i32>::deserialize_depth(input, depth)?;
        let date_active = <i32>::deserialize_depth(input, depth)?;
        let ip = <crate::ByteString>::deserialize_depth(input, depth)?;
        let country = <crate::ByteString>::deserialize_depth(input, depth)?;
        let region = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, current, official_app, password_pending, encrypted_requests_disabled, call_requests_disabled, unconfirmed, hash, device_model, platform, system_version, api_id, app_name, app_version, date_created, date_active, ip, country, region })
    }
}
/// `receivedNotifyMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ReceivedNotifyMessageConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `flags`.
    pub flags: i32,
}
impl ReceivedNotifyMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa384b779;
}
impl crate::Serialize for ReceivedNotifyMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.flags.serialize(out);
    }
}
impl crate::Deserialize for ReceivedNotifyMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i32>::deserialize_depth(input, depth)?;
        let flags = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { id, flags })
    }
}
/// `chatInviteExported` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatInviteExportedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `revoked`.
    pub revoked: bool,
    /// Field `permanent`.
    pub permanent: bool,
    /// Field `request_needed`.
    pub request_needed: bool,
    /// Field `link`.
    pub link: crate::ByteString,
    /// Field `admin_id`.
    pub admin_id: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `start_date`.
    pub start_date: Option<i32>,
    /// Field `expire_date`.
    pub expire_date: Option<i32>,
    /// Field `usage_limit`.
    pub usage_limit: Option<i32>,
    /// Field `usage`.
    pub usage: Option<i32>,
    /// Field `requested`.
    pub requested: Option<i32>,
    /// Field `subscription_expired`.
    pub subscription_expired: Option<i32>,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `subscription_pricing`.
    pub subscription_pricing: Option<crate::generated::types::StarsSubscriptionPricing>,
}
impl ChatInviteExportedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa22cbd96;
}
impl crate::Serialize for ChatInviteExportedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x000007ff) | if self.revoked { 1u32 << 0 } else { 0 } | if self.permanent { 1u32 << 5 } else { 0 } | if self.request_needed { 1u32 << 6 } else { 0 } | if self.start_date.is_some() { 1u32 << 4 } else { 0 } | if self.expire_date.is_some() { 1u32 << 1 } else { 0 } | if self.usage_limit.is_some() { 1u32 << 2 } else { 0 } | if self.usage.is_some() { 1u32 << 3 } else { 0 } | if self.requested.is_some() { 1u32 << 7 } else { 0 } | if self.subscription_expired.is_some() { 1u32 << 10 } else { 0 } | if self.title.is_some() { 1u32 << 8 } else { 0 } | if self.subscription_pricing.is_some() { 1u32 << 9 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.link.serialize(out);
        self.admin_id.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.start_date {
            v.serialize(out);
        }
        if let Some(v) = &self.expire_date {
            v.serialize(out);
        }
        if let Some(v) = &self.usage_limit {
            v.serialize(out);
        }
        if let Some(v) = &self.usage {
            v.serialize(out);
        }
        if let Some(v) = &self.requested {
            v.serialize(out);
        }
        if let Some(v) = &self.subscription_expired {
            v.serialize(out);
        }
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.subscription_pricing {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ChatInviteExportedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let revoked = flags & (1u32 << 0) != 0;
        let permanent = flags & (1u32 << 5) != 0;
        let request_needed = flags & (1u32 << 6) != 0;
        let link = <crate::ByteString>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let start_date = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let expire_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let usage_limit = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let usage = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let requested = if flags & (1u32 << 7) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let subscription_expired = if flags & (1u32 << 10) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let title = if flags & (1u32 << 8) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let subscription_pricing = if flags & (1u32 << 9) != 0 { Some(<crate::generated::types::StarsSubscriptionPricing>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, revoked, permanent, request_needed, link, admin_id, date, start_date, expire_date, usage_limit, usage, requested, subscription_expired, title, subscription_pricing })
    }
}
/// `chatInvitePublicJoinRequests` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatInvitePublicJoinRequestsConstructor {
}
impl ChatInvitePublicJoinRequestsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xed107ab7;
}
impl crate::Serialize for ChatInvitePublicJoinRequestsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ChatInvitePublicJoinRequestsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `chatInviteAlready` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatInviteAlreadyConstructor {
    /// Field `chat`.
    pub chat: crate::generated::types::Chat,
}
impl ChatInviteAlreadyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5a686d7c;
}
impl crate::Serialize for ChatInviteAlreadyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat.serialize(out);
    }
}
impl crate::Deserialize for ChatInviteAlreadyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chat = <crate::generated::types::Chat>::deserialize_depth(input, depth)?;
        Ok(Self { chat })
    }
}
/// `chatInvite` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatInviteConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `channel`.
    pub channel: bool,
    /// Field `broadcast`.
    pub broadcast: bool,
    /// Field `public`.
    pub public: bool,
    /// Field `megagroup`.
    pub megagroup: bool,
    /// Field `request_needed`.
    pub request_needed: bool,
    /// Field `verified`.
    pub verified: bool,
    /// Field `scam`.
    pub scam: bool,
    /// Field `fake`.
    pub fake: bool,
    /// Field `can_refulfill_subscription`.
    pub can_refulfill_subscription: bool,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `about`.
    pub about: Option<crate::ByteString>,
    /// Field `photo`.
    pub photo: crate::generated::types::Photo,
    /// Field `participants_count`.
    pub participants_count: i32,
    /// Field `participants`.
    pub participants: Option<Vec<crate::generated::types::User>>,
    /// Field `color`.
    pub color: i32,
    /// Field `subscription_pricing`.
    pub subscription_pricing: Option<crate::generated::types::StarsSubscriptionPricing>,
    /// Field `subscription_form_id`.
    pub subscription_form_id: Option<i64>,
    /// Field `bot_verification`.
    pub bot_verification: Option<crate::generated::types::BotVerification>,
}
impl ChatInviteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5c9d3702;
}
impl crate::Serialize for ChatInviteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00003fff) | if self.channel { 1u32 << 0 } else { 0 } | if self.broadcast { 1u32 << 1 } else { 0 } | if self.public { 1u32 << 2 } else { 0 } | if self.megagroup { 1u32 << 3 } else { 0 } | if self.request_needed { 1u32 << 6 } else { 0 } | if self.verified { 1u32 << 7 } else { 0 } | if self.scam { 1u32 << 8 } else { 0 } | if self.fake { 1u32 << 9 } else { 0 } | if self.can_refulfill_subscription { 1u32 << 11 } else { 0 } | if self.about.is_some() { 1u32 << 5 } else { 0 } | if self.participants.is_some() { 1u32 << 4 } else { 0 } | if self.subscription_pricing.is_some() { 1u32 << 10 } else { 0 } | if self.subscription_form_id.is_some() { 1u32 << 12 } else { 0 } | if self.bot_verification.is_some() { 1u32 << 13 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.title.serialize(out);
        if let Some(v) = &self.about {
            v.serialize(out);
        }
        self.photo.serialize(out);
        self.participants_count.serialize(out);
        if let Some(v) = &self.participants {
            v.serialize(out);
        }
        self.color.serialize(out);
        if let Some(v) = &self.subscription_pricing {
            v.serialize(out);
        }
        if let Some(v) = &self.subscription_form_id {
            v.serialize(out);
        }
        if let Some(v) = &self.bot_verification {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ChatInviteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let channel = flags & (1u32 << 0) != 0;
        let broadcast = flags & (1u32 << 1) != 0;
        let public = flags & (1u32 << 2) != 0;
        let megagroup = flags & (1u32 << 3) != 0;
        let request_needed = flags & (1u32 << 6) != 0;
        let verified = flags & (1u32 << 7) != 0;
        let scam = flags & (1u32 << 8) != 0;
        let fake = flags & (1u32 << 9) != 0;
        let can_refulfill_subscription = flags & (1u32 << 11) != 0;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let about = if flags & (1u32 << 5) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let photo = <crate::generated::types::Photo>::deserialize_depth(input, depth)?;
        let participants_count = <i32>::deserialize_depth(input, depth)?;
        let participants = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::User>>::deserialize_depth(input, depth)?) } else { None };
        let color = <i32>::deserialize_depth(input, depth)?;
        let subscription_pricing = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::StarsSubscriptionPricing>::deserialize_depth(input, depth)?) } else { None };
        let subscription_form_id = if flags & (1u32 << 12) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let bot_verification = if flags & (1u32 << 13) != 0 { Some(<crate::generated::types::BotVerification>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, channel, broadcast, public, megagroup, request_needed, verified, scam, fake, can_refulfill_subscription, title, about, photo, participants_count, participants, color, subscription_pricing, subscription_form_id, bot_verification })
    }
}
/// `chatInvitePeek` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatInvitePeekConstructor {
    /// Field `chat`.
    pub chat: crate::generated::types::Chat,
    /// Field `expires`.
    pub expires: i32,
}
impl ChatInvitePeekConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x61695cb0;
}
impl crate::Serialize for ChatInvitePeekConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat.serialize(out);
        self.expires.serialize(out);
    }
}
impl crate::Deserialize for ChatInvitePeekConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chat = <crate::generated::types::Chat>::deserialize_depth(input, depth)?;
        let expires = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { chat, expires })
    }
}
/// `inputStickerSetEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetEmptyConstructor {
}
impl InputStickerSetEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xffb62b95;
}
impl crate::Serialize for InputStickerSetEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputStickerSetEmptyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputStickerSetID` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetIDConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl InputStickerSetIDConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9de7a269;
}
impl crate::Serialize for InputStickerSetIDConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputStickerSetIDConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { id, access_hash })
    }
}
/// `inputStickerSetShortName` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetShortNameConstructor {
    /// Field `short_name`.
    pub short_name: crate::ByteString,
}
impl InputStickerSetShortNameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x861cc8a0;
}
impl crate::Serialize for InputStickerSetShortNameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.short_name.serialize(out);
    }
}
impl crate::Deserialize for InputStickerSetShortNameConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let short_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { short_name })
    }
}
/// `inputStickerSetAnimatedEmoji` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetAnimatedEmojiConstructor {
}
impl InputStickerSetAnimatedEmojiConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x028703c8;
}
impl crate::Serialize for InputStickerSetAnimatedEmojiConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputStickerSetAnimatedEmojiConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputStickerSetDice` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetDiceConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
}
impl InputStickerSetDiceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe67f520e;
}
impl crate::Serialize for InputStickerSetDiceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.emoticon.serialize(out);
    }
}
impl crate::Deserialize for InputStickerSetDiceConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let emoticon = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { emoticon })
    }
}
/// `inputStickerSetAnimatedEmojiAnimations` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetAnimatedEmojiAnimationsConstructor {
}
impl InputStickerSetAnimatedEmojiAnimationsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0cde3739;
}
impl crate::Serialize for InputStickerSetAnimatedEmojiAnimationsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputStickerSetAnimatedEmojiAnimationsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputStickerSetPremiumGifts` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetPremiumGiftsConstructor {
}
impl InputStickerSetPremiumGiftsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc88b3b02;
}
impl crate::Serialize for InputStickerSetPremiumGiftsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputStickerSetPremiumGiftsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputStickerSetEmojiGenericAnimations` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetEmojiGenericAnimationsConstructor {
}
impl InputStickerSetEmojiGenericAnimationsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x04c4d4ce;
}
impl crate::Serialize for InputStickerSetEmojiGenericAnimationsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputStickerSetEmojiGenericAnimationsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputStickerSetEmojiDefaultStatuses` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetEmojiDefaultStatusesConstructor {
}
impl InputStickerSetEmojiDefaultStatusesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x29d0f5ee;
}
impl crate::Serialize for InputStickerSetEmojiDefaultStatusesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputStickerSetEmojiDefaultStatusesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputStickerSetEmojiDefaultTopicIcons` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetEmojiDefaultTopicIconsConstructor {
}
impl InputStickerSetEmojiDefaultTopicIconsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x44c1f8e9;
}
impl crate::Serialize for InputStickerSetEmojiDefaultTopicIconsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputStickerSetEmojiDefaultTopicIconsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputStickerSetEmojiChannelDefaultStatuses` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetEmojiChannelDefaultStatusesConstructor {
}
impl InputStickerSetEmojiChannelDefaultStatusesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x49748553;
}
impl crate::Serialize for InputStickerSetEmojiChannelDefaultStatusesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputStickerSetEmojiChannelDefaultStatusesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputStickerSetTonGifts` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetTonGiftsConstructor {
}
impl InputStickerSetTonGiftsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1cf671a0;
}
impl crate::Serialize for InputStickerSetTonGiftsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputStickerSetTonGiftsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `stickerSet` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StickerSetConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `archived`.
    pub archived: bool,
    /// Field `official`.
    pub official: bool,
    /// Field `masks`.
    pub masks: bool,
    /// Field `emojis`.
    pub emojis: bool,
    /// Field `text_color`.
    pub text_color: bool,
    /// Field `channel_emoji_status`.
    pub channel_emoji_status: bool,
    /// Field `creator`.
    pub creator: bool,
    /// Field `installed_date`.
    pub installed_date: Option<i32>,
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `short_name`.
    pub short_name: crate::ByteString,
    /// Field `thumbs`.
    pub thumbs: Option<Vec<crate::generated::types::PhotoSize>>,
    /// Field `thumb_dc_id`.
    pub thumb_dc_id: Option<i32>,
    /// Field `thumb_version`.
    pub thumb_version: Option<i32>,
    /// Field `thumb_document_id`.
    pub thumb_document_id: Option<i64>,
    /// Field `count`.
    pub count: i32,
    /// Field `hash`.
    pub hash: i32,
}
impl StickerSetConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2dd14edc;
}
impl crate::Serialize for StickerSetConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000f9f) | if self.archived { 1u32 << 1 } else { 0 } | if self.official { 1u32 << 2 } else { 0 } | if self.masks { 1u32 << 3 } else { 0 } | if self.emojis { 1u32 << 7 } else { 0 } | if self.text_color { 1u32 << 9 } else { 0 } | if self.channel_emoji_status { 1u32 << 10 } else { 0 } | if self.creator { 1u32 << 11 } else { 0 } | if self.installed_date.is_some() { 1u32 << 0 } else { 0 } | if self.thumbs.is_some() { 1u32 << 4 } else { 0 } | if self.thumb_dc_id.is_some() { 1u32 << 4 } else { 0 } | if self.thumb_version.is_some() { 1u32 << 4 } else { 0 } | if self.thumb_document_id.is_some() { 1u32 << 8 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.installed_date {
            v.serialize(out);
        }
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.title.serialize(out);
        self.short_name.serialize(out);
        if let Some(v) = &self.thumbs {
            v.serialize(out);
        }
        if let Some(v) = &self.thumb_dc_id {
            v.serialize(out);
        }
        if let Some(v) = &self.thumb_version {
            v.serialize(out);
        }
        if let Some(v) = &self.thumb_document_id {
            v.serialize(out);
        }
        self.count.serialize(out);
        self.hash.serialize(out);
    }
}
impl crate::Deserialize for StickerSetConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let archived = flags & (1u32 << 1) != 0;
        let official = flags & (1u32 << 2) != 0;
        let masks = flags & (1u32 << 3) != 0;
        let emojis = flags & (1u32 << 7) != 0;
        let text_color = flags & (1u32 << 9) != 0;
        let channel_emoji_status = flags & (1u32 << 10) != 0;
        let creator = flags & (1u32 << 11) != 0;
        let installed_date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let short_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let thumbs = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::PhotoSize>>::deserialize_depth(input, depth)?) } else { None };
        let thumb_dc_id = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let thumb_version = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let thumb_document_id = if flags & (1u32 << 8) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let count = <i32>::deserialize_depth(input, depth)?;
        let hash = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, archived, official, masks, emojis, text_color, channel_emoji_status, creator, installed_date, id, access_hash, title, short_name, thumbs, thumb_dc_id, thumb_version, thumb_document_id, count, hash })
    }
}
/// `botCommand` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotCommandConstructor {
    /// Field `command`.
    pub command: crate::ByteString,
    /// Field `description`.
    pub description: crate::ByteString,
}
impl BotCommandConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc27ac8c7;
}
impl crate::Serialize for BotCommandConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.command.serialize(out);
        self.description.serialize(out);
    }
}
impl crate::Deserialize for BotCommandConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let command = <crate::ByteString>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { command, description })
    }
}
/// `botInfo` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotInfoConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `has_preview_medias`.
    pub has_preview_medias: bool,
    /// Field `user_id`.
    pub user_id: Option<i64>,
    /// Field `description`.
    pub description: Option<crate::ByteString>,
    /// Field `description_photo`.
    pub description_photo: Option<crate::generated::types::Photo>,
    /// Field `description_document`.
    pub description_document: Option<crate::generated::types::Document>,
    /// Field `commands`.
    pub commands: Option<Vec<crate::generated::types::BotCommand>>,
    /// Field `menu_button`.
    pub menu_button: Option<crate::generated::types::BotMenuButton>,
    /// Field `privacy_policy_url`.
    pub privacy_policy_url: Option<crate::ByteString>,
    /// Field `app_settings`.
    pub app_settings: Option<crate::generated::types::BotAppSettings>,
    /// Field `verifier_settings`.
    pub verifier_settings: Option<crate::generated::types::BotVerifierSettings>,
}
impl BotInfoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4d8a0299;
}
impl crate::Serialize for BotInfoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x000003ff) | if self.has_preview_medias { 1u32 << 6 } else { 0 } | if self.user_id.is_some() { 1u32 << 0 } else { 0 } | if self.description.is_some() { 1u32 << 1 } else { 0 } | if self.description_photo.is_some() { 1u32 << 4 } else { 0 } | if self.description_document.is_some() { 1u32 << 5 } else { 0 } | if self.commands.is_some() { 1u32 << 2 } else { 0 } | if self.menu_button.is_some() { 1u32 << 3 } else { 0 } | if self.privacy_policy_url.is_some() { 1u32 << 7 } else { 0 } | if self.app_settings.is_some() { 1u32 << 8 } else { 0 } | if self.verifier_settings.is_some() { 1u32 << 9 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.user_id {
            v.serialize(out);
        }
        if let Some(v) = &self.description {
            v.serialize(out);
        }
        if let Some(v) = &self.description_photo {
            v.serialize(out);
        }
        if let Some(v) = &self.description_document {
            v.serialize(out);
        }
        if let Some(v) = &self.commands {
            v.serialize(out);
        }
        if let Some(v) = &self.menu_button {
            v.serialize(out);
        }
        if let Some(v) = &self.privacy_policy_url {
            v.serialize(out);
        }
        if let Some(v) = &self.app_settings {
            v.serialize(out);
        }
        if let Some(v) = &self.verifier_settings {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BotInfoConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let has_preview_medias = flags & (1u32 << 6) != 0;
        let user_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description_photo = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        let description_document = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        let commands = if flags & (1u32 << 2) != 0 { Some(<Vec<crate::generated::types::BotCommand>>::deserialize_depth(input, depth)?) } else { None };
        let menu_button = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::BotMenuButton>::deserialize_depth(input, depth)?) } else { None };
        let privacy_policy_url = if flags & (1u32 << 7) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let app_settings = if flags & (1u32 << 8) != 0 { Some(<crate::generated::types::BotAppSettings>::deserialize_depth(input, depth)?) } else { None };
        let verifier_settings = if flags & (1u32 << 9) != 0 { Some(<crate::generated::types::BotVerifierSettings>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, has_preview_medias, user_id, description, description_photo, description_document, commands, menu_button, privacy_policy_url, app_settings, verifier_settings })
    }
}
/// `keyboardButton` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl KeyboardButtonConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7d170cff;
}
impl crate::Serialize for KeyboardButtonConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text })
    }
}
/// `keyboardButtonUrl` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonUrlConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl KeyboardButtonUrlConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd80c25ec;
}
impl crate::Serialize for KeyboardButtonUrlConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        self.url.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonUrlConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text, url })
    }
}
/// `keyboardButtonCallback` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonCallbackConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `requires_password`.
    pub requires_password: bool,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `data`.
    pub data: crate::Bytes,
}
impl KeyboardButtonCallbackConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe62bc960;
}
impl crate::Serialize for KeyboardButtonCallbackConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000401) | if self.requires_password { 1u32 << 0 } else { 0 } | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        self.data.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonCallbackConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let requires_password = flags & (1u32 << 0) != 0;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let data = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { flags, requires_password, style, text, data })
    }
}
/// `keyboardButtonRequestPhone` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonRequestPhoneConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl KeyboardButtonRequestPhoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x417efd8f;
}
impl crate::Serialize for KeyboardButtonRequestPhoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonRequestPhoneConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text })
    }
}
/// `keyboardButtonRequestGeoLocation` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonRequestGeoLocationConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl KeyboardButtonRequestGeoLocationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xaa40f94d;
}
impl crate::Serialize for KeyboardButtonRequestGeoLocationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonRequestGeoLocationConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text })
    }
}
/// `keyboardButtonSwitchInline` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonSwitchInlineConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `same_peer`.
    pub same_peer: bool,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `query`.
    pub query: crate::ByteString,
    /// Field `peer_types`.
    pub peer_types: Option<Vec<crate::generated::types::InlineQueryPeerType>>,
}
impl KeyboardButtonSwitchInlineConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x991399fc;
}
impl crate::Serialize for KeyboardButtonSwitchInlineConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000403) | if self.same_peer { 1u32 << 0 } else { 0 } | if self.style.is_some() { 1u32 << 10 } else { 0 } | if self.peer_types.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        self.query.serialize(out);
        if let Some(v) = &self.peer_types {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for KeyboardButtonSwitchInlineConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let same_peer = flags & (1u32 << 0) != 0;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let query = <crate::ByteString>::deserialize_depth(input, depth)?;
        let peer_types = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::InlineQueryPeerType>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, same_peer, style, text, query, peer_types })
    }
}
/// `keyboardButtonGame` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonGameConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl KeyboardButtonGameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x89c590f9;
}
impl crate::Serialize for KeyboardButtonGameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonGameConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text })
    }
}
/// `keyboardButtonBuy` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonBuyConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl KeyboardButtonBuyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3fa53905;
}
impl crate::Serialize for KeyboardButtonBuyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonBuyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text })
    }
}
/// `keyboardButtonUrlAuth` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonUrlAuthConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `fwd_text`.
    pub fwd_text: Option<crate::ByteString>,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `button_id`.
    pub button_id: i32,
}
impl KeyboardButtonUrlAuthConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf51006f9;
}
impl crate::Serialize for KeyboardButtonUrlAuthConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000401) | if self.style.is_some() { 1u32 << 10 } else { 0 } | if self.fwd_text.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        if let Some(v) = &self.fwd_text {
            v.serialize(out);
        }
        self.url.serialize(out);
        self.button_id.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonUrlAuthConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let fwd_text = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let button_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text, fwd_text, url, button_id })
    }
}
/// `inputKeyboardButtonUrlAuth` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputKeyboardButtonUrlAuthConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `request_write_access`.
    pub request_write_access: bool,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `fwd_text`.
    pub fwd_text: Option<crate::ByteString>,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `bot`.
    pub bot: crate::generated::types::InputUser,
}
impl InputKeyboardButtonUrlAuthConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x68013e72;
}
impl crate::Serialize for InputKeyboardButtonUrlAuthConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000403) | if self.request_write_access { 1u32 << 0 } else { 0 } | if self.style.is_some() { 1u32 << 10 } else { 0 } | if self.fwd_text.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        if let Some(v) = &self.fwd_text {
            v.serialize(out);
        }
        self.url.serialize(out);
        self.bot.serialize(out);
    }
}
impl crate::Deserialize for InputKeyboardButtonUrlAuthConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let request_write_access = flags & (1u32 << 0) != 0;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let fwd_text = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let bot = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        Ok(Self { flags, request_write_access, style, text, fwd_text, url, bot })
    }
}
/// `keyboardButtonRequestPoll` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonRequestPollConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `quiz`.
    pub quiz: Option<crate::generated::types::Bool>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl KeyboardButtonRequestPollConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7a11d782;
}
impl crate::Serialize for KeyboardButtonRequestPollConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000401) | if self.style.is_some() { 1u32 << 10 } else { 0 } | if self.quiz.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        if let Some(v) = &self.quiz {
            v.serialize(out);
        }
        self.text.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonRequestPollConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let quiz = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, quiz, text })
    }
}
/// `inputKeyboardButtonUserProfile` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputKeyboardButtonUserProfileConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `user_id`.
    pub user_id: crate::generated::types::InputUser,
}
impl InputKeyboardButtonUserProfileConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7d5e07c7;
}
impl crate::Serialize for InputKeyboardButtonUserProfileConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        self.user_id.serialize(out);
    }
}
impl crate::Deserialize for InputKeyboardButtonUserProfileConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let user_id = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text, user_id })
    }
}
/// `keyboardButtonUserProfile` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonUserProfileConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `user_id`.
    pub user_id: i64,
}
impl KeyboardButtonUserProfileConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc0fd5d09;
}
impl crate::Serialize for KeyboardButtonUserProfileConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        self.user_id.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonUserProfileConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text, user_id })
    }
}
/// `keyboardButtonWebView` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonWebViewConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl KeyboardButtonWebViewConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe846b1a0;
}
impl crate::Serialize for KeyboardButtonWebViewConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        self.url.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonWebViewConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text, url })
    }
}
/// `keyboardButtonSimpleWebView` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonSimpleWebViewConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl KeyboardButtonSimpleWebViewConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe15c4370;
}
impl crate::Serialize for KeyboardButtonSimpleWebViewConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        self.url.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonSimpleWebViewConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text, url })
    }
}
/// `keyboardButtonRequestPeer` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonRequestPeerConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `button_id`.
    pub button_id: i32,
    /// Field `peer_type`.
    pub peer_type: crate::generated::types::RequestPeerType,
    /// Field `max_quantity`.
    pub max_quantity: i32,
}
impl KeyboardButtonRequestPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5b0f15f5;
}
impl crate::Serialize for KeyboardButtonRequestPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        self.button_id.serialize(out);
        self.peer_type.serialize(out);
        self.max_quantity.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonRequestPeerConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let button_id = <i32>::deserialize_depth(input, depth)?;
        let peer_type = <crate::generated::types::RequestPeerType>::deserialize_depth(input, depth)?;
        let max_quantity = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text, button_id, peer_type, max_quantity })
    }
}
/// `inputKeyboardButtonRequestPeer` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputKeyboardButtonRequestPeerConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `name_requested`.
    pub name_requested: bool,
    /// Field `username_requested`.
    pub username_requested: bool,
    /// Field `photo_requested`.
    pub photo_requested: bool,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `button_id`.
    pub button_id: i32,
    /// Field `peer_type`.
    pub peer_type: crate::generated::types::RequestPeerType,
    /// Field `max_quantity`.
    pub max_quantity: i32,
}
impl InputKeyboardButtonRequestPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x02b78156;
}
impl crate::Serialize for InputKeyboardButtonRequestPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000407) | if self.name_requested { 1u32 << 0 } else { 0 } | if self.username_requested { 1u32 << 1 } else { 0 } | if self.photo_requested { 1u32 << 2 } else { 0 } | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        self.button_id.serialize(out);
        self.peer_type.serialize(out);
        self.max_quantity.serialize(out);
    }
}
impl crate::Deserialize for InputKeyboardButtonRequestPeerConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let name_requested = flags & (1u32 << 0) != 0;
        let username_requested = flags & (1u32 << 1) != 0;
        let photo_requested = flags & (1u32 << 2) != 0;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let button_id = <i32>::deserialize_depth(input, depth)?;
        let peer_type = <crate::generated::types::RequestPeerType>::deserialize_depth(input, depth)?;
        let max_quantity = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, name_requested, username_requested, photo_requested, style, text, button_id, peer_type, max_quantity })
    }
}
/// `keyboardButtonCopy` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonCopyConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `copy_text`.
    pub copy_text: crate::ByteString,
}
impl KeyboardButtonCopyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbcc4af10;
}
impl crate::Serialize for KeyboardButtonCopyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000400) | if self.style.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.style {
            v.serialize(out);
        }
        self.text.serialize(out);
        self.copy_text.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonCopyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let copy_text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, style, text, copy_text })
    }
}
/// `keyboardButtonRow` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardButtonRowConstructor {
    /// Field `buttons`.
    pub buttons: Vec<crate::generated::types::KeyboardButton>,
}
impl KeyboardButtonRowConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x77608b83;
}
impl crate::Serialize for KeyboardButtonRowConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.buttons.serialize(out);
    }
}
impl crate::Deserialize for KeyboardButtonRowConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let buttons = <Vec<crate::generated::types::KeyboardButton>>::deserialize_depth(input, depth)?;
        Ok(Self { buttons })
    }
}
/// `replyKeyboardHide` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplyKeyboardHideConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `selective`.
    pub selective: bool,
}
impl ReplyKeyboardHideConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa03e5b85;
}
impl crate::Serialize for ReplyKeyboardHideConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000004) | if self.selective { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
    }
}
impl crate::Deserialize for ReplyKeyboardHideConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let selective = flags & (1u32 << 2) != 0;
        Ok(Self { flags, selective })
    }
}
/// `replyKeyboardForceReply` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplyKeyboardForceReplyConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `single_use`.
    pub single_use: bool,
    /// Field `selective`.
    pub selective: bool,
    /// Field `placeholder`.
    pub placeholder: Option<crate::ByteString>,
}
impl ReplyKeyboardForceReplyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x86b40b08;
}
impl crate::Serialize for ReplyKeyboardForceReplyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000e) | if self.single_use { 1u32 << 1 } else { 0 } | if self.selective { 1u32 << 2 } else { 0 } | if self.placeholder.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.placeholder {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ReplyKeyboardForceReplyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        let _ = &flags;
        let single_use = flags & (1u32 << 1) != 0;
        let selective = flags & (1u32 << 2) != 0;
        let placeholder = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, single_use, selective, placeholder })
    }
}
