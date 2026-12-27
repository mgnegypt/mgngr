/// `videoSize` combinator.
#[derive(Clone, PartialEq)]
pub struct VideoSizeConstructor {
    /// Field `type`.
    pub type_: crate::ByteString,
    /// Field `w`.
    pub w: i32,
    /// Field `h`.
    pub h: i32,
    /// Field `size`.
    pub size: i32,
    /// Field `video_start_ts`.
    pub video_start_ts: Option<f64>,
}
impl std::fmt::Debug for VideoSizeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VideoSizeConstructor")
            .field("type_", &self.type_)
            .field("w", &self.w)
            .field("h", &self.h)
            .field("size", &self.size)
            .field("video_start_ts", &self.video_start_ts)
            .finish()
    }
}
impl VideoSizeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xde33b094;
}
impl crate::Serialize for VideoSizeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.video_start_ts.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.type_.serialize(out);
        self.w.serialize(out);
        self.h.serialize(out);
        self.size.serialize(out);
        if let Some(v) = &self.video_start_ts {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for VideoSizeConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let w = <i32>::deserialize_depth(input, depth)?;
        let h = <i32>::deserialize_depth(input, depth)?;
        let size = <i32>::deserialize_depth(input, depth)?;
        let video_start_ts = if flags & (1u32 << 0) != 0 { Some(<f64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { type_, w, h, size, video_start_ts })
    }
}
/// `videoSizeEmojiMarkup` combinator.
#[derive(Clone, PartialEq)]
pub struct VideoSizeEmojiMarkupConstructor {
    /// Field `emoji_id`.
    pub emoji_id: i64,
    /// Field `background_colors`.
    pub background_colors: Vec<i32>,
}
impl std::fmt::Debug for VideoSizeEmojiMarkupConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VideoSizeEmojiMarkupConstructor")
            .field("emoji_id", &self.emoji_id)
            .field("background_colors", &self.background_colors)
            .finish()
    }
}
impl VideoSizeEmojiMarkupConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf85c413c;
}
impl crate::Serialize for VideoSizeEmojiMarkupConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.emoji_id.serialize(out);
        self.background_colors.serialize(out);
    }
}
impl crate::Deserialize for VideoSizeEmojiMarkupConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let emoji_id = <i64>::deserialize_depth(input, depth)?;
        let background_colors = <Vec<i32>>::deserialize_depth(input, depth)?;
        Ok(Self { emoji_id, background_colors })
    }
}
/// `videoSizeStickerMarkup` combinator.
#[derive(Clone, PartialEq)]
pub struct VideoSizeStickerMarkupConstructor {
    /// Field `stickerset`.
    pub stickerset: crate::generated::types::InputStickerSet,
    /// Field `sticker_id`.
    pub sticker_id: i64,
    /// Field `background_colors`.
    pub background_colors: Vec<i32>,
}
impl std::fmt::Debug for VideoSizeStickerMarkupConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VideoSizeStickerMarkupConstructor")
            .field("stickerset", &self.stickerset)
            .field("sticker_id", &self.sticker_id)
            .field("background_colors", &self.background_colors)
            .finish()
    }
}
impl VideoSizeStickerMarkupConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0da082fe;
}
impl crate::Serialize for VideoSizeStickerMarkupConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.stickerset.serialize(out);
        self.sticker_id.serialize(out);
        self.background_colors.serialize(out);
    }
}
impl crate::Deserialize for VideoSizeStickerMarkupConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let stickerset = <crate::generated::types::InputStickerSet>::deserialize_depth(input, depth)?;
        let sticker_id = <i64>::deserialize_depth(input, depth)?;
        let background_colors = <Vec<i32>>::deserialize_depth(input, depth)?;
        Ok(Self { stickerset, sticker_id, background_colors })
    }
}
/// `statsGroupTopPoster` combinator.
#[derive(Clone, PartialEq)]
pub struct StatsGroupTopPosterConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `messages`.
    pub messages: i32,
    /// Field `avg_chars`.
    pub avg_chars: i32,
}
impl std::fmt::Debug for StatsGroupTopPosterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatsGroupTopPosterConstructor")
            .field("user_id", &self.user_id)
            .field("messages", &self.messages)
            .field("avg_chars", &self.avg_chars)
            .finish()
    }
}
impl StatsGroupTopPosterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9d04af9b;
}
impl crate::Serialize for StatsGroupTopPosterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.messages.serialize(out);
        self.avg_chars.serialize(out);
    }
}
impl crate::Deserialize for StatsGroupTopPosterConstructor {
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
        let messages = <i32>::deserialize_depth(input, depth)?;
        let avg_chars = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, messages, avg_chars })
    }
}
/// `statsGroupTopAdmin` combinator.
#[derive(Clone, PartialEq)]
pub struct StatsGroupTopAdminConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `deleted`.
    pub deleted: i32,
    /// Field `kicked`.
    pub kicked: i32,
    /// Field `banned`.
    pub banned: i32,
}
impl std::fmt::Debug for StatsGroupTopAdminConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatsGroupTopAdminConstructor")
            .field("user_id", &self.user_id)
            .field("deleted", &self.deleted)
            .field("kicked", &self.kicked)
            .field("banned", &self.banned)
            .finish()
    }
}
impl StatsGroupTopAdminConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd7584c87;
}
impl crate::Serialize for StatsGroupTopAdminConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.deleted.serialize(out);
        self.kicked.serialize(out);
        self.banned.serialize(out);
    }
}
impl crate::Deserialize for StatsGroupTopAdminConstructor {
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
        let deleted = <i32>::deserialize_depth(input, depth)?;
        let kicked = <i32>::deserialize_depth(input, depth)?;
        let banned = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, deleted, kicked, banned })
    }
}
/// `statsGroupTopInviter` combinator.
#[derive(Clone, PartialEq)]
pub struct StatsGroupTopInviterConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `invitations`.
    pub invitations: i32,
}
impl std::fmt::Debug for StatsGroupTopInviterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatsGroupTopInviterConstructor")
            .field("user_id", &self.user_id)
            .field("invitations", &self.invitations)
            .finish()
    }
}
impl StatsGroupTopInviterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x535f779d;
}
impl crate::Serialize for StatsGroupTopInviterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.invitations.serialize(out);
    }
}
impl crate::Deserialize for StatsGroupTopInviterConstructor {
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
        let invitations = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, invitations })
    }
}
/// `globalPrivacySettings` combinator.
#[derive(Clone, PartialEq)]
pub struct GlobalPrivacySettingsConstructor {
    /// Field `archive_and_mute_new_noncontact_peers`.
    pub archive_and_mute_new_noncontact_peers: bool,
    /// Field `keep_archived_unmuted`.
    pub keep_archived_unmuted: bool,
    /// Field `keep_archived_folders`.
    pub keep_archived_folders: bool,
    /// Field `hide_read_marks`.
    pub hide_read_marks: bool,
    /// Field `new_noncontact_peers_require_premium`.
    pub new_noncontact_peers_require_premium: bool,
    /// Field `display_gifts_button`.
    pub display_gifts_button: bool,
    /// Field `noncontact_peers_paid_stars`.
    pub noncontact_peers_paid_stars: Option<i64>,
    /// Field `disallowed_gifts`.
    pub disallowed_gifts: Option<crate::generated::types::DisallowedGiftsSettings>,
}
impl std::fmt::Debug for GlobalPrivacySettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlobalPrivacySettingsConstructor")
            .field("archive_and_mute_new_noncontact_peers", &self.archive_and_mute_new_noncontact_peers)
            .field("keep_archived_unmuted", &self.keep_archived_unmuted)
            .field("keep_archived_folders", &self.keep_archived_folders)
            .field("hide_read_marks", &self.hide_read_marks)
            .field("new_noncontact_peers_require_premium", &self.new_noncontact_peers_require_premium)
            .field("display_gifts_button", &self.display_gifts_button)
            .field("noncontact_peers_paid_stars", &self.noncontact_peers_paid_stars)
            .field("disallowed_gifts", &self.disallowed_gifts)
            .finish()
    }
}
impl GlobalPrivacySettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfe41b34f;
}
impl crate::Serialize for GlobalPrivacySettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.archive_and_mute_new_noncontact_peers { 1u32 << 0 } else { 0 } | if self.keep_archived_unmuted { 1u32 << 1 } else { 0 } | if self.keep_archived_folders { 1u32 << 2 } else { 0 } | if self.hide_read_marks { 1u32 << 3 } else { 0 } | if self.new_noncontact_peers_require_premium { 1u32 << 4 } else { 0 } | if self.display_gifts_button { 1u32 << 7 } else { 0 } | if self.noncontact_peers_paid_stars.is_some() { 1u32 << 5 } else { 0 } | if self.disallowed_gifts.is_some() { 1u32 << 6 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.noncontact_peers_paid_stars {
            v.serialize(out);
        }
        if let Some(v) = &self.disallowed_gifts {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for GlobalPrivacySettingsConstructor {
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
        if flags & !0x000000ff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000000ff)); }
        let archive_and_mute_new_noncontact_peers = flags & (1u32 << 0) != 0;
        let keep_archived_unmuted = flags & (1u32 << 1) != 0;
        let keep_archived_folders = flags & (1u32 << 2) != 0;
        let hide_read_marks = flags & (1u32 << 3) != 0;
        let new_noncontact_peers_require_premium = flags & (1u32 << 4) != 0;
        let display_gifts_button = flags & (1u32 << 7) != 0;
        let noncontact_peers_paid_stars = if flags & (1u32 << 5) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let disallowed_gifts = if flags & (1u32 << 6) != 0 { Some(<crate::generated::types::DisallowedGiftsSettings>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { archive_and_mute_new_noncontact_peers, keep_archived_unmuted, keep_archived_folders, hide_read_marks, new_noncontact_peers_require_premium, display_gifts_button, noncontact_peers_paid_stars, disallowed_gifts })
    }
}
/// `messageViews` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageViewsConstructor {
    /// Field `views`.
    pub views: Option<i32>,
    /// Field `forwards`.
    pub forwards: Option<i32>,
    /// Field `replies`.
    pub replies: Option<crate::generated::types::MessageReplies>,
}
impl std::fmt::Debug for MessageViewsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageViewsConstructor")
            .field("views", &self.views)
            .field("forwards", &self.forwards)
            .field("replies", &self.replies)
            .finish()
    }
}
impl MessageViewsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x455b853d;
}
impl crate::Serialize for MessageViewsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.views.is_some() { 1u32 << 0 } else { 0 } | if self.forwards.is_some() { 1u32 << 1 } else { 0 } | if self.replies.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.views {
            v.serialize(out);
        }
        if let Some(v) = &self.forwards {
            v.serialize(out);
        }
        if let Some(v) = &self.replies {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for MessageViewsConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let views = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let forwards = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let replies = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::MessageReplies>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { views, forwards, replies })
    }
}
/// `messageReplyHeader` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageReplyHeaderConstructor {
    /// Field `reply_to_scheduled`.
    pub reply_to_scheduled: bool,
    /// Field `forum_topic`.
    pub forum_topic: bool,
    /// Field `quote`.
    pub quote: bool,
    /// Field `reply_to_ephemeral`.
    pub reply_to_ephemeral: bool,
    /// Field `reply_to_msg_id`.
    pub reply_to_msg_id: Option<i32>,
    /// Field `reply_to_peer_id`.
    pub reply_to_peer_id: Option<crate::generated::types::Peer>,
    /// Field `reply_from`.
    pub reply_from: Option<crate::generated::types::MessageFwdHeader>,
    /// Field `reply_media`.
    pub reply_media: Option<crate::generated::types::MessageMedia>,
    /// Field `reply_to_top_id`.
    pub reply_to_top_id: Option<i32>,
    /// Field `quote_text`.
    pub quote_text: Option<crate::ByteString>,
    /// Field `quote_entities`.
    pub quote_entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `quote_offset`.
    pub quote_offset: Option<i32>,
    /// Field `todo_item_id`.
    pub todo_item_id: Option<i32>,
    /// Field `poll_option`.
    pub poll_option: Option<crate::Bytes>,
}
impl std::fmt::Debug for MessageReplyHeaderConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageReplyHeaderConstructor")
            .field("reply_to_scheduled", &self.reply_to_scheduled)
            .field("forum_topic", &self.forum_topic)
            .field("quote", &self.quote)
            .field("reply_to_ephemeral", &self.reply_to_ephemeral)
            .field("reply_to_msg_id", &self.reply_to_msg_id)
            .field("reply_to_peer_id", &self.reply_to_peer_id)
            .field("reply_from", &self.reply_from)
            .field("reply_media", &self.reply_media)
            .field("reply_to_top_id", &self.reply_to_top_id)
            .field("quote_text", &self.quote_text)
            .field("quote_entities", &self.quote_entities)
            .field("quote_offset", &self.quote_offset)
            .field("todo_item_id", &self.todo_item_id)
            .field("poll_option", &format_args!("<redacted>"))
            .finish()
    }
}
impl MessageReplyHeaderConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1b97dd66;
}
impl crate::Serialize for MessageReplyHeaderConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.reply_to_scheduled { 1u32 << 2 } else { 0 } | if self.forum_topic { 1u32 << 3 } else { 0 } | if self.quote { 1u32 << 9 } else { 0 } | if self.reply_to_ephemeral { 1u32 << 13 } else { 0 } | if self.reply_to_msg_id.is_some() { 1u32 << 4 } else { 0 } | if self.reply_to_peer_id.is_some() { 1u32 << 0 } else { 0 } | if self.reply_from.is_some() { 1u32 << 5 } else { 0 } | if self.reply_media.is_some() { 1u32 << 8 } else { 0 } | if self.reply_to_top_id.is_some() { 1u32 << 1 } else { 0 } | if self.quote_text.is_some() { 1u32 << 6 } else { 0 } | if self.quote_entities.is_some() { 1u32 << 7 } else { 0 } | if self.quote_offset.is_some() { 1u32 << 10 } else { 0 } | if self.todo_item_id.is_some() { 1u32 << 11 } else { 0 } | if self.poll_option.is_some() { 1u32 << 12 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.reply_to_msg_id {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_to_peer_id {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_from {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_media {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_to_top_id {
            v.serialize(out);
        }
        if let Some(v) = &self.quote_text {
            v.serialize(out);
        }
        if let Some(v) = &self.quote_entities {
            v.serialize(out);
        }
        if let Some(v) = &self.quote_offset {
            v.serialize(out);
        }
        if let Some(v) = &self.todo_item_id {
            v.serialize(out);
        }
        if let Some(v) = &self.poll_option {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for MessageReplyHeaderConstructor {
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
        if flags & !0x00003fff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00003fff)); }
        let reply_to_scheduled = flags & (1u32 << 2) != 0;
        let forum_topic = flags & (1u32 << 3) != 0;
        let quote = flags & (1u32 << 9) != 0;
        let reply_to_ephemeral = flags & (1u32 << 13) != 0;
        let reply_to_msg_id = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reply_to_peer_id = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let reply_from = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::MessageFwdHeader>::deserialize_depth(input, depth)?) } else { None };
        let reply_media = if flags & (1u32 << 8) != 0 { Some(<crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?) } else { None };
        let reply_to_top_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let quote_text = if flags & (1u32 << 6) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let quote_entities = if flags & (1u32 << 7) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let quote_offset = if flags & (1u32 << 10) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let todo_item_id = if flags & (1u32 << 11) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let poll_option = if flags & (1u32 << 12) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { reply_to_scheduled, forum_topic, quote, reply_to_ephemeral, reply_to_msg_id, reply_to_peer_id, reply_from, reply_media, reply_to_top_id, quote_text, quote_entities, quote_offset, todo_item_id, poll_option })
    }
}
/// `messageReplyStoryHeader` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageReplyStoryHeaderConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `story_id`.
    pub story_id: i32,
}
impl std::fmt::Debug for MessageReplyStoryHeaderConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageReplyStoryHeaderConstructor")
            .field("peer", &self.peer)
            .field("story_id", &self.story_id)
            .finish()
    }
}
impl MessageReplyStoryHeaderConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0e5af939;
}
impl crate::Serialize for MessageReplyStoryHeaderConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.story_id.serialize(out);
    }
}
impl crate::Deserialize for MessageReplyStoryHeaderConstructor {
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
        Ok(Self { peer, story_id })
    }
}
/// Fields sharing bit 0 of `flags` in `messageReplies`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct MessageRepliesConstructorFlags0 {
    /// Field `channel_id`.
    pub channel_id: i64,
}
impl std::fmt::Debug for MessageRepliesConstructorFlags0 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageRepliesConstructorFlags0")
            .field("channel_id", &self.channel_id)
            .finish()
    }
}
/// `messageReplies` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageRepliesConstructor {
    /// Shared-bit group for bit 0 of `flags`.
    pub comments: Option<MessageRepliesConstructorFlags0>,
    /// Field `replies`.
    pub replies: i32,
    /// Field `replies_pts`.
    pub replies_pts: i32,
    /// Field `recent_repliers`.
    pub recent_repliers: Option<Vec<crate::generated::types::Peer>>,
    /// Field `max_id`.
    pub max_id: Option<i32>,
    /// Field `read_max_id`.
    pub read_max_id: Option<i32>,
}
impl std::fmt::Debug for MessageRepliesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageRepliesConstructor")
            .field("comments", &self.comments)
            .field("replies", &self.replies)
            .field("replies_pts", &self.replies_pts)
            .field("recent_repliers", &self.recent_repliers)
            .field("max_id", &self.max_id)
            .field("read_max_id", &self.read_max_id)
            .finish()
    }
}
impl MessageRepliesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x83d60fc2;
}
impl crate::Serialize for MessageRepliesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.comments.is_some() { 1u32 << 0 } else { 0 } | if self.recent_repliers.is_some() { 1u32 << 1 } else { 0 } | if self.max_id.is_some() { 1u32 << 2 } else { 0 } | if self.read_max_id.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.replies.serialize(out);
        self.replies_pts.serialize(out);
        if let Some(v) = &self.recent_repliers {
            v.serialize(out);
        }
        if let Some(g) = &self.comments {
            g.channel_id.serialize(out);
        }
        if let Some(v) = &self.max_id {
            v.serialize(out);
        }
        if let Some(v) = &self.read_max_id {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for MessageRepliesConstructor {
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let replies = <i32>::deserialize_depth(input, depth)?;
        let replies_pts = <i32>::deserialize_depth(input, depth)?;
        let recent_repliers = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::Peer>>::deserialize_depth(input, depth)?) } else { None };
        let channel_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let max_id = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let read_max_id = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { comments: channel_id.map(|channel_id| MessageRepliesConstructorFlags0 { channel_id }), replies, replies_pts, recent_repliers, max_id, read_max_id })
    }
}
/// `peerBlocked` combinator.
#[derive(Clone, PartialEq)]
pub struct PeerBlockedConstructor {
    /// Field `peer_id`.
    pub peer_id: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for PeerBlockedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeerBlockedConstructor")
            .field("peer_id", &self.peer_id)
            .field("date", &self.date)
            .finish()
    }
}
impl PeerBlockedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe8fd8014;
}
impl crate::Serialize for PeerBlockedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer_id.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for PeerBlockedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer_id, date })
    }
}
/// `groupCallDiscarded` combinator.
#[derive(Clone, PartialEq)]
pub struct GroupCallDiscardedConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `duration`.
    pub duration: i32,
}
impl std::fmt::Debug for GroupCallDiscardedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupCallDiscardedConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("duration", &self.duration)
            .finish()
    }
}
impl GroupCallDiscardedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7780bcb4;
}
impl crate::Serialize for GroupCallDiscardedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.duration.serialize(out);
    }
}
impl crate::Deserialize for GroupCallDiscardedConstructor {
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
        let duration = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { id, access_hash, duration })
    }
}
/// `groupCall` combinator.
#[derive(Clone, PartialEq)]
pub struct GroupCallConstructor {
    /// Field `join_muted`.
    pub join_muted: bool,
    /// Field `can_change_join_muted`.
    pub can_change_join_muted: bool,
    /// Field `join_date_asc`.
    pub join_date_asc: bool,
    /// Field `schedule_start_subscribed`.
    pub schedule_start_subscribed: bool,
    /// Field `can_start_video`.
    pub can_start_video: bool,
    /// Field `record_video_active`.
    pub record_video_active: bool,
    /// Field `rtmp_stream`.
    pub rtmp_stream: bool,
    /// Field `listeners_hidden`.
    pub listeners_hidden: bool,
    /// Field `conference`.
    pub conference: bool,
    /// Field `creator`.
    pub creator: bool,
    /// Field `messages_enabled`.
    pub messages_enabled: bool,
    /// Field `can_change_messages_enabled`.
    pub can_change_messages_enabled: bool,
    /// Field `min`.
    pub min: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `participants_count`.
    pub participants_count: i32,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `stream_dc_id`.
    pub stream_dc_id: Option<i32>,
    /// Field `record_start_date`.
    pub record_start_date: Option<i32>,
    /// Field `schedule_date`.
    pub schedule_date: Option<i32>,
    /// Field `unmuted_video_count`.
    pub unmuted_video_count: Option<i32>,
    /// Field `unmuted_video_limit`.
    pub unmuted_video_limit: i32,
    /// Field `version`.
    pub version: i32,
    /// Field `invite_link`.
    pub invite_link: Option<crate::ByteString>,
    /// Field `send_paid_messages_stars`.
    pub send_paid_messages_stars: Option<i64>,
    /// Field `default_send_as`.
    pub default_send_as: Option<crate::generated::types::Peer>,
}
impl std::fmt::Debug for GroupCallConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupCallConstructor")
            .field("join_muted", &self.join_muted)
            .field("can_change_join_muted", &self.can_change_join_muted)
            .field("join_date_asc", &self.join_date_asc)
            .field("schedule_start_subscribed", &self.schedule_start_subscribed)
            .field("can_start_video", &self.can_start_video)
            .field("record_video_active", &self.record_video_active)
            .field("rtmp_stream", &self.rtmp_stream)
            .field("listeners_hidden", &self.listeners_hidden)
            .field("conference", &self.conference)
            .field("creator", &self.creator)
            .field("messages_enabled", &self.messages_enabled)
            .field("can_change_messages_enabled", &self.can_change_messages_enabled)
            .field("min", &self.min)
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("participants_count", &self.participants_count)
            .field("title", &self.title)
            .field("stream_dc_id", &self.stream_dc_id)
            .field("record_start_date", &self.record_start_date)
            .field("schedule_date", &self.schedule_date)
            .field("unmuted_video_count", &self.unmuted_video_count)
            .field("unmuted_video_limit", &self.unmuted_video_limit)
            .field("version", &self.version)
            .field("invite_link", &self.invite_link)
            .field("send_paid_messages_stars", &self.send_paid_messages_stars)
            .field("default_send_as", &self.default_send_as)
            .finish()
    }
}
impl GroupCallConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xefb2b617;
}
impl crate::Serialize for GroupCallConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.join_muted { 1u32 << 1 } else { 0 } | if self.can_change_join_muted { 1u32 << 2 } else { 0 } | if self.join_date_asc { 1u32 << 6 } else { 0 } | if self.schedule_start_subscribed { 1u32 << 8 } else { 0 } | if self.can_start_video { 1u32 << 9 } else { 0 } | if self.record_video_active { 1u32 << 11 } else { 0 } | if self.rtmp_stream { 1u32 << 12 } else { 0 } | if self.listeners_hidden { 1u32 << 13 } else { 0 } | if self.conference { 1u32 << 14 } else { 0 } | if self.creator { 1u32 << 15 } else { 0 } | if self.messages_enabled { 1u32 << 17 } else { 0 } | if self.can_change_messages_enabled { 1u32 << 18 } else { 0 } | if self.min { 1u32 << 19 } else { 0 } | if self.title.is_some() { 1u32 << 3 } else { 0 } | if self.stream_dc_id.is_some() { 1u32 << 4 } else { 0 } | if self.record_start_date.is_some() { 1u32 << 5 } else { 0 } | if self.schedule_date.is_some() { 1u32 << 7 } else { 0 } | if self.unmuted_video_count.is_some() { 1u32 << 10 } else { 0 } | if self.invite_link.is_some() { 1u32 << 16 } else { 0 } | if self.send_paid_messages_stars.is_some() { 1u32 << 20 } else { 0 } | if self.default_send_as.is_some() { 1u32 << 21 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.participants_count.serialize(out);
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.stream_dc_id {
            v.serialize(out);
        }
        if let Some(v) = &self.record_start_date {
            v.serialize(out);
        }
        if let Some(v) = &self.schedule_date {
            v.serialize(out);
        }
        if let Some(v) = &self.unmuted_video_count {
            v.serialize(out);
        }
        self.unmuted_video_limit.serialize(out);
        self.version.serialize(out);
        if let Some(v) = &self.invite_link {
            v.serialize(out);
        }
        if let Some(v) = &self.send_paid_messages_stars {
            v.serialize(out);
        }
        if let Some(v) = &self.default_send_as {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for GroupCallConstructor {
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
        if flags & !0x003ffffe != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x003ffffe)); }
        let join_muted = flags & (1u32 << 1) != 0;
        let can_change_join_muted = flags & (1u32 << 2) != 0;
        let join_date_asc = flags & (1u32 << 6) != 0;
        let schedule_start_subscribed = flags & (1u32 << 8) != 0;
        let can_start_video = flags & (1u32 << 9) != 0;
        let record_video_active = flags & (1u32 << 11) != 0;
        let rtmp_stream = flags & (1u32 << 12) != 0;
        let listeners_hidden = flags & (1u32 << 13) != 0;
        let conference = flags & (1u32 << 14) != 0;
        let creator = flags & (1u32 << 15) != 0;
        let messages_enabled = flags & (1u32 << 17) != 0;
        let can_change_messages_enabled = flags & (1u32 << 18) != 0;
        let min = flags & (1u32 << 19) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let participants_count = <i32>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let stream_dc_id = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let record_start_date = if flags & (1u32 << 5) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let schedule_date = if flags & (1u32 << 7) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let unmuted_video_count = if flags & (1u32 << 10) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let unmuted_video_limit = <i32>::deserialize_depth(input, depth)?;
        let version = <i32>::deserialize_depth(input, depth)?;
        let invite_link = if flags & (1u32 << 16) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let send_paid_messages_stars = if flags & (1u32 << 20) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let default_send_as = if flags & (1u32 << 21) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { join_muted, can_change_join_muted, join_date_asc, schedule_start_subscribed, can_start_video, record_video_active, rtmp_stream, listeners_hidden, conference, creator, messages_enabled, can_change_messages_enabled, min, id, access_hash, participants_count, title, stream_dc_id, record_start_date, schedule_date, unmuted_video_count, unmuted_video_limit, version, invite_link, send_paid_messages_stars, default_send_as })
    }
}
/// `inputGroupCall` combinator.
#[derive(Clone, PartialEq)]
pub struct InputGroupCallConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputGroupCallConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputGroupCallConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl InputGroupCallConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd8aa840f;
}
impl crate::Serialize for InputGroupCallConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputGroupCallConstructor {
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
/// `inputGroupCallSlug` combinator.
#[derive(Clone, PartialEq)]
pub struct InputGroupCallSlugConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
}
impl std::fmt::Debug for InputGroupCallSlugConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputGroupCallSlugConstructor")
            .field("slug", &self.slug)
            .finish()
    }
}
impl InputGroupCallSlugConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfe06823f;
}
impl crate::Serialize for InputGroupCallSlugConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.slug.serialize(out);
    }
}
impl crate::Deserialize for InputGroupCallSlugConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let slug = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { slug })
    }
}
/// `inputGroupCallInviteMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct InputGroupCallInviteMessageConstructor {
    /// Field `msg_id`.
    pub msg_id: i32,
}
impl std::fmt::Debug for InputGroupCallInviteMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputGroupCallInviteMessageConstructor")
            .field("msg_id", &self.msg_id)
            .finish()
    }
}
impl InputGroupCallInviteMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8c10603f;
}
impl crate::Serialize for InputGroupCallInviteMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.msg_id.serialize(out);
    }
}
impl crate::Deserialize for InputGroupCallInviteMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { msg_id })
    }
}
/// `groupCallParticipant` combinator.
#[derive(Clone, PartialEq)]
pub struct GroupCallParticipantConstructor {
    /// Field `muted`.
    pub muted: bool,
    /// Field `left`.
    pub left: bool,
    /// Field `can_self_unmute`.
    pub can_self_unmute: bool,
    /// Field `just_joined`.
    pub just_joined: bool,
    /// Field `versioned`.
    pub versioned: bool,
    /// Field `min`.
    pub min: bool,
    /// Field `muted_by_you`.
    pub muted_by_you: bool,
    /// Field `volume_by_admin`.
    pub volume_by_admin: bool,
    /// Field `self`.
    pub self_: bool,
    /// Field `video_joined`.
    pub video_joined: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
    /// Field `active_date`.
    pub active_date: Option<i32>,
    /// Field `source`.
    pub source: i32,
    /// Field `volume`.
    pub volume: Option<i32>,
    /// Field `about`.
    pub about: Option<crate::ByteString>,
    /// Field `raise_hand_rating`.
    pub raise_hand_rating: Option<i64>,
    /// Field `video`.
    pub video: Option<crate::generated::types::GroupCallParticipantVideo>,
    /// Field `presentation`.
    pub presentation: Option<crate::generated::types::GroupCallParticipantVideo>,
    /// Field `paid_stars_total`.
    pub paid_stars_total: Option<i64>,
}
impl std::fmt::Debug for GroupCallParticipantConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupCallParticipantConstructor")
            .field("muted", &self.muted)
            .field("left", &self.left)
            .field("can_self_unmute", &self.can_self_unmute)
            .field("just_joined", &self.just_joined)
            .field("versioned", &self.versioned)
            .field("min", &self.min)
            .field("muted_by_you", &self.muted_by_you)
            .field("volume_by_admin", &self.volume_by_admin)
            .field("self_", &self.self_)
            .field("video_joined", &self.video_joined)
            .field("peer", &self.peer)
            .field("date", &self.date)
            .field("active_date", &self.active_date)
            .field("source", &self.source)
            .field("volume", &self.volume)
            .field("about", &self.about)
            .field("raise_hand_rating", &self.raise_hand_rating)
            .field("video", &self.video)
            .field("presentation", &self.presentation)
            .field("paid_stars_total", &self.paid_stars_total)
            .finish()
    }
}
impl GroupCallParticipantConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2a3dc7ac;
}
impl crate::Serialize for GroupCallParticipantConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.muted { 1u32 << 0 } else { 0 } | if self.left { 1u32 << 1 } else { 0 } | if self.can_self_unmute { 1u32 << 2 } else { 0 } | if self.just_joined { 1u32 << 4 } else { 0 } | if self.versioned { 1u32 << 5 } else { 0 } | if self.min { 1u32 << 8 } else { 0 } | if self.muted_by_you { 1u32 << 9 } else { 0 } | if self.volume_by_admin { 1u32 << 10 } else { 0 } | if self.self_ { 1u32 << 12 } else { 0 } | if self.video_joined { 1u32 << 15 } else { 0 } | if self.active_date.is_some() { 1u32 << 3 } else { 0 } | if self.volume.is_some() { 1u32 << 7 } else { 0 } | if self.about.is_some() { 1u32 << 11 } else { 0 } | if self.raise_hand_rating.is_some() { 1u32 << 13 } else { 0 } | if self.video.is_some() { 1u32 << 6 } else { 0 } | if self.presentation.is_some() { 1u32 << 14 } else { 0 } | if self.paid_stars_total.is_some() { 1u32 << 16 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.active_date {
            v.serialize(out);
        }
        self.source.serialize(out);
        if let Some(v) = &self.volume {
            v.serialize(out);
        }
        if let Some(v) = &self.about {
            v.serialize(out);
        }
        if let Some(v) = &self.raise_hand_rating {
            v.serialize(out);
        }
        if let Some(v) = &self.video {
            v.serialize(out);
        }
        if let Some(v) = &self.presentation {
            v.serialize(out);
        }
        if let Some(v) = &self.paid_stars_total {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for GroupCallParticipantConstructor {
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
        if flags & !0x0001ffff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0001ffff)); }
        let muted = flags & (1u32 << 0) != 0;
        let left = flags & (1u32 << 1) != 0;
        let can_self_unmute = flags & (1u32 << 2) != 0;
        let just_joined = flags & (1u32 << 4) != 0;
        let versioned = flags & (1u32 << 5) != 0;
        let min = flags & (1u32 << 8) != 0;
        let muted_by_you = flags & (1u32 << 9) != 0;
        let volume_by_admin = flags & (1u32 << 10) != 0;
        let self_ = flags & (1u32 << 12) != 0;
        let video_joined = flags & (1u32 << 15) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let active_date = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let source = <i32>::deserialize_depth(input, depth)?;
        let volume = if flags & (1u32 << 7) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let about = if flags & (1u32 << 11) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let raise_hand_rating = if flags & (1u32 << 13) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let video = if flags & (1u32 << 6) != 0 { Some(<crate::generated::types::GroupCallParticipantVideo>::deserialize_depth(input, depth)?) } else { None };
        let presentation = if flags & (1u32 << 14) != 0 { Some(<crate::generated::types::GroupCallParticipantVideo>::deserialize_depth(input, depth)?) } else { None };
        let paid_stars_total = if flags & (1u32 << 16) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { muted, left, can_self_unmute, just_joined, versioned, min, muted_by_you, volume_by_admin, self_, video_joined, peer, date, active_date, source, volume, about, raise_hand_rating, video, presentation, paid_stars_total })
    }
}
/// `inlineQueryPeerTypeSameBotPM` combinator.
#[derive(Clone, PartialEq)]
pub struct InlineQueryPeerTypeSameBotPMConstructor {
}
impl std::fmt::Debug for InlineQueryPeerTypeSameBotPMConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InlineQueryPeerTypeSameBotPMConstructor")
            .finish()
    }
}
impl InlineQueryPeerTypeSameBotPMConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3081ed9d;
}
impl crate::Serialize for InlineQueryPeerTypeSameBotPMConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InlineQueryPeerTypeSameBotPMConstructor {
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
/// `inlineQueryPeerTypePM` combinator.
#[derive(Clone, PartialEq)]
pub struct InlineQueryPeerTypePMConstructor {
}
impl std::fmt::Debug for InlineQueryPeerTypePMConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InlineQueryPeerTypePMConstructor")
            .finish()
    }
}
impl InlineQueryPeerTypePMConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x833c0fac;
}
impl crate::Serialize for InlineQueryPeerTypePMConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InlineQueryPeerTypePMConstructor {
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
/// `inlineQueryPeerTypeChat` combinator.
#[derive(Clone, PartialEq)]
pub struct InlineQueryPeerTypeChatConstructor {
}
impl std::fmt::Debug for InlineQueryPeerTypeChatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InlineQueryPeerTypeChatConstructor")
            .finish()
    }
}
impl InlineQueryPeerTypeChatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd766c50a;
}
impl crate::Serialize for InlineQueryPeerTypeChatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InlineQueryPeerTypeChatConstructor {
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
/// `inlineQueryPeerTypeMegagroup` combinator.
#[derive(Clone, PartialEq)]
pub struct InlineQueryPeerTypeMegagroupConstructor {
}
impl std::fmt::Debug for InlineQueryPeerTypeMegagroupConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InlineQueryPeerTypeMegagroupConstructor")
            .finish()
    }
}
impl InlineQueryPeerTypeMegagroupConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5ec4be43;
}
impl crate::Serialize for InlineQueryPeerTypeMegagroupConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InlineQueryPeerTypeMegagroupConstructor {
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
/// `inlineQueryPeerTypeBroadcast` combinator.
#[derive(Clone, PartialEq)]
pub struct InlineQueryPeerTypeBroadcastConstructor {
}
impl std::fmt::Debug for InlineQueryPeerTypeBroadcastConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InlineQueryPeerTypeBroadcastConstructor")
            .finish()
    }
}
impl InlineQueryPeerTypeBroadcastConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6334ee9a;
}
impl crate::Serialize for InlineQueryPeerTypeBroadcastConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InlineQueryPeerTypeBroadcastConstructor {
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
/// `inlineQueryPeerTypeBotPM` combinator.
#[derive(Clone, PartialEq)]
pub struct InlineQueryPeerTypeBotPMConstructor {
}
impl std::fmt::Debug for InlineQueryPeerTypeBotPMConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InlineQueryPeerTypeBotPMConstructor")
            .finish()
    }
}
impl InlineQueryPeerTypeBotPMConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0e3b2d0c;
}
impl crate::Serialize for InlineQueryPeerTypeBotPMConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InlineQueryPeerTypeBotPMConstructor {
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
/// `chatInviteImporter` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatInviteImporterConstructor {
    /// Field `requested`.
    pub requested: bool,
    /// Field `via_chatlist`.
    pub via_chatlist: bool,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `about`.
    pub about: Option<crate::ByteString>,
    /// Field `approved_by`.
    pub approved_by: Option<i64>,
}
impl std::fmt::Debug for ChatInviteImporterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatInviteImporterConstructor")
            .field("requested", &self.requested)
            .field("via_chatlist", &self.via_chatlist)
            .field("user_id", &self.user_id)
            .field("date", &self.date)
            .field("about", &self.about)
            .field("approved_by", &self.approved_by)
            .finish()
    }
}
impl ChatInviteImporterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8c5adfd9;
}
impl crate::Serialize for ChatInviteImporterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.requested { 1u32 << 0 } else { 0 } | if self.via_chatlist { 1u32 << 3 } else { 0 } | if self.about.is_some() { 1u32 << 2 } else { 0 } | if self.approved_by.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.about {
            v.serialize(out);
        }
        if let Some(v) = &self.approved_by {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ChatInviteImporterConstructor {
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let requested = flags & (1u32 << 0) != 0;
        let via_chatlist = flags & (1u32 << 3) != 0;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let about = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let approved_by = if flags & (1u32 << 1) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { requested, via_chatlist, user_id, date, about, approved_by })
    }
}
/// `chatAdminWithInvites` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatAdminWithInvitesConstructor {
    /// Field `admin_id`.
    pub admin_id: i64,
    /// Field `invites_count`.
    pub invites_count: i32,
    /// Field `revoked_invites_count`.
    pub revoked_invites_count: i32,
}
impl std::fmt::Debug for ChatAdminWithInvitesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatAdminWithInvitesConstructor")
            .field("admin_id", &self.admin_id)
            .field("invites_count", &self.invites_count)
            .field("revoked_invites_count", &self.revoked_invites_count)
            .finish()
    }
}
impl ChatAdminWithInvitesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf2ecef23;
}
impl crate::Serialize for ChatAdminWithInvitesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.admin_id.serialize(out);
        self.invites_count.serialize(out);
        self.revoked_invites_count.serialize(out);
    }
}
impl crate::Deserialize for ChatAdminWithInvitesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let invites_count = <i32>::deserialize_depth(input, depth)?;
        let revoked_invites_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { admin_id, invites_count, revoked_invites_count })
    }
}
/// `groupCallParticipantVideoSourceGroup` combinator.
#[derive(Clone, PartialEq)]
pub struct GroupCallParticipantVideoSourceGroupConstructor {
    /// Field `semantics`.
    pub semantics: crate::ByteString,
    /// Field `sources`.
    pub sources: Vec<i32>,
}
impl std::fmt::Debug for GroupCallParticipantVideoSourceGroupConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupCallParticipantVideoSourceGroupConstructor")
            .field("semantics", &self.semantics)
            .field("sources", &self.sources)
            .finish()
    }
}
impl GroupCallParticipantVideoSourceGroupConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdcb118b7;
}
impl crate::Serialize for GroupCallParticipantVideoSourceGroupConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.semantics.serialize(out);
        self.sources.serialize(out);
    }
}
impl crate::Deserialize for GroupCallParticipantVideoSourceGroupConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let semantics = <crate::ByteString>::deserialize_depth(input, depth)?;
        let sources = <Vec<i32>>::deserialize_depth(input, depth)?;
        Ok(Self { semantics, sources })
    }
}
/// `groupCallParticipantVideo` combinator.
#[derive(Clone, PartialEq)]
pub struct GroupCallParticipantVideoConstructor {
    /// Field `paused`.
    pub paused: bool,
    /// Field `endpoint`.
    pub endpoint: crate::ByteString,
    /// Field `source_groups`.
    pub source_groups: Vec<crate::generated::types::GroupCallParticipantVideoSourceGroup>,
    /// Field `audio_source`.
    pub audio_source: Option<i32>,
}
impl std::fmt::Debug for GroupCallParticipantVideoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupCallParticipantVideoConstructor")
            .field("paused", &self.paused)
            .field("endpoint", &self.endpoint)
            .field("source_groups", &self.source_groups)
            .field("audio_source", &self.audio_source)
            .finish()
    }
}
impl GroupCallParticipantVideoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x67753ac8;
}
impl crate::Serialize for GroupCallParticipantVideoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.paused { 1u32 << 0 } else { 0 } | if self.audio_source.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.endpoint.serialize(out);
        self.source_groups.serialize(out);
        if let Some(v) = &self.audio_source {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for GroupCallParticipantVideoConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let paused = flags & (1u32 << 0) != 0;
        let endpoint = <crate::ByteString>::deserialize_depth(input, depth)?;
        let source_groups = <Vec<crate::generated::types::GroupCallParticipantVideoSourceGroup>>::deserialize_depth(input, depth)?;
        let audio_source = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { paused, endpoint, source_groups, audio_source })
    }
}
/// `botCommandScopeDefault` combinator.
#[derive(Clone, PartialEq)]
pub struct BotCommandScopeDefaultConstructor {
}
impl std::fmt::Debug for BotCommandScopeDefaultConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotCommandScopeDefaultConstructor")
            .finish()
    }
}
impl BotCommandScopeDefaultConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2f6cb2ab;
}
impl crate::Serialize for BotCommandScopeDefaultConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BotCommandScopeDefaultConstructor {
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
/// `botCommandScopeUsers` combinator.
#[derive(Clone, PartialEq)]
pub struct BotCommandScopeUsersConstructor {
}
impl std::fmt::Debug for BotCommandScopeUsersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotCommandScopeUsersConstructor")
            .finish()
    }
}
impl BotCommandScopeUsersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3c4f04d8;
}
impl crate::Serialize for BotCommandScopeUsersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BotCommandScopeUsersConstructor {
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
/// `botCommandScopeChats` combinator.
#[derive(Clone, PartialEq)]
pub struct BotCommandScopeChatsConstructor {
}
impl std::fmt::Debug for BotCommandScopeChatsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotCommandScopeChatsConstructor")
            .finish()
    }
}
impl BotCommandScopeChatsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6fe1a881;
}
impl crate::Serialize for BotCommandScopeChatsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BotCommandScopeChatsConstructor {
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
/// `botCommandScopeChatAdmins` combinator.
#[derive(Clone, PartialEq)]
pub struct BotCommandScopeChatAdminsConstructor {
}
impl std::fmt::Debug for BotCommandScopeChatAdminsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotCommandScopeChatAdminsConstructor")
            .finish()
    }
}
impl BotCommandScopeChatAdminsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb9aa606a;
}
impl crate::Serialize for BotCommandScopeChatAdminsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BotCommandScopeChatAdminsConstructor {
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
/// `botCommandScopePeer` combinator.
#[derive(Clone, PartialEq)]
pub struct BotCommandScopePeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
}
impl std::fmt::Debug for BotCommandScopePeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotCommandScopePeerConstructor")
            .field("peer", &self.peer)
            .finish()
    }
}
impl BotCommandScopePeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdb9d897d;
}
impl crate::Serialize for BotCommandScopePeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
    }
}
impl crate::Deserialize for BotCommandScopePeerConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        Ok(Self { peer })
    }
}
/// `botCommandScopePeerAdmins` combinator.
#[derive(Clone, PartialEq)]
pub struct BotCommandScopePeerAdminsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
}
impl std::fmt::Debug for BotCommandScopePeerAdminsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotCommandScopePeerAdminsConstructor")
            .field("peer", &self.peer)
            .finish()
    }
}
impl BotCommandScopePeerAdminsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3fd863d1;
}
impl crate::Serialize for BotCommandScopePeerAdminsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
    }
}
impl crate::Deserialize for BotCommandScopePeerAdminsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        Ok(Self { peer })
    }
}
/// `botCommandScopePeerUser` combinator.
#[derive(Clone, PartialEq)]
pub struct BotCommandScopePeerUserConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `user_id`.
    pub user_id: crate::generated::types::InputUser,
}
impl std::fmt::Debug for BotCommandScopePeerUserConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotCommandScopePeerUserConstructor")
            .field("peer", &self.peer)
            .field("user_id", &self.user_id)
            .finish()
    }
}
impl BotCommandScopePeerUserConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0a1321f3;
}
impl crate::Serialize for BotCommandScopePeerUserConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.user_id.serialize(out);
    }
}
impl crate::Deserialize for BotCommandScopePeerUserConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        let user_id = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        Ok(Self { peer, user_id })
    }
}
/// `chatTheme` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatThemeConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
}
impl std::fmt::Debug for ChatThemeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatThemeConstructor")
            .field("emoticon", &self.emoticon)
            .finish()
    }
}
impl ChatThemeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc3dffc04;
}
impl crate::Serialize for ChatThemeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.emoticon.serialize(out);
    }
}
impl crate::Deserialize for ChatThemeConstructor {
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
/// `chatThemeUniqueGift` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatThemeUniqueGiftConstructor {
    /// Field `gift`.
    pub gift: crate::generated::types::StarGift,
    /// Field `theme_settings`.
    pub theme_settings: Vec<crate::generated::types::ThemeSettings>,
}
impl std::fmt::Debug for ChatThemeUniqueGiftConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatThemeUniqueGiftConstructor")
            .field("gift", &self.gift)
            .field("theme_settings", &self.theme_settings)
            .finish()
    }
}
impl ChatThemeUniqueGiftConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3458f9c8;
}
impl crate::Serialize for ChatThemeUniqueGiftConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.gift.serialize(out);
        self.theme_settings.serialize(out);
    }
}
impl crate::Deserialize for ChatThemeUniqueGiftConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let gift = <crate::generated::types::StarGift>::deserialize_depth(input, depth)?;
        let theme_settings = <Vec<crate::generated::types::ThemeSettings>>::deserialize_depth(input, depth)?;
        Ok(Self { gift, theme_settings })
    }
}
/// Fields sharing bit 15 of `flags` in `sponsoredMessage`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct SponsoredMessageConstructorFlags15 {
    /// Field `min_display_duration`.
    pub min_display_duration: i32,
    /// Field `max_display_duration`.
    pub max_display_duration: i32,
}
impl std::fmt::Debug for SponsoredMessageConstructorFlags15 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SponsoredMessageConstructorFlags15")
            .field("min_display_duration", &self.min_display_duration)
            .field("max_display_duration", &self.max_display_duration)
            .finish()
    }
}
/// `sponsoredMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct SponsoredMessageConstructor {
    /// Field `recommended`.
    pub recommended: bool,
    /// Field `can_report`.
    pub can_report: bool,
    /// Field `random_id`.
    pub random_id: crate::Bytes,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `photo`.
    pub photo: Option<crate::generated::types::Photo>,
    /// Field `media`.
    pub media: Option<crate::generated::types::MessageMedia>,
    /// Field `color`.
    pub color: Option<crate::generated::types::PeerColor>,
    /// Field `button_text`.
    pub button_text: crate::ByteString,
    /// Field `sponsor_info`.
    pub sponsor_info: Option<crate::ByteString>,
    /// Field `additional_info`.
    pub additional_info: Option<crate::ByteString>,
    /// Shared-bit group for bit 15 of `flags`.
    pub flags_bit15: Option<SponsoredMessageConstructorFlags15>,
}
impl std::fmt::Debug for SponsoredMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SponsoredMessageConstructor")
            .field("recommended", &self.recommended)
            .field("can_report", &self.can_report)
            .field("random_id", &format_args!("<redacted>"))
            .field("url", &self.url)
            .field("title", &self.title)
            .field("message", &self.message)
            .field("entities", &self.entities)
            .field("photo", &self.photo)
            .field("media", &self.media)
            .field("color", &self.color)
            .field("button_text", &self.button_text)
            .field("sponsor_info", &self.sponsor_info)
            .field("additional_info", &self.additional_info)
            .field("flags_bit15", &self.flags_bit15)
            .finish()
    }
}
impl SponsoredMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7dbf8673;
}
impl crate::Serialize for SponsoredMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.recommended { 1u32 << 5 } else { 0 } | if self.can_report { 1u32 << 12 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.photo.is_some() { 1u32 << 6 } else { 0 } | if self.media.is_some() { 1u32 << 14 } else { 0 } | if self.color.is_some() { 1u32 << 13 } else { 0 } | if self.sponsor_info.is_some() { 1u32 << 7 } else { 0 } | if self.additional_info.is_some() { 1u32 << 8 } else { 0 } | if self.flags_bit15.is_some() { 1u32 << 15 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.random_id.serialize(out);
        self.url.serialize(out);
        self.title.serialize(out);
        self.message.serialize(out);
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        if let Some(v) = &self.photo {
            v.serialize(out);
        }
        if let Some(v) = &self.media {
            v.serialize(out);
        }
        if let Some(v) = &self.color {
            v.serialize(out);
        }
        self.button_text.serialize(out);
        if let Some(v) = &self.sponsor_info {
            v.serialize(out);
        }
        if let Some(v) = &self.additional_info {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit15 {
            g.min_display_duration.serialize(out);
        }
        if let Some(g) = &self.flags_bit15 {
            g.max_display_duration.serialize(out);
        }
    }
}
impl crate::Deserialize for SponsoredMessageConstructor {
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
        if flags & !0x0000f1e2 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000f1e2)); }
        let recommended = flags & (1u32 << 5) != 0;
        let can_report = flags & (1u32 << 12) != 0;
        let random_id = <crate::Bytes>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let photo = if flags & (1u32 << 6) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        let media = if flags & (1u32 << 14) != 0 { Some(<crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?) } else { None };
        let color = if flags & (1u32 << 13) != 0 { Some(<crate::generated::types::PeerColor>::deserialize_depth(input, depth)?) } else { None };
        let button_text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let sponsor_info = if flags & (1u32 << 7) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let additional_info = if flags & (1u32 << 8) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let min_display_duration = if flags & (1u32 << 15) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let max_display_duration = if flags & (1u32 << 15) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { recommended, can_report, random_id, url, title, message, entities, photo, media, color, button_text, sponsor_info, additional_info, flags_bit15: match (min_display_duration, max_display_duration) { (Some(min_display_duration), Some(max_display_duration)) => Some(SponsoredMessageConstructorFlags15 { min_display_duration, max_display_duration }), _ => None } })
    }
}
/// `searchResultsCalendarPeriod` combinator.
#[derive(Clone, PartialEq)]
pub struct SearchResultsCalendarPeriodConstructor {
    /// Field `date`.
    pub date: i32,
    /// Field `min_msg_id`.
    pub min_msg_id: i32,
    /// Field `max_msg_id`.
    pub max_msg_id: i32,
    /// Field `count`.
    pub count: i32,
}
impl std::fmt::Debug for SearchResultsCalendarPeriodConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchResultsCalendarPeriodConstructor")
            .field("date", &self.date)
            .field("min_msg_id", &self.min_msg_id)
            .field("max_msg_id", &self.max_msg_id)
            .field("count", &self.count)
            .finish()
    }
}
impl SearchResultsCalendarPeriodConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc9b0539f;
}
impl crate::Serialize for SearchResultsCalendarPeriodConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.date.serialize(out);
        self.min_msg_id.serialize(out);
        self.max_msg_id.serialize(out);
        self.count.serialize(out);
    }
}
impl crate::Deserialize for SearchResultsCalendarPeriodConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let min_msg_id = <i32>::deserialize_depth(input, depth)?;
        let max_msg_id = <i32>::deserialize_depth(input, depth)?;
        let count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { date, min_msg_id, max_msg_id, count })
    }
}
/// `searchResultPosition` combinator.
#[derive(Clone, PartialEq)]
pub struct SearchResultPositionConstructor {
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `offset`.
    pub offset: i32,
}
impl std::fmt::Debug for SearchResultPositionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchResultPositionConstructor")
            .field("msg_id", &self.msg_id)
            .field("date", &self.date)
            .field("offset", &self.offset)
            .finish()
    }
}
impl SearchResultPositionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7f648b67;
}
impl crate::Serialize for SearchResultPositionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.msg_id.serialize(out);
        self.date.serialize(out);
        self.offset.serialize(out);
    }
}
impl crate::Deserialize for SearchResultPositionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { msg_id, date, offset })
    }
}
/// `reactionCount` combinator.
#[derive(Clone, PartialEq)]
pub struct ReactionCountConstructor {
    /// Field `chosen_order`.
    pub chosen_order: Option<i32>,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
    /// Field `count`.
    pub count: i32,
}
impl std::fmt::Debug for ReactionCountConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReactionCountConstructor")
            .field("chosen_order", &self.chosen_order)
            .field("reaction", &self.reaction)
            .field("count", &self.count)
            .finish()
    }
}
impl ReactionCountConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa3d1cb80;
}
impl crate::Serialize for ReactionCountConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.chosen_order.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.chosen_order {
            v.serialize(out);
        }
        self.reaction.serialize(out);
        self.count.serialize(out);
    }
}
impl crate::Deserialize for ReactionCountConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let chosen_order = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reaction = <crate::generated::types::Reaction>::deserialize_depth(input, depth)?;
        let count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { chosen_order, reaction, count })
    }
}
/// `messageReactions` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageReactionsConstructor {
    /// Field `min`.
    pub min: bool,
    /// Field `can_see_list`.
    pub can_see_list: bool,
    /// Field `reactions_as_tags`.
    pub reactions_as_tags: bool,
    /// Field `results`.
    pub results: Vec<crate::generated::types::ReactionCount>,
    /// Field `recent_reactions`.
    pub recent_reactions: Option<Vec<crate::generated::types::MessagePeerReaction>>,
    /// Field `top_reactors`.
    pub top_reactors: Option<Vec<crate::generated::types::MessageReactor>>,
}
impl std::fmt::Debug for MessageReactionsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageReactionsConstructor")
            .field("min", &self.min)
            .field("can_see_list", &self.can_see_list)
            .field("reactions_as_tags", &self.reactions_as_tags)
            .field("results", &self.results)
            .field("recent_reactions", &self.recent_reactions)
            .field("top_reactors", &self.top_reactors)
            .finish()
    }
}
impl MessageReactionsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0a339f0b;
}
impl crate::Serialize for MessageReactionsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.min { 1u32 << 0 } else { 0 } | if self.can_see_list { 1u32 << 2 } else { 0 } | if self.reactions_as_tags { 1u32 << 3 } else { 0 } | if self.recent_reactions.is_some() { 1u32 << 1 } else { 0 } | if self.top_reactors.is_some() { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.results.serialize(out);
        if let Some(v) = &self.recent_reactions {
            v.serialize(out);
        }
        if let Some(v) = &self.top_reactors {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for MessageReactionsConstructor {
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
        if flags & !0x0000001f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000001f)); }
        let min = flags & (1u32 << 0) != 0;
        let can_see_list = flags & (1u32 << 2) != 0;
        let reactions_as_tags = flags & (1u32 << 3) != 0;
        let results = <Vec<crate::generated::types::ReactionCount>>::deserialize_depth(input, depth)?;
        let recent_reactions = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessagePeerReaction>>::deserialize_depth(input, depth)?) } else { None };
        let top_reactors = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::MessageReactor>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { min, can_see_list, reactions_as_tags, results, recent_reactions, top_reactors })
    }
}
/// Fields sharing bit 1 of `flags` in `availableReaction`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct AvailableReactionConstructorFlags1 {
    /// Field `around_animation`.
    pub around_animation: crate::generated::types::Document,
    /// Field `center_icon`.
    pub center_icon: crate::generated::types::Document,
}
impl std::fmt::Debug for AvailableReactionConstructorFlags1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AvailableReactionConstructorFlags1")
            .field("around_animation", &self.around_animation)
            .field("center_icon", &self.center_icon)
            .finish()
    }
}
/// `availableReaction` combinator.
#[derive(Clone, PartialEq)]
pub struct AvailableReactionConstructor {
    /// Field `inactive`.
    pub inactive: bool,
    /// Field `premium`.
    pub premium: bool,
    /// Field `reaction`.
    pub reaction: crate::ByteString,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `static_icon`.
    pub static_icon: crate::generated::types::Document,
    /// Field `appear_animation`.
    pub appear_animation: crate::generated::types::Document,
    /// Field `select_animation`.
    pub select_animation: crate::generated::types::Document,
    /// Field `activate_animation`.
    pub activate_animation: crate::generated::types::Document,
    /// Field `effect_animation`.
    pub effect_animation: crate::generated::types::Document,
    /// Shared-bit group for bit 1 of `flags`.
    pub flags_bit1: Option<AvailableReactionConstructorFlags1>,
}
impl std::fmt::Debug for AvailableReactionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AvailableReactionConstructor")
            .field("inactive", &self.inactive)
            .field("premium", &self.premium)
            .field("reaction", &self.reaction)
            .field("title", &self.title)
            .field("static_icon", &self.static_icon)
            .field("appear_animation", &self.appear_animation)
            .field("select_animation", &self.select_animation)
            .field("activate_animation", &self.activate_animation)
            .field("effect_animation", &self.effect_animation)
            .field("flags_bit1", &self.flags_bit1)
            .finish()
    }
}
impl AvailableReactionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc077ec01;
}
impl crate::Serialize for AvailableReactionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.inactive { 1u32 << 0 } else { 0 } | if self.premium { 1u32 << 2 } else { 0 } | if self.flags_bit1.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.reaction.serialize(out);
        self.title.serialize(out);
        self.static_icon.serialize(out);
        self.appear_animation.serialize(out);
        self.select_animation.serialize(out);
        self.activate_animation.serialize(out);
        self.effect_animation.serialize(out);
        if let Some(g) = &self.flags_bit1 {
            g.around_animation.serialize(out);
        }
        if let Some(g) = &self.flags_bit1 {
            g.center_icon.serialize(out);
        }
    }
}
impl crate::Deserialize for AvailableReactionConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let inactive = flags & (1u32 << 0) != 0;
        let premium = flags & (1u32 << 2) != 0;
        let reaction = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let static_icon = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        let appear_animation = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        let select_animation = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        let activate_animation = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        let effect_animation = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        let around_animation = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        let center_icon = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { inactive, premium, reaction, title, static_icon, appear_animation, select_animation, activate_animation, effect_animation, flags_bit1: match (around_animation, center_icon) { (Some(around_animation), Some(center_icon)) => Some(AvailableReactionConstructorFlags1 { around_animation, center_icon }), _ => None } })
    }
}
/// `messagePeerReaction` combinator.
#[derive(Clone, PartialEq)]
pub struct MessagePeerReactionConstructor {
    /// Field `big`.
    pub big: bool,
    /// Field `unread`.
    pub unread: bool,
    /// Field `my`.
    pub my: bool,
    /// Field `peer_id`.
    pub peer_id: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
}
impl std::fmt::Debug for MessagePeerReactionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessagePeerReactionConstructor")
            .field("big", &self.big)
            .field("unread", &self.unread)
            .field("my", &self.my)
            .field("peer_id", &self.peer_id)
            .field("date", &self.date)
            .field("reaction", &self.reaction)
            .finish()
    }
}
impl MessagePeerReactionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8c79b63c;
}
impl crate::Serialize for MessagePeerReactionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.big { 1u32 << 0 } else { 0 } | if self.unread { 1u32 << 1 } else { 0 } | if self.my { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer_id.serialize(out);
        self.date.serialize(out);
        self.reaction.serialize(out);
    }
}
impl crate::Deserialize for MessagePeerReactionConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let big = flags & (1u32 << 0) != 0;
        let unread = flags & (1u32 << 1) != 0;
        let my = flags & (1u32 << 2) != 0;
        let peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let reaction = <crate::generated::types::Reaction>::deserialize_depth(input, depth)?;
        Ok(Self { big, unread, my, peer_id, date, reaction })
    }
}
/// `groupCallStreamChannel` combinator.
#[derive(Clone, PartialEq)]
pub struct GroupCallStreamChannelConstructor {
    /// Field `channel`.
    pub channel: i32,
    /// Field `scale`.
    pub scale: i32,
    /// Field `last_timestamp_ms`.
    pub last_timestamp_ms: i64,
}
impl std::fmt::Debug for GroupCallStreamChannelConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupCallStreamChannelConstructor")
            .field("channel", &self.channel)
            .field("scale", &self.scale)
            .field("last_timestamp_ms", &self.last_timestamp_ms)
            .finish()
    }
}
impl GroupCallStreamChannelConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x80eb48af;
}
impl crate::Serialize for GroupCallStreamChannelConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel.serialize(out);
        self.scale.serialize(out);
        self.last_timestamp_ms.serialize(out);
    }
}
impl crate::Deserialize for GroupCallStreamChannelConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel = <i32>::deserialize_depth(input, depth)?;
        let scale = <i32>::deserialize_depth(input, depth)?;
        let last_timestamp_ms = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { channel, scale, last_timestamp_ms })
    }
}
/// `attachMenuBotIconColor` combinator.
#[derive(Clone, PartialEq)]
pub struct AttachMenuBotIconColorConstructor {
    /// Field `name`.
    pub name: crate::ByteString,
    /// Field `color`.
    pub color: i32,
}
impl std::fmt::Debug for AttachMenuBotIconColorConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuBotIconColorConstructor")
            .field("name", &self.name)
            .field("color", &self.color)
            .finish()
    }
}
impl AttachMenuBotIconColorConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4576f3f0;
}
impl crate::Serialize for AttachMenuBotIconColorConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.name.serialize(out);
        self.color.serialize(out);
    }
}
impl crate::Deserialize for AttachMenuBotIconColorConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let color = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { name, color })
    }
}
/// `attachMenuBotIcon` combinator.
#[derive(Clone, PartialEq)]
pub struct AttachMenuBotIconConstructor {
    /// Field `name`.
    pub name: crate::ByteString,
    /// Field `icon`.
    pub icon: crate::generated::types::Document,
    /// Field `colors`.
    pub colors: Option<Vec<crate::generated::types::AttachMenuBotIconColor>>,
}
impl std::fmt::Debug for AttachMenuBotIconConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuBotIconConstructor")
            .field("name", &self.name)
            .field("icon", &self.icon)
            .field("colors", &self.colors)
            .finish()
    }
}
impl AttachMenuBotIconConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb2a7386b;
}
impl crate::Serialize for AttachMenuBotIconConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.colors.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.name.serialize(out);
        self.icon.serialize(out);
        if let Some(v) = &self.colors {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for AttachMenuBotIconConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let icon = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        let colors = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::AttachMenuBotIconColor>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { name, icon, colors })
    }
}
/// Fields sharing bit 3 of `flags` in `attachMenuBot`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct AttachMenuBotConstructorFlags3 {
    /// Field `peer_types`.
    pub peer_types: Vec<crate::generated::types::AttachMenuPeerType>,
}
impl std::fmt::Debug for AttachMenuBotConstructorFlags3 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuBotConstructorFlags3")
            .field("peer_types", &self.peer_types)
            .finish()
    }
}
/// `attachMenuBot` combinator.
#[derive(Clone, PartialEq)]
pub struct AttachMenuBotConstructor {
    /// Field `inactive`.
    pub inactive: bool,
    /// Field `has_settings`.
    pub has_settings: bool,
    /// Field `request_write_access`.
    pub request_write_access: bool,
    /// Shared-bit group for bit 3 of `flags`.
    pub show_in_attach_menu: Option<AttachMenuBotConstructorFlags3>,
    /// Field `show_in_side_menu`.
    pub show_in_side_menu: bool,
    /// Field `side_menu_disclaimer_needed`.
    pub side_menu_disclaimer_needed: bool,
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `short_name`.
    pub short_name: crate::ByteString,
    /// Field `icons`.
    pub icons: Vec<crate::generated::types::AttachMenuBotIcon>,
}
impl std::fmt::Debug for AttachMenuBotConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuBotConstructor")
            .field("inactive", &self.inactive)
            .field("has_settings", &self.has_settings)
            .field("request_write_access", &self.request_write_access)
            .field("show_in_attach_menu", &self.show_in_attach_menu)
            .field("show_in_side_menu", &self.show_in_side_menu)
            .field("side_menu_disclaimer_needed", &self.side_menu_disclaimer_needed)
            .field("bot_id", &self.bot_id)
            .field("short_name", &self.short_name)
            .field("icons", &self.icons)
            .finish()
    }
}
impl AttachMenuBotConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd90d8dfe;
}
impl crate::Serialize for AttachMenuBotConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.inactive { 1u32 << 0 } else { 0 } | if self.has_settings { 1u32 << 1 } else { 0 } | if self.request_write_access { 1u32 << 2 } else { 0 } | if self.show_in_attach_menu.is_some() { 1u32 << 3 } else { 0 } | if self.show_in_side_menu { 1u32 << 4 } else { 0 } | if self.side_menu_disclaimer_needed { 1u32 << 5 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.bot_id.serialize(out);
        self.short_name.serialize(out);
        if let Some(g) = &self.show_in_attach_menu {
            g.peer_types.serialize(out);
        }
        self.icons.serialize(out);
    }
}
impl crate::Deserialize for AttachMenuBotConstructor {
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
        if flags & !0x0000003f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000003f)); }
        let inactive = flags & (1u32 << 0) != 0;
        let has_settings = flags & (1u32 << 1) != 0;
        let request_write_access = flags & (1u32 << 2) != 0;
        let show_in_side_menu = flags & (1u32 << 4) != 0;
        let side_menu_disclaimer_needed = flags & (1u32 << 5) != 0;
        let bot_id = <i64>::deserialize_depth(input, depth)?;
        let short_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let peer_types = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::generated::types::AttachMenuPeerType>>::deserialize_depth(input, depth)?) } else { None };
        let icons = <Vec<crate::generated::types::AttachMenuBotIcon>>::deserialize_depth(input, depth)?;
        Ok(Self { inactive, has_settings, request_write_access, show_in_attach_menu: peer_types.map(|peer_types| AttachMenuBotConstructorFlags3 { peer_types }), show_in_side_menu, side_menu_disclaimer_needed, bot_id, short_name, icons })
    }
}
/// `attachMenuBotsNotModified` combinator.
#[derive(Clone, PartialEq)]
pub struct AttachMenuBotsNotModifiedConstructor {
}
impl std::fmt::Debug for AttachMenuBotsNotModifiedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuBotsNotModifiedConstructor")
            .finish()
    }
}
impl AttachMenuBotsNotModifiedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf1d88a5c;
}
impl crate::Serialize for AttachMenuBotsNotModifiedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for AttachMenuBotsNotModifiedConstructor {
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
/// `attachMenuBots` combinator.
#[derive(Clone, PartialEq)]
pub struct AttachMenuBotsConstructor {
    /// Field `hash`.
    pub hash: i64,
    /// Field `bots`.
    pub bots: Vec<crate::generated::types::AttachMenuBot>,
    /// Field `users`.
    pub users: Vec<crate::generated::types::User>,
}
impl std::fmt::Debug for AttachMenuBotsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuBotsConstructor")
            .field("hash", &format_args!("<redacted>"))
            .field("bots", &self.bots)
            .field("users", &self.users)
            .finish()
    }
}
impl AttachMenuBotsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3c4301c0;
}
impl crate::Serialize for AttachMenuBotsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.hash.serialize(out);
        self.bots.serialize(out);
        self.users.serialize(out);
    }
}
impl crate::Deserialize for AttachMenuBotsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let hash = <i64>::deserialize_depth(input, depth)?;
        let bots = <Vec<crate::generated::types::AttachMenuBot>>::deserialize_depth(input, depth)?;
        let users = <Vec<crate::generated::types::User>>::deserialize_depth(input, depth)?;
        Ok(Self { hash, bots, users })
    }
}
/// `attachMenuBotsBot` combinator.
#[derive(Clone, PartialEq)]
pub struct AttachMenuBotsBotConstructor {
    /// Field `bot`.
    pub bot: crate::generated::types::AttachMenuBot,
    /// Field `users`.
    pub users: Vec<crate::generated::types::User>,
}
impl std::fmt::Debug for AttachMenuBotsBotConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuBotsBotConstructor")
            .field("bot", &self.bot)
            .field("users", &self.users)
            .finish()
    }
}
impl AttachMenuBotsBotConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x93bf667f;
}
impl crate::Serialize for AttachMenuBotsBotConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.bot.serialize(out);
        self.users.serialize(out);
    }
}
impl crate::Deserialize for AttachMenuBotsBotConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let bot = <crate::generated::types::AttachMenuBot>::deserialize_depth(input, depth)?;
        let users = <Vec<crate::generated::types::User>>::deserialize_depth(input, depth)?;
        Ok(Self { bot, users })
    }
}
/// `webViewResultUrl` combinator.
#[derive(Clone, PartialEq)]
pub struct WebViewResultUrlConstructor {
    /// Field `fullsize`.
    pub fullsize: bool,
    /// Field `fullscreen`.
    pub fullscreen: bool,
    /// Field `query_id`.
    pub query_id: Option<i64>,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for WebViewResultUrlConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebViewResultUrlConstructor")
            .field("fullsize", &self.fullsize)
            .field("fullscreen", &self.fullscreen)
            .field("query_id", &self.query_id)
            .field("url", &self.url)
            .finish()
    }
}
impl WebViewResultUrlConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4d22ff98;
}
impl crate::Serialize for WebViewResultUrlConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.fullsize { 1u32 << 1 } else { 0 } | if self.fullscreen { 1u32 << 2 } else { 0 } | if self.query_id.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.query_id {
            v.serialize(out);
        }
        self.url.serialize(out);
    }
}
impl crate::Deserialize for WebViewResultUrlConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let fullsize = flags & (1u32 << 1) != 0;
        let fullscreen = flags & (1u32 << 2) != 0;
        let query_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { fullsize, fullscreen, query_id, url })
    }
}
/// `webViewMessageSent` combinator.
#[derive(Clone, PartialEq)]
pub struct WebViewMessageSentConstructor {
    /// Field `msg_id`.
    pub msg_id: Option<crate::generated::types::InputBotInlineMessageID>,
}
impl std::fmt::Debug for WebViewMessageSentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebViewMessageSentConstructor")
            .field("msg_id", &self.msg_id)
            .finish()
    }
}
impl WebViewMessageSentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0c94511c;
}
impl crate::Serialize for WebViewMessageSentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.msg_id.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.msg_id {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for WebViewMessageSentConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let msg_id = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputBotInlineMessageID>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { msg_id })
    }
}
/// `botMenuButtonDefault` combinator.
#[derive(Clone, PartialEq)]
pub struct BotMenuButtonDefaultConstructor {
}
impl std::fmt::Debug for BotMenuButtonDefaultConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotMenuButtonDefaultConstructor")
            .finish()
    }
}
impl BotMenuButtonDefaultConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7533a588;
}
impl crate::Serialize for BotMenuButtonDefaultConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BotMenuButtonDefaultConstructor {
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
/// `botMenuButtonCommands` combinator.
#[derive(Clone, PartialEq)]
pub struct BotMenuButtonCommandsConstructor {
}
impl std::fmt::Debug for BotMenuButtonCommandsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotMenuButtonCommandsConstructor")
            .finish()
    }
}
impl BotMenuButtonCommandsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4258c205;
}
impl crate::Serialize for BotMenuButtonCommandsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BotMenuButtonCommandsConstructor {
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
/// `botMenuButton` combinator.
#[derive(Clone, PartialEq)]
pub struct BotMenuButtonConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for BotMenuButtonConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotMenuButtonConstructor")
            .field("text", &self.text)
            .field("url", &self.url)
            .finish()
    }
}
impl BotMenuButtonConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc7b57ce6;
}
impl crate::Serialize for BotMenuButtonConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.url.serialize(out);
    }
}
impl crate::Deserialize for BotMenuButtonConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { text, url })
    }
}
/// `notificationSoundDefault` combinator.
#[derive(Clone, PartialEq)]
pub struct NotificationSoundDefaultConstructor {
}
impl std::fmt::Debug for NotificationSoundDefaultConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotificationSoundDefaultConstructor")
            .finish()
    }
}
impl NotificationSoundDefaultConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x97e8bebe;
}
impl crate::Serialize for NotificationSoundDefaultConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for NotificationSoundDefaultConstructor {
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
/// `notificationSoundNone` combinator.
#[derive(Clone, PartialEq)]
pub struct NotificationSoundNoneConstructor {
}
impl std::fmt::Debug for NotificationSoundNoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotificationSoundNoneConstructor")
            .finish()
    }
}
impl NotificationSoundNoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6f0c34df;
}
impl crate::Serialize for NotificationSoundNoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for NotificationSoundNoneConstructor {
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
/// `notificationSoundLocal` combinator.
#[derive(Clone, PartialEq)]
pub struct NotificationSoundLocalConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `data`.
    pub data: crate::ByteString,
}
impl std::fmt::Debug for NotificationSoundLocalConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotificationSoundLocalConstructor")
            .field("title", &self.title)
            .field("data", &self.data)
            .finish()
    }
}
impl NotificationSoundLocalConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x830b9ae4;
}
impl crate::Serialize for NotificationSoundLocalConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.title.serialize(out);
        self.data.serialize(out);
    }
}
impl crate::Deserialize for NotificationSoundLocalConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let data = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { title, data })
    }
}
/// `notificationSoundRingtone` combinator.
#[derive(Clone, PartialEq)]
pub struct NotificationSoundRingtoneConstructor {
    /// Field `id`.
    pub id: i64,
}
impl std::fmt::Debug for NotificationSoundRingtoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotificationSoundRingtoneConstructor")
            .field("id", &self.id)
            .finish()
    }
}
impl NotificationSoundRingtoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xff6c8049;
}
impl crate::Serialize for NotificationSoundRingtoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
    }
}
impl crate::Deserialize for NotificationSoundRingtoneConstructor {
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
/// `attachMenuPeerTypeSameBotPM` combinator.
#[derive(Clone, PartialEq)]
pub struct AttachMenuPeerTypeSameBotPMConstructor {
}
impl std::fmt::Debug for AttachMenuPeerTypeSameBotPMConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuPeerTypeSameBotPMConstructor")
            .finish()
    }
}
impl AttachMenuPeerTypeSameBotPMConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7d6be90e;
}
impl crate::Serialize for AttachMenuPeerTypeSameBotPMConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for AttachMenuPeerTypeSameBotPMConstructor {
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
/// `attachMenuPeerTypeBotPM` combinator.
#[derive(Clone, PartialEq)]
pub struct AttachMenuPeerTypeBotPMConstructor {
}
impl std::fmt::Debug for AttachMenuPeerTypeBotPMConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuPeerTypeBotPMConstructor")
            .finish()
    }
}
impl AttachMenuPeerTypeBotPMConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc32bfa1a;
}
impl crate::Serialize for AttachMenuPeerTypeBotPMConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for AttachMenuPeerTypeBotPMConstructor {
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
/// `attachMenuPeerTypePM` combinator.
#[derive(Clone, PartialEq)]
pub struct AttachMenuPeerTypePMConstructor {
}
impl std::fmt::Debug for AttachMenuPeerTypePMConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuPeerTypePMConstructor")
            .finish()
    }
}
impl AttachMenuPeerTypePMConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf146d31f;
}
impl crate::Serialize for AttachMenuPeerTypePMConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for AttachMenuPeerTypePMConstructor {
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
/// `attachMenuPeerTypeChat` combinator.
#[derive(Clone, PartialEq)]
pub struct AttachMenuPeerTypeChatConstructor {
}
impl std::fmt::Debug for AttachMenuPeerTypeChatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuPeerTypeChatConstructor")
            .finish()
    }
}
impl AttachMenuPeerTypeChatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0509113f;
}
impl crate::Serialize for AttachMenuPeerTypeChatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for AttachMenuPeerTypeChatConstructor {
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
/// `attachMenuPeerTypeBroadcast` combinator.
#[derive(Clone, PartialEq)]
pub struct AttachMenuPeerTypeBroadcastConstructor {
}
impl std::fmt::Debug for AttachMenuPeerTypeBroadcastConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachMenuPeerTypeBroadcastConstructor")
            .finish()
    }
}
impl AttachMenuPeerTypeBroadcastConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7bfbdefc;
}
impl crate::Serialize for AttachMenuPeerTypeBroadcastConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for AttachMenuPeerTypeBroadcastConstructor {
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
/// `inputInvoiceMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceMessageConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `msg_id`.
    pub msg_id: i32,
}
impl std::fmt::Debug for InputInvoiceMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceMessageConstructor")
            .field("peer", &self.peer)
            .field("msg_id", &self.msg_id)
            .finish()
    }
}
impl InputInvoiceMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc5b56859;
}
impl crate::Serialize for InputInvoiceMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.msg_id.serialize(out);
    }
}
impl crate::Deserialize for InputInvoiceMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, msg_id })
    }
}
/// `inputInvoiceSlug` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceSlugConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
}
impl std::fmt::Debug for InputInvoiceSlugConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceSlugConstructor")
            .field("slug", &self.slug)
            .finish()
    }
}
impl InputInvoiceSlugConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc326caef;
}
impl crate::Serialize for InputInvoiceSlugConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.slug.serialize(out);
    }
}
impl crate::Deserialize for InputInvoiceSlugConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let slug = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { slug })
    }
}
/// `inputInvoicePremiumGiftCode` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoicePremiumGiftCodeConstructor {
    /// Field `purpose`.
    pub purpose: crate::generated::types::InputStorePaymentPurpose,
    /// Field `option`.
    pub option: crate::generated::types::PremiumGiftCodeOption,
}
impl std::fmt::Debug for InputInvoicePremiumGiftCodeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoicePremiumGiftCodeConstructor")
            .field("purpose", &self.purpose)
            .field("option", &self.option)
            .finish()
    }
}
impl InputInvoicePremiumGiftCodeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x98986c0d;
}
impl crate::Serialize for InputInvoicePremiumGiftCodeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.purpose.serialize(out);
        self.option.serialize(out);
    }
}
impl crate::Deserialize for InputInvoicePremiumGiftCodeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let purpose = <crate::generated::types::InputStorePaymentPurpose>::deserialize_depth(input, depth)?;
        let option = <crate::generated::types::PremiumGiftCodeOption>::deserialize_depth(input, depth)?;
        Ok(Self { purpose, option })
    }
}
/// `inputInvoiceStars` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceStarsConstructor {
    /// Field `purpose`.
    pub purpose: crate::generated::types::InputStorePaymentPurpose,
}
impl std::fmt::Debug for InputInvoiceStarsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceStarsConstructor")
            .field("purpose", &self.purpose)
            .finish()
    }
}
impl InputInvoiceStarsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x65f00ce3;
}
impl crate::Serialize for InputInvoiceStarsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.purpose.serialize(out);
    }
}
impl crate::Deserialize for InputInvoiceStarsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let purpose = <crate::generated::types::InputStorePaymentPurpose>::deserialize_depth(input, depth)?;
        Ok(Self { purpose })
    }
}
/// `inputInvoiceChatInviteSubscription` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceChatInviteSubscriptionConstructor {
    /// Field `hash`.
    pub hash: crate::ByteString,
}
impl std::fmt::Debug for InputInvoiceChatInviteSubscriptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceChatInviteSubscriptionConstructor")
            .field("hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl InputInvoiceChatInviteSubscriptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x34e793f1;
}
impl crate::Serialize for InputInvoiceChatInviteSubscriptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.hash.serialize(out);
    }
}
impl crate::Deserialize for InputInvoiceChatInviteSubscriptionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let hash = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { hash })
    }
}
/// `inputInvoiceStarGift` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceStarGiftConstructor {
    /// Field `hide_name`.
    pub hide_name: bool,
    /// Field `include_upgrade`.
    pub include_upgrade: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `gift_id`.
    pub gift_id: i64,
    /// Field `message`.
    pub message: Option<crate::generated::types::TextWithEntities>,
}
impl std::fmt::Debug for InputInvoiceStarGiftConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceStarGiftConstructor")
            .field("hide_name", &self.hide_name)
            .field("include_upgrade", &self.include_upgrade)
            .field("peer", &self.peer)
            .field("gift_id", &self.gift_id)
            .field("message", &self.message)
            .finish()
    }
}
impl InputInvoiceStarGiftConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe8625e92;
}
impl crate::Serialize for InputInvoiceStarGiftConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.hide_name { 1u32 << 0 } else { 0 } | if self.include_upgrade { 1u32 << 2 } else { 0 } | if self.message.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.gift_id.serialize(out);
        if let Some(v) = &self.message {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputInvoiceStarGiftConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let hide_name = flags & (1u32 << 0) != 0;
        let include_upgrade = flags & (1u32 << 2) != 0;
        let peer = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        let gift_id = <i64>::deserialize_depth(input, depth)?;
        let message = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { hide_name, include_upgrade, peer, gift_id, message })
    }
}
/// `inputInvoiceStarGiftUpgrade` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceStarGiftUpgradeConstructor {
    /// Field `keep_original_details`.
    pub keep_original_details: bool,
    /// Field `stargift`.
    pub stargift: crate::generated::types::InputSavedStarGift,
}
impl std::fmt::Debug for InputInvoiceStarGiftUpgradeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceStarGiftUpgradeConstructor")
            .field("keep_original_details", &self.keep_original_details)
            .field("stargift", &self.stargift)
            .finish()
    }
}
impl InputInvoiceStarGiftUpgradeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4d818d5d;
}
impl crate::Serialize for InputInvoiceStarGiftUpgradeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.keep_original_details { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.stargift.serialize(out);
    }
}
impl crate::Deserialize for InputInvoiceStarGiftUpgradeConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let keep_original_details = flags & (1u32 << 0) != 0;
        let stargift = <crate::generated::types::InputSavedStarGift>::deserialize_depth(input, depth)?;
        Ok(Self { keep_original_details, stargift })
    }
}
/// `inputInvoiceStarGiftTransfer` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceStarGiftTransferConstructor {
    /// Field `stargift`.
    pub stargift: crate::generated::types::InputSavedStarGift,
    /// Field `to_id`.
    pub to_id: crate::generated::types::InputPeer,
}
impl std::fmt::Debug for InputInvoiceStarGiftTransferConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceStarGiftTransferConstructor")
            .field("stargift", &self.stargift)
            .field("to_id", &self.to_id)
            .finish()
    }
}
impl InputInvoiceStarGiftTransferConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4a5f5bd9;
}
impl crate::Serialize for InputInvoiceStarGiftTransferConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.stargift.serialize(out);
        self.to_id.serialize(out);
    }
}
impl crate::Deserialize for InputInvoiceStarGiftTransferConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let stargift = <crate::generated::types::InputSavedStarGift>::deserialize_depth(input, depth)?;
        let to_id = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        Ok(Self { stargift, to_id })
    }
}
/// `inputInvoicePremiumGiftStars` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoicePremiumGiftStarsConstructor {
    /// Field `user_id`.
    pub user_id: crate::generated::types::InputUser,
    /// Field `months`.
    pub months: i32,
    /// Field `message`.
    pub message: Option<crate::generated::types::TextWithEntities>,
}
impl std::fmt::Debug for InputInvoicePremiumGiftStarsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoicePremiumGiftStarsConstructor")
            .field("user_id", &self.user_id)
            .field("months", &self.months)
            .field("message", &self.message)
            .finish()
    }
}
impl InputInvoicePremiumGiftStarsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdabab2ef;
}
impl crate::Serialize for InputInvoicePremiumGiftStarsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.message.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
        self.months.serialize(out);
        if let Some(v) = &self.message {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputInvoicePremiumGiftStarsConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let user_id = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        let months = <i32>::deserialize_depth(input, depth)?;
        let message = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { user_id, months, message })
    }
}
/// `inputInvoiceBusinessBotTransferStars` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceBusinessBotTransferStarsConstructor {
    /// Field `bot`.
    pub bot: crate::generated::types::InputUser,
    /// Field `stars`.
    pub stars: i64,
}
impl std::fmt::Debug for InputInvoiceBusinessBotTransferStarsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceBusinessBotTransferStarsConstructor")
            .field("bot", &self.bot)
            .field("stars", &self.stars)
            .finish()
    }
}
impl InputInvoiceBusinessBotTransferStarsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf4997e42;
}
impl crate::Serialize for InputInvoiceBusinessBotTransferStarsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.bot.serialize(out);
        self.stars.serialize(out);
    }
}
impl crate::Deserialize for InputInvoiceBusinessBotTransferStarsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let bot = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        let stars = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { bot, stars })
    }
}
/// `inputInvoiceStarGiftResale` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceStarGiftResaleConstructor {
    /// Field `ton`.
    pub ton: bool,
    /// Field `slug`.
    pub slug: crate::ByteString,
    /// Field `to_id`.
    pub to_id: crate::generated::types::InputPeer,
}
impl std::fmt::Debug for InputInvoiceStarGiftResaleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceStarGiftResaleConstructor")
            .field("ton", &self.ton)
            .field("slug", &self.slug)
            .field("to_id", &self.to_id)
            .finish()
    }
}
impl InputInvoiceStarGiftResaleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc39f5324;
}
impl crate::Serialize for InputInvoiceStarGiftResaleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.ton { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.slug.serialize(out);
        self.to_id.serialize(out);
    }
}
impl crate::Deserialize for InputInvoiceStarGiftResaleConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let ton = flags & (1u32 << 0) != 0;
        let slug = <crate::ByteString>::deserialize_depth(input, depth)?;
        let to_id = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        Ok(Self { ton, slug, to_id })
    }
}
/// `inputInvoiceStarGiftPrepaidUpgrade` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceStarGiftPrepaidUpgradeConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `hash`.
    pub hash: crate::ByteString,
}
impl std::fmt::Debug for InputInvoiceStarGiftPrepaidUpgradeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceStarGiftPrepaidUpgradeConstructor")
            .field("peer", &self.peer)
            .field("hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl InputInvoiceStarGiftPrepaidUpgradeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9a0b48b8;
}
impl crate::Serialize for InputInvoiceStarGiftPrepaidUpgradeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.hash.serialize(out);
    }
}
impl crate::Deserialize for InputInvoiceStarGiftPrepaidUpgradeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        let hash = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { peer, hash })
    }
}
/// `inputInvoicePremiumAuthCode` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoicePremiumAuthCodeConstructor {
    /// Field `purpose`.
    pub purpose: crate::generated::types::InputStorePaymentPurpose,
}
impl std::fmt::Debug for InputInvoicePremiumAuthCodeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoicePremiumAuthCodeConstructor")
            .field("purpose", &self.purpose)
            .finish()
    }
}
impl InputInvoicePremiumAuthCodeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3e77f614;
}
impl crate::Serialize for InputInvoicePremiumAuthCodeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.purpose.serialize(out);
    }
}
impl crate::Deserialize for InputInvoicePremiumAuthCodeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let purpose = <crate::generated::types::InputStorePaymentPurpose>::deserialize_depth(input, depth)?;
        Ok(Self { purpose })
    }
}
/// `inputInvoiceStarGiftDropOriginalDetails` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceStarGiftDropOriginalDetailsConstructor {
    /// Field `stargift`.
    pub stargift: crate::generated::types::InputSavedStarGift,
}
impl std::fmt::Debug for InputInvoiceStarGiftDropOriginalDetailsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceStarGiftDropOriginalDetailsConstructor")
            .field("stargift", &self.stargift)
            .finish()
    }
}
impl InputInvoiceStarGiftDropOriginalDetailsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0923d8d1;
}
impl crate::Serialize for InputInvoiceStarGiftDropOriginalDetailsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.stargift.serialize(out);
    }
}
impl crate::Deserialize for InputInvoiceStarGiftDropOriginalDetailsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let stargift = <crate::generated::types::InputSavedStarGift>::deserialize_depth(input, depth)?;
        Ok(Self { stargift })
    }
}
/// `inputInvoiceStarGiftAuctionBid` combinator.
#[derive(Clone, PartialEq)]
pub struct InputInvoiceStarGiftAuctionBidConstructor {
    /// Field `hide_name`.
    pub hide_name: bool,
    /// Field `update_bid`.
    pub update_bid: bool,
    /// Field `peer`.
    pub peer: Option<crate::generated::types::InputPeer>,
    /// Field `gift_id`.
    pub gift_id: i64,
    /// Field `bid_amount`.
    pub bid_amount: i64,
    /// Field `message`.
    pub message: Option<crate::generated::types::TextWithEntities>,
}
impl std::fmt::Debug for InputInvoiceStarGiftAuctionBidConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputInvoiceStarGiftAuctionBidConstructor")
            .field("hide_name", &self.hide_name)
            .field("update_bid", &self.update_bid)
            .field("peer", &self.peer)
            .field("gift_id", &self.gift_id)
            .field("bid_amount", &self.bid_amount)
            .field("message", &self.message)
            .finish()
    }
}
impl InputInvoiceStarGiftAuctionBidConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1ecafa10;
}
impl crate::Serialize for InputInvoiceStarGiftAuctionBidConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.hide_name { 1u32 << 0 } else { 0 } | if self.update_bid { 1u32 << 2 } else { 0 } | if self.peer.is_some() { 1u32 << 3 } else { 0 } | if self.message.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.peer {
            v.serialize(out);
        }
        self.gift_id.serialize(out);
        self.bid_amount.serialize(out);
        if let Some(v) = &self.message {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputInvoiceStarGiftAuctionBidConstructor {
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let hide_name = flags & (1u32 << 0) != 0;
        let update_bid = flags & (1u32 << 2) != 0;
        let peer = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::InputPeer>::deserialize_depth(input, depth)?) } else { None };
        let gift_id = <i64>::deserialize_depth(input, depth)?;
        let bid_amount = <i64>::deserialize_depth(input, depth)?;
        let message = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { hide_name, update_bid, peer, gift_id, bid_amount, message })
    }
}
/// `inputStorePaymentPremiumSubscription` combinator.
#[derive(Clone, PartialEq)]
pub struct InputStorePaymentPremiumSubscriptionConstructor {
    /// Field `restore`.
    pub restore: bool,
    /// Field `upgrade`.
    pub upgrade: bool,
}
impl std::fmt::Debug for InputStorePaymentPremiumSubscriptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStorePaymentPremiumSubscriptionConstructor")
            .field("restore", &self.restore)
            .field("upgrade", &self.upgrade)
            .finish()
    }
}
impl InputStorePaymentPremiumSubscriptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa6751e66;
}
impl crate::Serialize for InputStorePaymentPremiumSubscriptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.restore { 1u32 << 0 } else { 0 } | if self.upgrade { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
    }
}
impl crate::Deserialize for InputStorePaymentPremiumSubscriptionConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let restore = flags & (1u32 << 0) != 0;
        let upgrade = flags & (1u32 << 1) != 0;
        Ok(Self { restore, upgrade })
    }
}
/// `inputStorePaymentGiftPremium` combinator.
#[derive(Clone, PartialEq)]
pub struct InputStorePaymentGiftPremiumConstructor {
    /// Field `user_id`.
    pub user_id: crate::generated::types::InputUser,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
}
impl std::fmt::Debug for InputStorePaymentGiftPremiumConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStorePaymentGiftPremiumConstructor")
            .field("user_id", &self.user_id)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .finish()
    }
}
impl InputStorePaymentGiftPremiumConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x616f7fe8;
}
impl crate::Serialize for InputStorePaymentGiftPremiumConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.currency.serialize(out);
        self.amount.serialize(out);
    }
}
impl crate::Deserialize for InputStorePaymentGiftPremiumConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let user_id = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, currency, amount })
    }
}
/// `inputStorePaymentPremiumGiftCode` combinator.
#[derive(Clone, PartialEq)]
pub struct InputStorePaymentPremiumGiftCodeConstructor {
    /// Field `users`.
    pub users: Vec<crate::generated::types::InputUser>,
    /// Field `boost_peer`.
    pub boost_peer: Option<crate::generated::types::InputPeer>,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
    /// Field `message`.
    pub message: Option<crate::generated::types::TextWithEntities>,
}
impl std::fmt::Debug for InputStorePaymentPremiumGiftCodeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStorePaymentPremiumGiftCodeConstructor")
            .field("users", &self.users)
            .field("boost_peer", &self.boost_peer)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .field("message", &self.message)
            .finish()
    }
}
impl InputStorePaymentPremiumGiftCodeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfb790393;
}
impl crate::Serialize for InputStorePaymentPremiumGiftCodeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.boost_peer.is_some() { 1u32 << 0 } else { 0 } | if self.message.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.users.serialize(out);
        if let Some(v) = &self.boost_peer {
            v.serialize(out);
        }
        self.currency.serialize(out);
        self.amount.serialize(out);
        if let Some(v) = &self.message {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputStorePaymentPremiumGiftCodeConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let users = <Vec<crate::generated::types::InputUser>>::deserialize_depth(input, depth)?;
        let boost_peer = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputPeer>::deserialize_depth(input, depth)?) } else { None };
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        let message = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { users, boost_peer, currency, amount, message })
    }
}
/// `inputStorePaymentPremiumGiveaway` combinator.
#[derive(Clone, PartialEq)]
pub struct InputStorePaymentPremiumGiveawayConstructor {
    /// Field `only_new_subscribers`.
    pub only_new_subscribers: bool,
    /// Field `winners_are_visible`.
    pub winners_are_visible: bool,
    /// Field `boost_peer`.
    pub boost_peer: crate::generated::types::InputPeer,
    /// Field `additional_peers`.
    pub additional_peers: Option<Vec<crate::generated::types::InputPeer>>,
    /// Field `countries_iso2`.
    pub countries_iso2: Option<Vec<crate::ByteString>>,
    /// Field `prize_description`.
    pub prize_description: Option<crate::ByteString>,
    /// Field `random_id`.
    pub random_id: i64,
    /// Field `until_date`.
    pub until_date: i32,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
}
impl std::fmt::Debug for InputStorePaymentPremiumGiveawayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStorePaymentPremiumGiveawayConstructor")
            .field("only_new_subscribers", &self.only_new_subscribers)
            .field("winners_are_visible", &self.winners_are_visible)
            .field("boost_peer", &self.boost_peer)
            .field("additional_peers", &self.additional_peers)
            .field("countries_iso2", &self.countries_iso2)
            .field("prize_description", &self.prize_description)
            .field("random_id", &self.random_id)
            .field("until_date", &self.until_date)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .finish()
    }
}
impl InputStorePaymentPremiumGiveawayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x160544ca;
}
impl crate::Serialize for InputStorePaymentPremiumGiveawayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.only_new_subscribers { 1u32 << 0 } else { 0 } | if self.winners_are_visible { 1u32 << 3 } else { 0 } | if self.additional_peers.is_some() { 1u32 << 1 } else { 0 } | if self.countries_iso2.is_some() { 1u32 << 2 } else { 0 } | if self.prize_description.is_some() { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.boost_peer.serialize(out);
        if let Some(v) = &self.additional_peers {
            v.serialize(out);
        }
        if let Some(v) = &self.countries_iso2 {
            v.serialize(out);
        }
        if let Some(v) = &self.prize_description {
            v.serialize(out);
        }
        self.random_id.serialize(out);
        self.until_date.serialize(out);
        self.currency.serialize(out);
        self.amount.serialize(out);
    }
}
impl crate::Deserialize for InputStorePaymentPremiumGiveawayConstructor {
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
        if flags & !0x0000001f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000001f)); }
        let only_new_subscribers = flags & (1u32 << 0) != 0;
        let winners_are_visible = flags & (1u32 << 3) != 0;
        let boost_peer = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        let additional_peers = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::InputPeer>>::deserialize_depth(input, depth)?) } else { None };
        let countries_iso2 = if flags & (1u32 << 2) != 0 { Some(<Vec<crate::ByteString>>::deserialize_depth(input, depth)?) } else { None };
        let prize_description = if flags & (1u32 << 4) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let random_id = <i64>::deserialize_depth(input, depth)?;
        let until_date = <i32>::deserialize_depth(input, depth)?;
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { only_new_subscribers, winners_are_visible, boost_peer, additional_peers, countries_iso2, prize_description, random_id, until_date, currency, amount })
    }
}
/// `inputStorePaymentStarsTopup` combinator.
#[derive(Clone, PartialEq)]
pub struct InputStorePaymentStarsTopupConstructor {
    /// Field `stars`.
    pub stars: i64,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
    /// Field `spend_purpose_peer`.
    pub spend_purpose_peer: Option<crate::generated::types::InputPeer>,
}
impl std::fmt::Debug for InputStorePaymentStarsTopupConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStorePaymentStarsTopupConstructor")
            .field("stars", &self.stars)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .field("spend_purpose_peer", &self.spend_purpose_peer)
            .finish()
    }
}
impl InputStorePaymentStarsTopupConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf9a2a6cb;
}
impl crate::Serialize for InputStorePaymentStarsTopupConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.spend_purpose_peer.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.stars.serialize(out);
        self.currency.serialize(out);
        self.amount.serialize(out);
        if let Some(v) = &self.spend_purpose_peer {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputStorePaymentStarsTopupConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let stars = <i64>::deserialize_depth(input, depth)?;
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        let spend_purpose_peer = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputPeer>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { stars, currency, amount, spend_purpose_peer })
    }
}
/// `inputStorePaymentStarsGift` combinator.
#[derive(Clone, PartialEq)]
pub struct InputStorePaymentStarsGiftConstructor {
    /// Field `user_id`.
    pub user_id: crate::generated::types::InputUser,
    /// Field `stars`.
    pub stars: i64,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
}
impl std::fmt::Debug for InputStorePaymentStarsGiftConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStorePaymentStarsGiftConstructor")
            .field("user_id", &self.user_id)
            .field("stars", &self.stars)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .finish()
    }
}
impl InputStorePaymentStarsGiftConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1d741ef7;
}
impl crate::Serialize for InputStorePaymentStarsGiftConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.stars.serialize(out);
        self.currency.serialize(out);
        self.amount.serialize(out);
    }
}
impl crate::Deserialize for InputStorePaymentStarsGiftConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let user_id = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        let stars = <i64>::deserialize_depth(input, depth)?;
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, stars, currency, amount })
    }
}
/// `inputStorePaymentStarsGiveaway` combinator.
#[derive(Clone, PartialEq)]
pub struct InputStorePaymentStarsGiveawayConstructor {
    /// Field `only_new_subscribers`.
    pub only_new_subscribers: bool,
    /// Field `winners_are_visible`.
    pub winners_are_visible: bool,
    /// Field `stars`.
    pub stars: i64,
    /// Field `boost_peer`.
    pub boost_peer: crate::generated::types::InputPeer,
    /// Field `additional_peers`.
    pub additional_peers: Option<Vec<crate::generated::types::InputPeer>>,
    /// Field `countries_iso2`.
    pub countries_iso2: Option<Vec<crate::ByteString>>,
    /// Field `prize_description`.
    pub prize_description: Option<crate::ByteString>,
    /// Field `random_id`.
    pub random_id: i64,
    /// Field `until_date`.
    pub until_date: i32,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
    /// Field `users`.
    pub users: i32,
}
impl std::fmt::Debug for InputStorePaymentStarsGiveawayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStorePaymentStarsGiveawayConstructor")
            .field("only_new_subscribers", &self.only_new_subscribers)
            .field("winners_are_visible", &self.winners_are_visible)
            .field("stars", &self.stars)
            .field("boost_peer", &self.boost_peer)
            .field("additional_peers", &self.additional_peers)
            .field("countries_iso2", &self.countries_iso2)
            .field("prize_description", &self.prize_description)
            .field("random_id", &self.random_id)
            .field("until_date", &self.until_date)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .field("users", &self.users)
            .finish()
    }
}
impl InputStorePaymentStarsGiveawayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x751f08fa;
}
impl crate::Serialize for InputStorePaymentStarsGiveawayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.only_new_subscribers { 1u32 << 0 } else { 0 } | if self.winners_are_visible { 1u32 << 3 } else { 0 } | if self.additional_peers.is_some() { 1u32 << 1 } else { 0 } | if self.countries_iso2.is_some() { 1u32 << 2 } else { 0 } | if self.prize_description.is_some() { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.stars.serialize(out);
        self.boost_peer.serialize(out);
        if let Some(v) = &self.additional_peers {
            v.serialize(out);
        }
        if let Some(v) = &self.countries_iso2 {
            v.serialize(out);
        }
        if let Some(v) = &self.prize_description {
            v.serialize(out);
        }
        self.random_id.serialize(out);
        self.until_date.serialize(out);
        self.currency.serialize(out);
        self.amount.serialize(out);
        self.users.serialize(out);
    }
}
impl crate::Deserialize for InputStorePaymentStarsGiveawayConstructor {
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
        if flags & !0x0000001f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000001f)); }
        let only_new_subscribers = flags & (1u32 << 0) != 0;
        let winners_are_visible = flags & (1u32 << 3) != 0;
        let stars = <i64>::deserialize_depth(input, depth)?;
        let boost_peer = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        let additional_peers = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::InputPeer>>::deserialize_depth(input, depth)?) } else { None };
        let countries_iso2 = if flags & (1u32 << 2) != 0 { Some(<Vec<crate::ByteString>>::deserialize_depth(input, depth)?) } else { None };
        let prize_description = if flags & (1u32 << 4) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let random_id = <i64>::deserialize_depth(input, depth)?;
        let until_date = <i32>::deserialize_depth(input, depth)?;
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        let users = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { only_new_subscribers, winners_are_visible, stars, boost_peer, additional_peers, countries_iso2, prize_description, random_id, until_date, currency, amount, users })
    }
}
/// `inputStorePaymentAuthCode` combinator.
#[derive(Clone, PartialEq)]
pub struct InputStorePaymentAuthCodeConstructor {
    /// Field `restore`.
    pub restore: bool,
    /// Field `phone_number`.
    pub phone_number: crate::ByteString,
    /// Field `phone_code_hash`.
    pub phone_code_hash: crate::ByteString,
    /// Field `premium_days`.
    pub premium_days: i32,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
}
impl std::fmt::Debug for InputStorePaymentAuthCodeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStorePaymentAuthCodeConstructor")
            .field("restore", &self.restore)
            .field("phone_number", &self.phone_number)
            .field("phone_code_hash", &format_args!("<redacted>"))
            .field("premium_days", &self.premium_days)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .finish()
    }
}
impl InputStorePaymentAuthCodeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3fc18057;
}
impl crate::Serialize for InputStorePaymentAuthCodeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.restore { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.phone_number.serialize(out);
        self.phone_code_hash.serialize(out);
        self.premium_days.serialize(out);
        self.currency.serialize(out);
        self.amount.serialize(out);
    }
}
impl crate::Deserialize for InputStorePaymentAuthCodeConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let restore = flags & (1u32 << 0) != 0;
        let phone_number = <crate::ByteString>::deserialize_depth(input, depth)?;
        let phone_code_hash = <crate::ByteString>::deserialize_depth(input, depth)?;
        let premium_days = <i32>::deserialize_depth(input, depth)?;
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { restore, phone_number, phone_code_hash, premium_days, currency, amount })
    }
}
/// `paymentFormMethod` combinator.
#[derive(Clone, PartialEq)]
pub struct PaymentFormMethodConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `title`.
    pub title: crate::ByteString,
}
impl std::fmt::Debug for PaymentFormMethodConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PaymentFormMethodConstructor")
            .field("url", &self.url)
            .field("title", &self.title)
            .finish()
    }
}
impl PaymentFormMethodConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x88f8f21b;
}
impl crate::Serialize for PaymentFormMethodConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.title.serialize(out);
    }
}
impl crate::Deserialize for PaymentFormMethodConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { url, title })
    }
}
/// `emojiStatusEmpty` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiStatusEmptyConstructor {
}
impl std::fmt::Debug for EmojiStatusEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiStatusEmptyConstructor")
            .finish()
    }
}
impl EmojiStatusEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2de11aae;
}
impl crate::Serialize for EmojiStatusEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for EmojiStatusEmptyConstructor {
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
/// `emojiStatus` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiStatusConstructor {
    /// Field `document_id`.
    pub document_id: i64,
    /// Field `until`.
    pub until: Option<i32>,
}
impl std::fmt::Debug for EmojiStatusConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiStatusConstructor")
            .field("document_id", &self.document_id)
            .field("until", &self.until)
            .finish()
    }
}
impl EmojiStatusConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe7ff068a;
}
impl crate::Serialize for EmojiStatusConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.until.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.document_id.serialize(out);
        if let Some(v) = &self.until {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for EmojiStatusConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let document_id = <i64>::deserialize_depth(input, depth)?;
        let until = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { document_id, until })
    }
}
/// `emojiStatusCollectible` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiStatusCollectibleConstructor {
    /// Field `collectible_id`.
    pub collectible_id: i64,
    /// Field `document_id`.
    pub document_id: i64,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `slug`.
    pub slug: crate::ByteString,
    /// Field `pattern_document_id`.
    pub pattern_document_id: i64,
    /// Field `center_color`.
    pub center_color: i32,
    /// Field `edge_color`.
    pub edge_color: i32,
    /// Field `pattern_color`.
    pub pattern_color: i32,
    /// Field `text_color`.
    pub text_color: i32,
    /// Field `until`.
    pub until: Option<i32>,
}
impl std::fmt::Debug for EmojiStatusCollectibleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiStatusCollectibleConstructor")
            .field("collectible_id", &self.collectible_id)
            .field("document_id", &self.document_id)
            .field("title", &self.title)
            .field("slug", &self.slug)
            .field("pattern_document_id", &self.pattern_document_id)
            .field("center_color", &self.center_color)
            .field("edge_color", &self.edge_color)
            .field("pattern_color", &self.pattern_color)
            .field("text_color", &self.text_color)
            .field("until", &self.until)
            .finish()
    }
}
impl EmojiStatusCollectibleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7184603b;
}
impl crate::Serialize for EmojiStatusCollectibleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.until.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.collectible_id.serialize(out);
        self.document_id.serialize(out);
        self.title.serialize(out);
        self.slug.serialize(out);
        self.pattern_document_id.serialize(out);
        self.center_color.serialize(out);
        self.edge_color.serialize(out);
        self.pattern_color.serialize(out);
        self.text_color.serialize(out);
        if let Some(v) = &self.until {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for EmojiStatusCollectibleConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let collectible_id = <i64>::deserialize_depth(input, depth)?;
        let document_id = <i64>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let slug = <crate::ByteString>::deserialize_depth(input, depth)?;
        let pattern_document_id = <i64>::deserialize_depth(input, depth)?;
        let center_color = <i32>::deserialize_depth(input, depth)?;
        let edge_color = <i32>::deserialize_depth(input, depth)?;
        let pattern_color = <i32>::deserialize_depth(input, depth)?;
        let text_color = <i32>::deserialize_depth(input, depth)?;
        let until = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { collectible_id, document_id, title, slug, pattern_document_id, center_color, edge_color, pattern_color, text_color, until })
    }
}
/// `inputEmojiStatusCollectible` combinator.
#[derive(Clone, PartialEq)]
pub struct InputEmojiStatusCollectibleConstructor {
    /// Field `collectible_id`.
    pub collectible_id: i64,
    /// Field `until`.
    pub until: Option<i32>,
}
impl std::fmt::Debug for InputEmojiStatusCollectibleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputEmojiStatusCollectibleConstructor")
            .field("collectible_id", &self.collectible_id)
            .field("until", &self.until)
            .finish()
    }
}
impl InputEmojiStatusCollectibleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x07141dbf;
}
impl crate::Serialize for InputEmojiStatusCollectibleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.until.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.collectible_id.serialize(out);
        if let Some(v) = &self.until {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputEmojiStatusCollectibleConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let collectible_id = <i64>::deserialize_depth(input, depth)?;
        let until = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { collectible_id, until })
    }
}
/// `reactionEmpty` combinator.
#[derive(Clone, PartialEq)]
pub struct ReactionEmptyConstructor {
}
impl std::fmt::Debug for ReactionEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReactionEmptyConstructor")
            .finish()
    }
}
impl ReactionEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x79f5d419;
}
impl crate::Serialize for ReactionEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ReactionEmptyConstructor {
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
/// `reactionEmoji` combinator.
#[derive(Clone, PartialEq)]
pub struct ReactionEmojiConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
}
impl std::fmt::Debug for ReactionEmojiConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReactionEmojiConstructor")
            .field("emoticon", &self.emoticon)
            .finish()
    }
}
impl ReactionEmojiConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1b2286b8;
}
impl crate::Serialize for ReactionEmojiConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.emoticon.serialize(out);
    }
}
impl crate::Deserialize for ReactionEmojiConstructor {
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
/// `reactionCustomEmoji` combinator.
#[derive(Clone, PartialEq)]
pub struct ReactionCustomEmojiConstructor {
    /// Field `document_id`.
    pub document_id: i64,
}
impl std::fmt::Debug for ReactionCustomEmojiConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReactionCustomEmojiConstructor")
            .field("document_id", &self.document_id)
            .finish()
    }
}
impl ReactionCustomEmojiConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8935fc73;
}
impl crate::Serialize for ReactionCustomEmojiConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.document_id.serialize(out);
    }
}
impl crate::Deserialize for ReactionCustomEmojiConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let document_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { document_id })
    }
}
/// `reactionPaid` combinator.
#[derive(Clone, PartialEq)]
pub struct ReactionPaidConstructor {
}
impl std::fmt::Debug for ReactionPaidConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReactionPaidConstructor")
            .finish()
    }
}
impl ReactionPaidConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x523da4eb;
}
impl crate::Serialize for ReactionPaidConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ReactionPaidConstructor {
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
/// `chatReactionsNone` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatReactionsNoneConstructor {
}
impl std::fmt::Debug for ChatReactionsNoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatReactionsNoneConstructor")
            .finish()
    }
}
impl ChatReactionsNoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xeafc32bc;
}
impl crate::Serialize for ChatReactionsNoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ChatReactionsNoneConstructor {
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
/// `chatReactionsAll` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatReactionsAllConstructor {
    /// Field `allow_custom`.
    pub allow_custom: bool,
}
impl std::fmt::Debug for ChatReactionsAllConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatReactionsAllConstructor")
            .field("allow_custom", &self.allow_custom)
            .finish()
    }
}
impl ChatReactionsAllConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x52928bca;
}
impl crate::Serialize for ChatReactionsAllConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.allow_custom { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
    }
}
impl crate::Deserialize for ChatReactionsAllConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let allow_custom = flags & (1u32 << 0) != 0;
        Ok(Self { allow_custom })
    }
}
/// `chatReactionsSome` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatReactionsSomeConstructor {
    /// Field `reactions`.
    pub reactions: Vec<crate::generated::types::Reaction>,
}
impl std::fmt::Debug for ChatReactionsSomeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatReactionsSomeConstructor")
            .field("reactions", &self.reactions)
            .finish()
    }
}
impl ChatReactionsSomeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x661d4037;
}
impl crate::Serialize for ChatReactionsSomeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.reactions.serialize(out);
    }
}
impl crate::Deserialize for ChatReactionsSomeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let reactions = <Vec<crate::generated::types::Reaction>>::deserialize_depth(input, depth)?;
        Ok(Self { reactions })
    }
}
/// `emailVerifyPurposeLoginSetup` combinator.
#[derive(Clone, PartialEq)]
pub struct EmailVerifyPurposeLoginSetupConstructor {
    /// Field `phone_number`.
    pub phone_number: crate::ByteString,
    /// Field `phone_code_hash`.
    pub phone_code_hash: crate::ByteString,
}
impl std::fmt::Debug for EmailVerifyPurposeLoginSetupConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmailVerifyPurposeLoginSetupConstructor")
            .field("phone_number", &self.phone_number)
            .field("phone_code_hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl EmailVerifyPurposeLoginSetupConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4345be73;
}
impl crate::Serialize for EmailVerifyPurposeLoginSetupConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.phone_number.serialize(out);
        self.phone_code_hash.serialize(out);
    }
}
impl crate::Deserialize for EmailVerifyPurposeLoginSetupConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let phone_number = <crate::ByteString>::deserialize_depth(input, depth)?;
        let phone_code_hash = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { phone_number, phone_code_hash })
    }
}
/// `emailVerifyPurposeLoginChange` combinator.
#[derive(Clone, PartialEq)]
pub struct EmailVerifyPurposeLoginChangeConstructor {
}
impl std::fmt::Debug for EmailVerifyPurposeLoginChangeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmailVerifyPurposeLoginChangeConstructor")
            .finish()
    }
}
impl EmailVerifyPurposeLoginChangeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x527d22eb;
}
impl crate::Serialize for EmailVerifyPurposeLoginChangeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for EmailVerifyPurposeLoginChangeConstructor {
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
/// `emailVerifyPurposePassport` combinator.
#[derive(Clone, PartialEq)]
pub struct EmailVerifyPurposePassportConstructor {
}
impl std::fmt::Debug for EmailVerifyPurposePassportConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmailVerifyPurposePassportConstructor")
            .finish()
    }
}
impl EmailVerifyPurposePassportConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbbf51685;
}
impl crate::Serialize for EmailVerifyPurposePassportConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for EmailVerifyPurposePassportConstructor {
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
/// `emailVerificationCode` combinator.
#[derive(Clone, PartialEq)]
pub struct EmailVerificationCodeConstructor {
    /// Field `code`.
    pub code: crate::ByteString,
}
impl std::fmt::Debug for EmailVerificationCodeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmailVerificationCodeConstructor")
            .field("code", &format_args!("<redacted>"))
            .finish()
    }
}
impl EmailVerificationCodeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x922e55a9;
}
impl crate::Serialize for EmailVerificationCodeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.code.serialize(out);
    }
}
impl crate::Deserialize for EmailVerificationCodeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let code = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { code })
    }
}
/// `emailVerificationGoogle` combinator.
#[derive(Clone, PartialEq)]
pub struct EmailVerificationGoogleConstructor {
    /// Field `token`.
    pub token: crate::ByteString,
}
impl std::fmt::Debug for EmailVerificationGoogleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmailVerificationGoogleConstructor")
            .field("token", &format_args!("<redacted>"))
            .finish()
    }
}
impl EmailVerificationGoogleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdb909ec2;
}
impl crate::Serialize for EmailVerificationGoogleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.token.serialize(out);
    }
}
impl crate::Deserialize for EmailVerificationGoogleConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let token = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { token })
    }
}
/// `emailVerificationApple` combinator.
#[derive(Clone, PartialEq)]
pub struct EmailVerificationAppleConstructor {
    /// Field `token`.
    pub token: crate::ByteString,
}
impl std::fmt::Debug for EmailVerificationAppleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmailVerificationAppleConstructor")
            .field("token", &format_args!("<redacted>"))
            .finish()
    }
}
impl EmailVerificationAppleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x96d074fd;
}
impl crate::Serialize for EmailVerificationAppleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.token.serialize(out);
    }
}
impl crate::Deserialize for EmailVerificationAppleConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let token = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { token })
    }
}
/// `premiumSubscriptionOption` combinator.
#[derive(Clone, PartialEq)]
pub struct PremiumSubscriptionOptionConstructor {
    /// Field `current`.
    pub current: bool,
    /// Field `can_purchase_upgrade`.
    pub can_purchase_upgrade: bool,
    /// Field `transaction`.
    pub transaction: Option<crate::ByteString>,
    /// Field `months`.
    pub months: i32,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
    /// Field `bot_url`.
    pub bot_url: crate::ByteString,
    /// Field `store_product`.
    pub store_product: Option<crate::ByteString>,
}
impl std::fmt::Debug for PremiumSubscriptionOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PremiumSubscriptionOptionConstructor")
            .field("current", &self.current)
            .field("can_purchase_upgrade", &self.can_purchase_upgrade)
            .field("transaction", &self.transaction)
            .field("months", &self.months)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .field("bot_url", &self.bot_url)
            .field("store_product", &self.store_product)
            .finish()
    }
}
impl PremiumSubscriptionOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5f2d1df2;
}
impl crate::Serialize for PremiumSubscriptionOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.current { 1u32 << 1 } else { 0 } | if self.can_purchase_upgrade { 1u32 << 2 } else { 0 } | if self.transaction.is_some() { 1u32 << 3 } else { 0 } | if self.store_product.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.transaction {
            v.serialize(out);
        }
        self.months.serialize(out);
        self.currency.serialize(out);
        self.amount.serialize(out);
        self.bot_url.serialize(out);
        if let Some(v) = &self.store_product {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PremiumSubscriptionOptionConstructor {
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let current = flags & (1u32 << 1) != 0;
        let can_purchase_upgrade = flags & (1u32 << 2) != 0;
        let transaction = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let months = <i32>::deserialize_depth(input, depth)?;
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        let bot_url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let store_product = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { current, can_purchase_upgrade, transaction, months, currency, amount, bot_url, store_product })
    }
}
/// `sendAsPeer` combinator.
#[derive(Clone, PartialEq)]
pub struct SendAsPeerConstructor {
    /// Field `premium_required`.
    pub premium_required: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
}
impl std::fmt::Debug for SendAsPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendAsPeerConstructor")
            .field("premium_required", &self.premium_required)
            .field("peer", &self.peer)
            .finish()
    }
}
impl SendAsPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb81c7034;
}
impl crate::Serialize for SendAsPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.premium_required { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
    }
}
impl crate::Deserialize for SendAsPeerConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let premium_required = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        Ok(Self { premium_required, peer })
    }
}
/// Fields sharing bit 0 of `flags` in `messageExtendedMediaPreview`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct MessageExtendedMediaPreviewConstructorFlags0 {
    /// Field `w`.
    pub w: i32,
    /// Field `h`.
    pub h: i32,
}
impl std::fmt::Debug for MessageExtendedMediaPreviewConstructorFlags0 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageExtendedMediaPreviewConstructorFlags0")
            .field("w", &self.w)
            .field("h", &self.h)
            .finish()
    }
}
/// `messageExtendedMediaPreview` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageExtendedMediaPreviewConstructor {
    /// Shared-bit group for bit 0 of `flags`.
    pub flags_bit0: Option<MessageExtendedMediaPreviewConstructorFlags0>,
    /// Field `thumb`.
    pub thumb: Option<crate::generated::types::PhotoSize>,
    /// Field `video_duration`.
    pub video_duration: Option<i32>,
}
impl std::fmt::Debug for MessageExtendedMediaPreviewConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageExtendedMediaPreviewConstructor")
            .field("flags_bit0", &self.flags_bit0)
            .field("thumb", &self.thumb)
            .field("video_duration", &self.video_duration)
            .finish()
    }
}
impl MessageExtendedMediaPreviewConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xad628cc8;
}
impl crate::Serialize for MessageExtendedMediaPreviewConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.flags_bit0.is_some() { 1u32 << 0 } else { 0 } | if self.thumb.is_some() { 1u32 << 1 } else { 0 } | if self.video_duration.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(g) = &self.flags_bit0 {
            g.w.serialize(out);
        }
        if let Some(g) = &self.flags_bit0 {
            g.h.serialize(out);
        }
        if let Some(v) = &self.thumb {
            v.serialize(out);
        }
        if let Some(v) = &self.video_duration {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for MessageExtendedMediaPreviewConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let w = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let h = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let thumb = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::PhotoSize>::deserialize_depth(input, depth)?) } else { None };
        let video_duration = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags_bit0: match (w, h) { (Some(w), Some(h)) => Some(MessageExtendedMediaPreviewConstructorFlags0 { w, h }), _ => None }, thumb, video_duration })
    }
}
/// `messageExtendedMedia` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageExtendedMediaConstructor {
    /// Field `media`.
    pub media: crate::generated::types::MessageMedia,
}
impl std::fmt::Debug for MessageExtendedMediaConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageExtendedMediaConstructor")
            .field("media", &self.media)
            .finish()
    }
}
impl MessageExtendedMediaConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xee479c64;
}
impl crate::Serialize for MessageExtendedMediaConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.media.serialize(out);
    }
}
impl crate::Deserialize for MessageExtendedMediaConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let media = <crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?;
        Ok(Self { media })
    }
}
/// `stickerKeyword` combinator.
#[derive(Clone, PartialEq)]
pub struct StickerKeywordConstructor {
    /// Field `document_id`.
    pub document_id: i64,
    /// Field `keyword`.
    pub keyword: Vec<crate::ByteString>,
}
impl std::fmt::Debug for StickerKeywordConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StickerKeywordConstructor")
            .field("document_id", &self.document_id)
            .field("keyword", &format_args!("<redacted>"))
            .finish()
    }
}
impl StickerKeywordConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfcfeb29c;
}
impl crate::Serialize for StickerKeywordConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.document_id.serialize(out);
        self.keyword.serialize(out);
    }
}
impl crate::Deserialize for StickerKeywordConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let document_id = <i64>::deserialize_depth(input, depth)?;
        let keyword = <Vec<crate::ByteString>>::deserialize_depth(input, depth)?;
        Ok(Self { document_id, keyword })
    }
}
/// `username` combinator.
#[derive(Clone, PartialEq)]
pub struct UsernameConstructor {
    /// Field `editable`.
    pub editable: bool,
    /// Field `active`.
    pub active: bool,
    /// Field `username`.
    pub username: crate::ByteString,
}
impl std::fmt::Debug for UsernameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UsernameConstructor")
            .field("editable", &self.editable)
            .field("active", &self.active)
            .field("username", &self.username)
            .finish()
    }
}
impl UsernameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb4073647;
}
impl crate::Serialize for UsernameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.editable { 1u32 << 0 } else { 0 } | if self.active { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.username.serialize(out);
    }
}
impl crate::Deserialize for UsernameConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let editable = flags & (1u32 << 0) != 0;
        let active = flags & (1u32 << 1) != 0;
        let username = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { editable, active, username })
    }
}
/// `forumTopicDeleted` combinator.
#[derive(Clone, PartialEq)]
pub struct ForumTopicDeletedConstructor {
    /// Field `id`.
    pub id: i32,
}
impl std::fmt::Debug for ForumTopicDeletedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ForumTopicDeletedConstructor")
            .field("id", &self.id)
            .finish()
    }
}
impl ForumTopicDeletedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x023f109b;
}
impl crate::Serialize for ForumTopicDeletedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
    }
}
impl crate::Deserialize for ForumTopicDeletedConstructor {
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
/// `forumTopic` combinator.
#[derive(Clone, PartialEq)]
pub struct ForumTopicConstructor {
    /// Field `my`.
    pub my: bool,
    /// Field `closed`.
    pub closed: bool,
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `short`.
    pub short: bool,
    /// Field `hidden`.
    pub hidden: bool,
    /// Field `title_missing`.
    pub title_missing: bool,
    /// Field `id`.
    pub id: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `icon_color`.
    pub icon_color: i32,
    /// Field `icon_emoji_id`.
    pub icon_emoji_id: Option<i64>,
    /// Field `top_message`.
    pub top_message: i32,
    /// Field `read_inbox_max_id`.
    pub read_inbox_max_id: i32,
    /// Field `read_outbox_max_id`.
    pub read_outbox_max_id: i32,
    /// Field `unread_count`.
    pub unread_count: i32,
    /// Field `unread_mentions_count`.
    pub unread_mentions_count: i32,
    /// Field `unread_reactions_count`.
    pub unread_reactions_count: i32,
    /// Field `unread_poll_votes_count`.
    pub unread_poll_votes_count: i32,
    /// Field `from_id`.
    pub from_id: crate::generated::types::Peer,
    /// Field `notify_settings`.
    pub notify_settings: crate::generated::types::PeerNotifySettings,
    /// Field `draft`.
    pub draft: Option<crate::generated::types::DraftMessage>,
}
impl std::fmt::Debug for ForumTopicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ForumTopicConstructor")
            .field("my", &self.my)
            .field("closed", &self.closed)
            .field("pinned", &self.pinned)
            .field("short", &self.short)
            .field("hidden", &self.hidden)
            .field("title_missing", &self.title_missing)
            .field("id", &self.id)
            .field("date", &self.date)
            .field("peer", &self.peer)
            .field("title", &self.title)
            .field("icon_color", &self.icon_color)
            .field("icon_emoji_id", &self.icon_emoji_id)
            .field("top_message", &self.top_message)
            .field("read_inbox_max_id", &self.read_inbox_max_id)
            .field("read_outbox_max_id", &self.read_outbox_max_id)
            .field("unread_count", &self.unread_count)
            .field("unread_mentions_count", &self.unread_mentions_count)
            .field("unread_reactions_count", &self.unread_reactions_count)
            .field("unread_poll_votes_count", &self.unread_poll_votes_count)
            .field("from_id", &self.from_id)
            .field("notify_settings", &self.notify_settings)
            .field("draft", &self.draft)
            .finish()
    }
}
impl ForumTopicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfcdad815;
}
impl crate::Serialize for ForumTopicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.my { 1u32 << 1 } else { 0 } | if self.closed { 1u32 << 2 } else { 0 } | if self.pinned { 1u32 << 3 } else { 0 } | if self.short { 1u32 << 5 } else { 0 } | if self.hidden { 1u32 << 6 } else { 0 } | if self.title_missing { 1u32 << 7 } else { 0 } | if self.icon_emoji_id.is_some() { 1u32 << 0 } else { 0 } | if self.draft.is_some() { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.date.serialize(out);
        self.peer.serialize(out);
        self.title.serialize(out);
        self.icon_color.serialize(out);
        if let Some(v) = &self.icon_emoji_id {
            v.serialize(out);
        }
        self.top_message.serialize(out);
        self.read_inbox_max_id.serialize(out);
        self.read_outbox_max_id.serialize(out);
        self.unread_count.serialize(out);
        self.unread_mentions_count.serialize(out);
        self.unread_reactions_count.serialize(out);
        self.unread_poll_votes_count.serialize(out);
        self.from_id.serialize(out);
        self.notify_settings.serialize(out);
        if let Some(v) = &self.draft {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ForumTopicConstructor {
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
        if flags & !0x000000ff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000000ff)); }
        let my = flags & (1u32 << 1) != 0;
        let closed = flags & (1u32 << 2) != 0;
        let pinned = flags & (1u32 << 3) != 0;
        let short = flags & (1u32 << 5) != 0;
        let hidden = flags & (1u32 << 6) != 0;
        let title_missing = flags & (1u32 << 7) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let icon_color = <i32>::deserialize_depth(input, depth)?;
        let icon_emoji_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let top_message = <i32>::deserialize_depth(input, depth)?;
        let read_inbox_max_id = <i32>::deserialize_depth(input, depth)?;
        let read_outbox_max_id = <i32>::deserialize_depth(input, depth)?;
        let unread_count = <i32>::deserialize_depth(input, depth)?;
        let unread_mentions_count = <i32>::deserialize_depth(input, depth)?;
        let unread_reactions_count = <i32>::deserialize_depth(input, depth)?;
        let unread_poll_votes_count = <i32>::deserialize_depth(input, depth)?;
        let from_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let notify_settings = <crate::generated::types::PeerNotifySettings>::deserialize_depth(input, depth)?;
        let draft = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::DraftMessage>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { my, closed, pinned, short, hidden, title_missing, id, date, peer, title, icon_color, icon_emoji_id, top_message, read_inbox_max_id, read_outbox_max_id, unread_count, unread_mentions_count, unread_reactions_count, unread_poll_votes_count, from_id, notify_settings, draft })
    }
}
/// `defaultHistoryTTL` combinator.
#[derive(Clone, PartialEq)]
pub struct DefaultHistoryTTLConstructor {
    /// Field `period`.
    pub period: i32,
}
impl std::fmt::Debug for DefaultHistoryTTLConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DefaultHistoryTTLConstructor")
            .field("period", &self.period)
            .finish()
    }
}
impl DefaultHistoryTTLConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x43b46b20;
}
impl crate::Serialize for DefaultHistoryTTLConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.period.serialize(out);
    }
}
impl crate::Deserialize for DefaultHistoryTTLConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let period = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { period })
    }
}
/// `exportedContactToken` combinator.
#[derive(Clone, PartialEq)]
pub struct ExportedContactTokenConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `expires`.
    pub expires: i32,
}
impl std::fmt::Debug for ExportedContactTokenConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExportedContactTokenConstructor")
            .field("url", &self.url)
            .field("expires", &self.expires)
            .finish()
    }
}
impl ExportedContactTokenConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x41bf109b;
}
impl crate::Serialize for ExportedContactTokenConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.expires.serialize(out);
    }
}
impl crate::Deserialize for ExportedContactTokenConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let expires = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { url, expires })
    }
}
/// `requestPeerTypeUser` combinator.
#[derive(Clone, PartialEq)]
pub struct RequestPeerTypeUserConstructor {
    /// Field `bot`.
    pub bot: Option<crate::generated::types::Bool>,
    /// Field `premium`.
    pub premium: Option<crate::generated::types::Bool>,
}
impl std::fmt::Debug for RequestPeerTypeUserConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequestPeerTypeUserConstructor")
            .field("bot", &self.bot)
            .field("premium", &self.premium)
            .finish()
    }
}
impl RequestPeerTypeUserConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5f3b8a00;
}
impl crate::Serialize for RequestPeerTypeUserConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.bot.is_some() { 1u32 << 0 } else { 0 } | if self.premium.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.bot {
            v.serialize(out);
        }
        if let Some(v) = &self.premium {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for RequestPeerTypeUserConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let bot = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let premium = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { bot, premium })
    }
}
/// `requestPeerTypeChat` combinator.
#[derive(Clone, PartialEq)]
pub struct RequestPeerTypeChatConstructor {
    /// Field `creator`.
    pub creator: bool,
    /// Field `bot_participant`.
    pub bot_participant: bool,
    /// Field `has_username`.
    pub has_username: Option<crate::generated::types::Bool>,
    /// Field `forum`.
    pub forum: Option<crate::generated::types::Bool>,
    /// Field `user_admin_rights`.
    pub user_admin_rights: Option<crate::generated::types::ChatAdminRights>,
    /// Field `bot_admin_rights`.
    pub bot_admin_rights: Option<crate::generated::types::ChatAdminRights>,
}
impl std::fmt::Debug for RequestPeerTypeChatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequestPeerTypeChatConstructor")
            .field("creator", &self.creator)
            .field("bot_participant", &self.bot_participant)
            .field("has_username", &self.has_username)
            .field("forum", &self.forum)
            .field("user_admin_rights", &self.user_admin_rights)
            .field("bot_admin_rights", &self.bot_admin_rights)
            .finish()
    }
}
impl RequestPeerTypeChatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc9f06e1b;
}
impl crate::Serialize for RequestPeerTypeChatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.creator { 1u32 << 0 } else { 0 } | if self.bot_participant { 1u32 << 5 } else { 0 } | if self.has_username.is_some() { 1u32 << 3 } else { 0 } | if self.forum.is_some() { 1u32 << 4 } else { 0 } | if self.user_admin_rights.is_some() { 1u32 << 1 } else { 0 } | if self.bot_admin_rights.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.has_username {
            v.serialize(out);
        }
        if let Some(v) = &self.forum {
            v.serialize(out);
        }
        if let Some(v) = &self.user_admin_rights {
            v.serialize(out);
        }
        if let Some(v) = &self.bot_admin_rights {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for RequestPeerTypeChatConstructor {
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
        if flags & !0x0000003f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000003f)); }
        let creator = flags & (1u32 << 0) != 0;
        let bot_participant = flags & (1u32 << 5) != 0;
        let has_username = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let forum = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let user_admin_rights = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?) } else { None };
        let bot_admin_rights = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { creator, bot_participant, has_username, forum, user_admin_rights, bot_admin_rights })
    }
}
/// `requestPeerTypeBroadcast` combinator.
#[derive(Clone, PartialEq)]
pub struct RequestPeerTypeBroadcastConstructor {
    /// Field `creator`.
    pub creator: bool,
    /// Field `has_username`.
    pub has_username: Option<crate::generated::types::Bool>,
    /// Field `user_admin_rights`.
    pub user_admin_rights: Option<crate::generated::types::ChatAdminRights>,
    /// Field `bot_admin_rights`.
    pub bot_admin_rights: Option<crate::generated::types::ChatAdminRights>,
}
impl std::fmt::Debug for RequestPeerTypeBroadcastConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequestPeerTypeBroadcastConstructor")
            .field("creator", &self.creator)
            .field("has_username", &self.has_username)
            .field("user_admin_rights", &self.user_admin_rights)
            .field("bot_admin_rights", &self.bot_admin_rights)
            .finish()
    }
}
impl RequestPeerTypeBroadcastConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x339bef6c;
}
impl crate::Serialize for RequestPeerTypeBroadcastConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.creator { 1u32 << 0 } else { 0 } | if self.has_username.is_some() { 1u32 << 3 } else { 0 } | if self.user_admin_rights.is_some() { 1u32 << 1 } else { 0 } | if self.bot_admin_rights.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.has_username {
            v.serialize(out);
        }
        if let Some(v) = &self.user_admin_rights {
            v.serialize(out);
        }
        if let Some(v) = &self.bot_admin_rights {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for RequestPeerTypeBroadcastConstructor {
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let creator = flags & (1u32 << 0) != 0;
        let has_username = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let user_admin_rights = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?) } else { None };
        let bot_admin_rights = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { creator, has_username, user_admin_rights, bot_admin_rights })
    }
}
/// `requestPeerTypeCreateBot` combinator.
#[derive(Clone, PartialEq)]
pub struct RequestPeerTypeCreateBotConstructor {
    /// Field `bot_managed`.
    pub bot_managed: bool,
    /// Field `suggested_name`.
    pub suggested_name: Option<crate::ByteString>,
    /// Field `suggested_username`.
    pub suggested_username: Option<crate::ByteString>,
}
impl std::fmt::Debug for RequestPeerTypeCreateBotConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequestPeerTypeCreateBotConstructor")
            .field("bot_managed", &self.bot_managed)
            .field("suggested_name", &self.suggested_name)
            .field("suggested_username", &self.suggested_username)
            .finish()
    }
}
impl RequestPeerTypeCreateBotConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3e81e078;
}
impl crate::Serialize for RequestPeerTypeCreateBotConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.bot_managed { 1u32 << 0 } else { 0 } | if self.suggested_name.is_some() { 1u32 << 1 } else { 0 } | if self.suggested_username.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.suggested_name {
            v.serialize(out);
        }
        if let Some(v) = &self.suggested_username {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for RequestPeerTypeCreateBotConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let bot_managed = flags & (1u32 << 0) != 0;
        let suggested_name = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let suggested_username = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { bot_managed, suggested_name, suggested_username })
    }
}
/// `emojiListNotModified` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiListNotModifiedConstructor {
}
impl std::fmt::Debug for EmojiListNotModifiedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiListNotModifiedConstructor")
            .finish()
    }
}
impl EmojiListNotModifiedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x481eadfa;
}
impl crate::Serialize for EmojiListNotModifiedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for EmojiListNotModifiedConstructor {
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
/// `emojiList` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiListConstructor {
    /// Field `hash`.
    pub hash: i64,
    /// Field `document_id`.
    pub document_id: Vec<i64>,
}
impl std::fmt::Debug for EmojiListConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiListConstructor")
            .field("hash", &format_args!("<redacted>"))
            .field("document_id", &self.document_id)
            .finish()
    }
}
impl EmojiListConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7a1e11d1;
}
impl crate::Serialize for EmojiListConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.hash.serialize(out);
        self.document_id.serialize(out);
    }
}
impl crate::Deserialize for EmojiListConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let hash = <i64>::deserialize_depth(input, depth)?;
        let document_id = <Vec<i64>>::deserialize_depth(input, depth)?;
        Ok(Self { hash, document_id })
    }
}
/// `emojiGroup` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiGroupConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `icon_emoji_id`.
    pub icon_emoji_id: i64,
    /// Field `emoticons`.
    pub emoticons: Vec<crate::ByteString>,
}
impl std::fmt::Debug for EmojiGroupConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiGroupConstructor")
            .field("title", &self.title)
            .field("icon_emoji_id", &self.icon_emoji_id)
            .field("emoticons", &self.emoticons)
            .finish()
    }
}
impl EmojiGroupConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7a9abda9;
}
impl crate::Serialize for EmojiGroupConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.title.serialize(out);
        self.icon_emoji_id.serialize(out);
        self.emoticons.serialize(out);
    }
}
impl crate::Deserialize for EmojiGroupConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let icon_emoji_id = <i64>::deserialize_depth(input, depth)?;
        let emoticons = <Vec<crate::ByteString>>::deserialize_depth(input, depth)?;
        Ok(Self { title, icon_emoji_id, emoticons })
    }
}
/// `emojiGroupGreeting` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiGroupGreetingConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `icon_emoji_id`.
    pub icon_emoji_id: i64,
    /// Field `emoticons`.
    pub emoticons: Vec<crate::ByteString>,
}
impl std::fmt::Debug for EmojiGroupGreetingConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiGroupGreetingConstructor")
            .field("title", &self.title)
            .field("icon_emoji_id", &self.icon_emoji_id)
            .field("emoticons", &self.emoticons)
            .finish()
    }
}
impl EmojiGroupGreetingConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x80d26cc7;
}
impl crate::Serialize for EmojiGroupGreetingConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.title.serialize(out);
        self.icon_emoji_id.serialize(out);
        self.emoticons.serialize(out);
    }
}
impl crate::Deserialize for EmojiGroupGreetingConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let icon_emoji_id = <i64>::deserialize_depth(input, depth)?;
        let emoticons = <Vec<crate::ByteString>>::deserialize_depth(input, depth)?;
        Ok(Self { title, icon_emoji_id, emoticons })
    }
}
/// `emojiGroupPremium` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiGroupPremiumConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `icon_emoji_id`.
    pub icon_emoji_id: i64,
}
impl std::fmt::Debug for EmojiGroupPremiumConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiGroupPremiumConstructor")
            .field("title", &self.title)
            .field("icon_emoji_id", &self.icon_emoji_id)
            .finish()
    }
}
impl EmojiGroupPremiumConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x093bcf34;
}
impl crate::Serialize for EmojiGroupPremiumConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.title.serialize(out);
        self.icon_emoji_id.serialize(out);
    }
}
impl crate::Deserialize for EmojiGroupPremiumConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let icon_emoji_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { title, icon_emoji_id })
    }
}
/// `textWithEntities` combinator.
#[derive(Clone, PartialEq)]
pub struct TextWithEntitiesConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `entities`.
    pub entities: Vec<crate::generated::types::MessageEntity>,
}
impl std::fmt::Debug for TextWithEntitiesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextWithEntitiesConstructor")
            .field("text", &self.text)
            .field("entities", &self.entities)
            .finish()
    }
}
impl TextWithEntitiesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x751f3146;
}
impl crate::Serialize for TextWithEntitiesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.entities.serialize(out);
    }
}
impl crate::Deserialize for TextWithEntitiesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = <Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?;
        Ok(Self { text, entities })
    }
}
/// `autoSaveSettings` combinator.
#[derive(Clone, PartialEq)]
pub struct AutoSaveSettingsConstructor {
    /// Field `photos`.
    pub photos: bool,
    /// Field `videos`.
    pub videos: bool,
    /// Field `video_max_size`.
    pub video_max_size: Option<i64>,
}
impl std::fmt::Debug for AutoSaveSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AutoSaveSettingsConstructor")
            .field("photos", &self.photos)
            .field("videos", &self.videos)
            .field("video_max_size", &self.video_max_size)
            .finish()
    }
}
impl AutoSaveSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc84834ce;
}
impl crate::Serialize for AutoSaveSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.photos { 1u32 << 0 } else { 0 } | if self.videos { 1u32 << 1 } else { 0 } | if self.video_max_size.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.video_max_size {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for AutoSaveSettingsConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let photos = flags & (1u32 << 0) != 0;
        let videos = flags & (1u32 << 1) != 0;
        let video_max_size = if flags & (1u32 << 2) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { photos, videos, video_max_size })
    }
}
/// `autoSaveException` combinator.
#[derive(Clone, PartialEq)]
pub struct AutoSaveExceptionConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `settings`.
    pub settings: crate::generated::types::AutoSaveSettings,
}
impl std::fmt::Debug for AutoSaveExceptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AutoSaveExceptionConstructor")
            .field("peer", &self.peer)
            .field("settings", &self.settings)
            .finish()
    }
}
impl AutoSaveExceptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x81602d47;
}
impl crate::Serialize for AutoSaveExceptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.settings.serialize(out);
    }
}
impl crate::Deserialize for AutoSaveExceptionConstructor {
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
        let settings = <crate::generated::types::AutoSaveSettings>::deserialize_depth(input, depth)?;
        Ok(Self { peer, settings })
    }
}
/// `inputBotAppID` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotAppIDConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputBotAppIDConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotAppIDConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl InputBotAppIDConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa920bd7a;
}
impl crate::Serialize for InputBotAppIDConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputBotAppIDConstructor {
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
/// `inputBotAppShortName` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotAppShortNameConstructor {
    /// Field `bot_id`.
    pub bot_id: crate::generated::types::InputUser,
    /// Field `short_name`.
    pub short_name: crate::ByteString,
}
impl std::fmt::Debug for InputBotAppShortNameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotAppShortNameConstructor")
            .field("bot_id", &self.bot_id)
            .field("short_name", &self.short_name)
            .finish()
    }
}
impl InputBotAppShortNameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x908c0407;
}
impl crate::Serialize for InputBotAppShortNameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.bot_id.serialize(out);
        self.short_name.serialize(out);
    }
}
impl crate::Deserialize for InputBotAppShortNameConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let bot_id = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        let short_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { bot_id, short_name })
    }
}
/// `botAppNotModified` combinator.
#[derive(Clone, PartialEq)]
pub struct BotAppNotModifiedConstructor {
}
impl std::fmt::Debug for BotAppNotModifiedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotAppNotModifiedConstructor")
            .finish()
    }
}
impl BotAppNotModifiedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5da674b7;
}
impl crate::Serialize for BotAppNotModifiedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BotAppNotModifiedConstructor {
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
/// `botApp` combinator.
#[derive(Clone, PartialEq)]
pub struct BotAppConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `short_name`.
    pub short_name: crate::ByteString,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `description`.
    pub description: crate::ByteString,
    /// Field `photo`.
    pub photo: crate::generated::types::Photo,
    /// Field `document`.
    pub document: Option<crate::generated::types::Document>,
    /// Field `hash`.
    pub hash: i64,
}
impl std::fmt::Debug for BotAppConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotAppConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("short_name", &self.short_name)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("photo", &self.photo)
            .field("document", &self.document)
            .field("hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl BotAppConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x95fcd1d6;
}
impl crate::Serialize for BotAppConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.document.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.short_name.serialize(out);
        self.title.serialize(out);
        self.description.serialize(out);
        self.photo.serialize(out);
        if let Some(v) = &self.document {
            v.serialize(out);
        }
        self.hash.serialize(out);
    }
}
impl crate::Deserialize for BotAppConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let short_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = <crate::generated::types::Photo>::deserialize_depth(input, depth)?;
        let document = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        let hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { id, access_hash, short_name, title, description, photo, document, hash })
    }
}
/// `inlineBotWebView` combinator.
#[derive(Clone, PartialEq)]
pub struct InlineBotWebViewConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for InlineBotWebViewConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InlineBotWebViewConstructor")
            .field("text", &self.text)
            .field("url", &self.url)
            .finish()
    }
}
impl InlineBotWebViewConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb57295d5;
}
impl crate::Serialize for InlineBotWebViewConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.url.serialize(out);
    }
}
impl crate::Deserialize for InlineBotWebViewConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { text, url })
    }
}
/// `readParticipantDate` combinator.
#[derive(Clone, PartialEq)]
pub struct ReadParticipantDateConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for ReadParticipantDateConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReadParticipantDateConstructor")
            .field("user_id", &self.user_id)
            .field("date", &self.date)
            .finish()
    }
}
impl ReadParticipantDateConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4a4ff172;
}
impl crate::Serialize for ReadParticipantDateConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for ReadParticipantDateConstructor {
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
        Ok(Self { user_id, date })
    }
}
/// `inputChatlistDialogFilter` combinator.
#[derive(Clone, PartialEq)]
pub struct InputChatlistDialogFilterConstructor {
    /// Field `filter_id`.
    pub filter_id: i32,
}
impl std::fmt::Debug for InputChatlistDialogFilterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputChatlistDialogFilterConstructor")
            .field("filter_id", &self.filter_id)
            .finish()
    }
}
impl InputChatlistDialogFilterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf3e0da33;
}
impl crate::Serialize for InputChatlistDialogFilterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.filter_id.serialize(out);
    }
}
impl crate::Deserialize for InputChatlistDialogFilterConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let filter_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { filter_id })
    }
}
/// `exportedChatlistInvite` combinator.
#[derive(Clone, PartialEq)]
pub struct ExportedChatlistInviteConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `peers`.
    pub peers: Vec<crate::generated::types::Peer>,
}
impl std::fmt::Debug for ExportedChatlistInviteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExportedChatlistInviteConstructor")
            .field("title", &self.title)
            .field("url", &self.url)
            .field("peers", &self.peers)
            .finish()
    }
}
impl ExportedChatlistInviteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0c5181ac;
}
impl crate::Serialize for ExportedChatlistInviteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = 0;
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.title.serialize(out);
        self.url.serialize(out);
        self.peers.serialize(out);
    }
}
impl crate::Deserialize for ExportedChatlistInviteConstructor {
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
        if flags & !0x00000000 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000000)); }
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let peers = <Vec<crate::generated::types::Peer>>::deserialize_depth(input, depth)?;
        Ok(Self { title, url, peers })
    }
}
/// `messagePeerVote` combinator.
#[derive(Clone, PartialEq)]
pub struct MessagePeerVoteConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `option`.
    pub option: crate::Bytes,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for MessagePeerVoteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessagePeerVoteConstructor")
            .field("peer", &self.peer)
            .field("option", &format_args!("<redacted>"))
            .field("date", &self.date)
            .finish()
    }
}
impl MessagePeerVoteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb6cc2d5c;
}
impl crate::Serialize for MessagePeerVoteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.option.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for MessagePeerVoteConstructor {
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
        let option = <crate::Bytes>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, option, date })
    }
}
/// `messagePeerVoteInputOption` combinator.
#[derive(Clone, PartialEq)]
pub struct MessagePeerVoteInputOptionConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for MessagePeerVoteInputOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessagePeerVoteInputOptionConstructor")
            .field("peer", &self.peer)
            .field("date", &self.date)
            .finish()
    }
}
impl MessagePeerVoteInputOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x74cda504;
}
impl crate::Serialize for MessagePeerVoteInputOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for MessagePeerVoteInputOptionConstructor {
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
        Ok(Self { peer, date })
    }
}
/// `messagePeerVoteMultiple` combinator.
#[derive(Clone, PartialEq)]
pub struct MessagePeerVoteMultipleConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `options`.
    pub options: Vec<crate::Bytes>,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for MessagePeerVoteMultipleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessagePeerVoteMultipleConstructor")
            .field("peer", &self.peer)
            .field("options", &format_args!("<redacted>"))
            .field("date", &self.date)
            .finish()
    }
}
impl MessagePeerVoteMultipleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4628f6e6;
}
impl crate::Serialize for MessagePeerVoteMultipleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.options.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for MessagePeerVoteMultipleConstructor {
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
        let options = <Vec<crate::Bytes>>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, options, date })
    }
}
/// `storyViews` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryViewsConstructor {
    /// Field `has_viewers`.
    pub has_viewers: bool,
    /// Field `views_count`.
    pub views_count: i32,
    /// Field `forwards_count`.
    pub forwards_count: Option<i32>,
    /// Field `reactions`.
    pub reactions: Option<Vec<crate::generated::types::ReactionCount>>,
    /// Field `reactions_count`.
    pub reactions_count: Option<i32>,
    /// Field `recent_viewers`.
    pub recent_viewers: Option<Vec<i64>>,
}
impl std::fmt::Debug for StoryViewsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryViewsConstructor")
            .field("has_viewers", &self.has_viewers)
            .field("views_count", &self.views_count)
            .field("forwards_count", &self.forwards_count)
            .field("reactions", &self.reactions)
            .field("reactions_count", &self.reactions_count)
            .field("recent_viewers", &self.recent_viewers)
            .finish()
    }
}
impl StoryViewsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8d595cd6;
}
impl crate::Serialize for StoryViewsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.has_viewers { 1u32 << 1 } else { 0 } | if self.forwards_count.is_some() { 1u32 << 2 } else { 0 } | if self.reactions.is_some() { 1u32 << 3 } else { 0 } | if self.reactions_count.is_some() { 1u32 << 4 } else { 0 } | if self.recent_viewers.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.views_count.serialize(out);
        if let Some(v) = &self.forwards_count {
            v.serialize(out);
        }
        if let Some(v) = &self.reactions {
            v.serialize(out);
        }
        if let Some(v) = &self.reactions_count {
            v.serialize(out);
        }
        if let Some(v) = &self.recent_viewers {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StoryViewsConstructor {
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
        if flags & !0x0000001f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000001f)); }
        let has_viewers = flags & (1u32 << 1) != 0;
        let views_count = <i32>::deserialize_depth(input, depth)?;
        let forwards_count = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reactions = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::generated::types::ReactionCount>>::deserialize_depth(input, depth)?) } else { None };
        let reactions_count = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let recent_viewers = if flags & (1u32 << 0) != 0 { Some(<Vec<i64>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { has_viewers, views_count, forwards_count, reactions, reactions_count, recent_viewers })
    }
}
/// `storyItemDeleted` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryItemDeletedConstructor {
    /// Field `id`.
    pub id: i32,
}
impl std::fmt::Debug for StoryItemDeletedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryItemDeletedConstructor")
            .field("id", &self.id)
            .finish()
    }
}
impl StoryItemDeletedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x51e6ee4f;
}
impl crate::Serialize for StoryItemDeletedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
    }
}
impl crate::Deserialize for StoryItemDeletedConstructor {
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
/// `storyItemSkipped` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryItemSkippedConstructor {
    /// Field `close_friends`.
    pub close_friends: bool,
    /// Field `live`.
    pub live: bool,
    /// Field `id`.
    pub id: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `expire_date`.
    pub expire_date: i32,
}
impl std::fmt::Debug for StoryItemSkippedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryItemSkippedConstructor")
            .field("close_friends", &self.close_friends)
            .field("live", &self.live)
            .field("id", &self.id)
            .field("date", &self.date)
            .field("expire_date", &self.expire_date)
            .finish()
    }
}
impl StoryItemSkippedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xffadc913;
}
impl crate::Serialize for StoryItemSkippedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.close_friends { 1u32 << 8 } else { 0 } | if self.live { 1u32 << 9 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.date.serialize(out);
        self.expire_date.serialize(out);
    }
}
impl crate::Deserialize for StoryItemSkippedConstructor {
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
        if flags & !0x00000300 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000300)); }
        let close_friends = flags & (1u32 << 8) != 0;
        let live = flags & (1u32 << 9) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let expire_date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { close_friends, live, id, date, expire_date })
    }
}
/// `storyItem` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryItemConstructor {
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `public`.
    pub public: bool,
    /// Field `close_friends`.
    pub close_friends: bool,
    /// Field `min`.
    pub min: bool,
    /// Field `noforwards`.
    pub noforwards: bool,
    /// Field `edited`.
    pub edited: bool,
    /// Field `contacts`.
    pub contacts: bool,
    /// Field `selected_contacts`.
    pub selected_contacts: bool,
    /// Field `out`.
    pub out: bool,
    /// Field `id`.
    pub id: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `from_id`.
    pub from_id: Option<crate::generated::types::Peer>,
    /// Field `fwd_from`.
    pub fwd_from: Option<crate::generated::types::StoryFwdHeader>,
    /// Field `expire_date`.
    pub expire_date: i32,
    /// Field `caption`.
    pub caption: Option<crate::ByteString>,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `media`.
    pub media: crate::generated::types::MessageMedia,
    /// Field `media_areas`.
    pub media_areas: Option<Vec<crate::generated::types::MediaArea>>,
    /// Field `privacy`.
    pub privacy: Option<Vec<crate::generated::types::PrivacyRule>>,
    /// Field `views`.
    pub views: Option<crate::generated::types::StoryViews>,
    /// Field `sent_reaction`.
    pub sent_reaction: Option<crate::generated::types::Reaction>,
    /// Field `albums`.
    pub albums: Option<Vec<i32>>,
    /// Field `music`.
    pub music: Option<crate::generated::types::Document>,
}
impl std::fmt::Debug for StoryItemConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryItemConstructor")
            .field("pinned", &self.pinned)
            .field("public", &self.public)
            .field("close_friends", &self.close_friends)
            .field("min", &self.min)
            .field("noforwards", &self.noforwards)
            .field("edited", &self.edited)
            .field("contacts", &self.contacts)
            .field("selected_contacts", &self.selected_contacts)
            .field("out", &self.out)
            .field("id", &self.id)
            .field("date", &self.date)
            .field("from_id", &self.from_id)
            .field("fwd_from", &self.fwd_from)
            .field("expire_date", &self.expire_date)
            .field("caption", &self.caption)
            .field("entities", &self.entities)
            .field("media", &self.media)
            .field("media_areas", &self.media_areas)
            .field("privacy", &self.privacy)
            .field("views", &self.views)
            .field("sent_reaction", &self.sent_reaction)
            .field("albums", &self.albums)
            .field("music", &self.music)
            .finish()
    }
}
impl StoryItemConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x16a4b93c;
}
impl crate::Serialize for StoryItemConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.pinned { 1u32 << 5 } else { 0 } | if self.public { 1u32 << 7 } else { 0 } | if self.close_friends { 1u32 << 8 } else { 0 } | if self.min { 1u32 << 9 } else { 0 } | if self.noforwards { 1u32 << 10 } else { 0 } | if self.edited { 1u32 << 11 } else { 0 } | if self.contacts { 1u32 << 12 } else { 0 } | if self.selected_contacts { 1u32 << 13 } else { 0 } | if self.out { 1u32 << 16 } else { 0 } | if self.from_id.is_some() { 1u32 << 18 } else { 0 } | if self.fwd_from.is_some() { 1u32 << 17 } else { 0 } | if self.caption.is_some() { 1u32 << 0 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.media_areas.is_some() { 1u32 << 14 } else { 0 } | if self.privacy.is_some() { 1u32 << 2 } else { 0 } | if self.views.is_some() { 1u32 << 3 } else { 0 } | if self.sent_reaction.is_some() { 1u32 << 15 } else { 0 } | if self.albums.is_some() { 1u32 << 19 } else { 0 } | if self.music.is_some() { 1u32 << 20 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.from_id {
            v.serialize(out);
        }
        if let Some(v) = &self.fwd_from {
            v.serialize(out);
        }
        self.expire_date.serialize(out);
        if let Some(v) = &self.caption {
            v.serialize(out);
        }
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        self.media.serialize(out);
        if let Some(v) = &self.media_areas {
            v.serialize(out);
        }
        if let Some(v) = &self.privacy {
            v.serialize(out);
        }
        if let Some(v) = &self.views {
            v.serialize(out);
        }
        if let Some(v) = &self.sent_reaction {
            v.serialize(out);
        }
        if let Some(v) = &self.albums {
            v.serialize(out);
        }
        if let Some(v) = &self.music {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StoryItemConstructor {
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
        if flags & !0x001fffaf != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x001fffaf)); }
        let pinned = flags & (1u32 << 5) != 0;
        let public = flags & (1u32 << 7) != 0;
        let close_friends = flags & (1u32 << 8) != 0;
        let min = flags & (1u32 << 9) != 0;
        let noforwards = flags & (1u32 << 10) != 0;
        let edited = flags & (1u32 << 11) != 0;
        let contacts = flags & (1u32 << 12) != 0;
        let selected_contacts = flags & (1u32 << 13) != 0;
        let out = flags & (1u32 << 16) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let from_id = if flags & (1u32 << 18) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let fwd_from = if flags & (1u32 << 17) != 0 { Some(<crate::generated::types::StoryFwdHeader>::deserialize_depth(input, depth)?) } else { None };
        let expire_date = <i32>::deserialize_depth(input, depth)?;
        let caption = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let media = <crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?;
        let media_areas = if flags & (1u32 << 14) != 0 { Some(<Vec<crate::generated::types::MediaArea>>::deserialize_depth(input, depth)?) } else { None };
        let privacy = if flags & (1u32 << 2) != 0 { Some(<Vec<crate::generated::types::PrivacyRule>>::deserialize_depth(input, depth)?) } else { None };
        let views = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::StoryViews>::deserialize_depth(input, depth)?) } else { None };
        let sent_reaction = if flags & (1u32 << 15) != 0 { Some(<crate::generated::types::Reaction>::deserialize_depth(input, depth)?) } else { None };
        let albums = if flags & (1u32 << 19) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        let music = if flags & (1u32 << 20) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { pinned, public, close_friends, min, noforwards, edited, contacts, selected_contacts, out, id, date, from_id, fwd_from, expire_date, caption, entities, media, media_areas, privacy, views, sent_reaction, albums, music })
    }
}
/// `storyView` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryViewConstructor {
    /// Field `blocked`.
    pub blocked: bool,
    /// Field `blocked_my_stories_from`.
    pub blocked_my_stories_from: bool,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `reaction`.
    pub reaction: Option<crate::generated::types::Reaction>,
}
impl std::fmt::Debug for StoryViewConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryViewConstructor")
            .field("blocked", &self.blocked)
            .field("blocked_my_stories_from", &self.blocked_my_stories_from)
            .field("user_id", &self.user_id)
            .field("date", &self.date)
            .field("reaction", &self.reaction)
            .finish()
    }
}
impl StoryViewConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb0bdeac5;
}
impl crate::Serialize for StoryViewConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.blocked { 1u32 << 0 } else { 0 } | if self.blocked_my_stories_from { 1u32 << 1 } else { 0 } | if self.reaction.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.reaction {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StoryViewConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let blocked = flags & (1u32 << 0) != 0;
        let blocked_my_stories_from = flags & (1u32 << 1) != 0;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let reaction = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::Reaction>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { blocked, blocked_my_stories_from, user_id, date, reaction })
    }
}
/// `storyViewPublicForward` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryViewPublicForwardConstructor {
    /// Field `blocked`.
    pub blocked: bool,
    /// Field `blocked_my_stories_from`.
    pub blocked_my_stories_from: bool,
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl std::fmt::Debug for StoryViewPublicForwardConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryViewPublicForwardConstructor")
            .field("blocked", &self.blocked)
            .field("blocked_my_stories_from", &self.blocked_my_stories_from)
            .field("message", &self.message)
            .finish()
    }
}
impl StoryViewPublicForwardConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9083670b;
}
impl crate::Serialize for StoryViewPublicForwardConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.blocked { 1u32 << 0 } else { 0 } | if self.blocked_my_stories_from { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.message.serialize(out);
    }
}
impl crate::Deserialize for StoryViewPublicForwardConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let blocked = flags & (1u32 << 0) != 0;
        let blocked_my_stories_from = flags & (1u32 << 1) != 0;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        Ok(Self { blocked, blocked_my_stories_from, message })
    }
}
/// `storyViewPublicRepost` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryViewPublicRepostConstructor {
    /// Field `blocked`.
    pub blocked: bool,
    /// Field `blocked_my_stories_from`.
    pub blocked_my_stories_from: bool,
    /// Field `peer_id`.
    pub peer_id: crate::generated::types::Peer,
    /// Field `story`.
    pub story: crate::generated::types::StoryItem,
}
impl std::fmt::Debug for StoryViewPublicRepostConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryViewPublicRepostConstructor")
            .field("blocked", &self.blocked)
            .field("blocked_my_stories_from", &self.blocked_my_stories_from)
            .field("peer_id", &self.peer_id)
            .field("story", &self.story)
            .finish()
    }
}
impl StoryViewPublicRepostConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbd74cf49;
}
impl crate::Serialize for StoryViewPublicRepostConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.blocked { 1u32 << 0 } else { 0 } | if self.blocked_my_stories_from { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer_id.serialize(out);
        self.story.serialize(out);
    }
}
impl crate::Deserialize for StoryViewPublicRepostConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let blocked = flags & (1u32 << 0) != 0;
        let blocked_my_stories_from = flags & (1u32 << 1) != 0;
        let peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let story = <crate::generated::types::StoryItem>::deserialize_depth(input, depth)?;
        Ok(Self { blocked, blocked_my_stories_from, peer_id, story })
    }
}
/// `inputReplyToMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReplyToMessageConstructor {
    /// Field `reply_to_msg_id`.
    pub reply_to_msg_id: i32,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `reply_to_peer_id`.
    pub reply_to_peer_id: Option<crate::generated::types::InputPeer>,
    /// Field `quote_text`.
    pub quote_text: Option<crate::ByteString>,
    /// Field `quote_entities`.
    pub quote_entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `quote_offset`.
    pub quote_offset: Option<i32>,
    /// Field `monoforum_peer_id`.
    pub monoforum_peer_id: Option<crate::generated::types::InputPeer>,
    /// Field `todo_item_id`.
    pub todo_item_id: Option<i32>,
    /// Field `poll_option`.
    pub poll_option: Option<crate::Bytes>,
}
impl std::fmt::Debug for InputReplyToMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReplyToMessageConstructor")
            .field("reply_to_msg_id", &self.reply_to_msg_id)
            .field("top_msg_id", &self.top_msg_id)
            .field("reply_to_peer_id", &self.reply_to_peer_id)
            .field("quote_text", &self.quote_text)
            .field("quote_entities", &self.quote_entities)
            .field("quote_offset", &self.quote_offset)
            .field("monoforum_peer_id", &self.monoforum_peer_id)
            .field("todo_item_id", &self.todo_item_id)
            .field("poll_option", &format_args!("<redacted>"))
            .finish()
    }
}
impl InputReplyToMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3bd4b7c2;
}
impl crate::Serialize for InputReplyToMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.top_msg_id.is_some() { 1u32 << 0 } else { 0 } | if self.reply_to_peer_id.is_some() { 1u32 << 1 } else { 0 } | if self.quote_text.is_some() { 1u32 << 2 } else { 0 } | if self.quote_entities.is_some() { 1u32 << 3 } else { 0 } | if self.quote_offset.is_some() { 1u32 << 4 } else { 0 } | if self.monoforum_peer_id.is_some() { 1u32 << 5 } else { 0 } | if self.todo_item_id.is_some() { 1u32 << 6 } else { 0 } | if self.poll_option.is_some() { 1u32 << 7 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.reply_to_msg_id.serialize(out);
        if let Some(v) = &self.top_msg_id {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_to_peer_id {
            v.serialize(out);
        }
        if let Some(v) = &self.quote_text {
            v.serialize(out);
        }
        if let Some(v) = &self.quote_entities {
            v.serialize(out);
        }
        if let Some(v) = &self.quote_offset {
            v.serialize(out);
        }
        if let Some(v) = &self.monoforum_peer_id {
            v.serialize(out);
        }
        if let Some(v) = &self.todo_item_id {
            v.serialize(out);
        }
        if let Some(v) = &self.poll_option {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputReplyToMessageConstructor {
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
        if flags & !0x000000ff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000000ff)); }
        let reply_to_msg_id = <i32>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reply_to_peer_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::InputPeer>::deserialize_depth(input, depth)?) } else { None };
        let quote_text = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let quote_entities = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let quote_offset = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let monoforum_peer_id = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::InputPeer>::deserialize_depth(input, depth)?) } else { None };
        let todo_item_id = if flags & (1u32 << 6) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let poll_option = if flags & (1u32 << 7) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { reply_to_msg_id, top_msg_id, reply_to_peer_id, quote_text, quote_entities, quote_offset, monoforum_peer_id, todo_item_id, poll_option })
    }
}
/// `inputReplyToStory` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReplyToStoryConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `story_id`.
    pub story_id: i32,
}
impl std::fmt::Debug for InputReplyToStoryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReplyToStoryConstructor")
            .field("peer", &self.peer)
            .field("story_id", &self.story_id)
            .finish()
    }
}
impl InputReplyToStoryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5881323a;
}
impl crate::Serialize for InputReplyToStoryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.story_id.serialize(out);
    }
}
impl crate::Deserialize for InputReplyToStoryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        let story_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, story_id })
    }
}
/// `inputReplyToMonoForum` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReplyToMonoForumConstructor {
    /// Field `monoforum_peer_id`.
    pub monoforum_peer_id: crate::generated::types::InputPeer,
}
impl std::fmt::Debug for InputReplyToMonoForumConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReplyToMonoForumConstructor")
            .field("monoforum_peer_id", &self.monoforum_peer_id)
            .finish()
    }
}
impl InputReplyToMonoForumConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x69d66c45;
}
impl crate::Serialize for InputReplyToMonoForumConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.monoforum_peer_id.serialize(out);
    }
}
impl crate::Deserialize for InputReplyToMonoForumConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let monoforum_peer_id = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        Ok(Self { monoforum_peer_id })
    }
}
/// `exportedStoryLink` combinator.
#[derive(Clone, PartialEq)]
pub struct ExportedStoryLinkConstructor {
    /// Field `link`.
    pub link: crate::ByteString,
}
impl std::fmt::Debug for ExportedStoryLinkConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExportedStoryLinkConstructor")
            .field("link", &self.link)
            .finish()
    }
}
impl ExportedStoryLinkConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3fc9053b;
}
impl crate::Serialize for ExportedStoryLinkConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.link.serialize(out);
    }
}
impl crate::Deserialize for ExportedStoryLinkConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let link = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { link })
    }
}
/// `storiesStealthMode` combinator.
#[derive(Clone, PartialEq)]
pub struct StoriesStealthModeConstructor {
    /// Field `active_until_date`.
    pub active_until_date: Option<i32>,
    /// Field `cooldown_until_date`.
    pub cooldown_until_date: Option<i32>,
}
impl std::fmt::Debug for StoriesStealthModeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoriesStealthModeConstructor")
            .field("active_until_date", &self.active_until_date)
            .field("cooldown_until_date", &self.cooldown_until_date)
            .finish()
    }
}
impl StoriesStealthModeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x712e27fd;
}
impl crate::Serialize for StoriesStealthModeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.active_until_date.is_some() { 1u32 << 0 } else { 0 } | if self.cooldown_until_date.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.active_until_date {
            v.serialize(out);
        }
        if let Some(v) = &self.cooldown_until_date {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StoriesStealthModeConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let active_until_date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let cooldown_until_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { active_until_date, cooldown_until_date })
    }
}
/// `mediaAreaCoordinates` combinator.
#[derive(Clone, PartialEq)]
pub struct MediaAreaCoordinatesConstructor {
    /// Field `x`.
    pub x: f64,
    /// Field `y`.
    pub y: f64,
    /// Field `w`.
    pub w: f64,
    /// Field `h`.
    pub h: f64,
    /// Field `rotation`.
    pub rotation: f64,
    /// Field `radius`.
    pub radius: Option<f64>,
}
impl std::fmt::Debug for MediaAreaCoordinatesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MediaAreaCoordinatesConstructor")
            .field("x", &self.x)
            .field("y", &self.y)
            .field("w", &self.w)
            .field("h", &self.h)
            .field("rotation", &self.rotation)
            .field("radius", &self.radius)
            .finish()
    }
}
impl MediaAreaCoordinatesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcfc9e002;
}
impl crate::Serialize for MediaAreaCoordinatesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.radius.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.x.serialize(out);
        self.y.serialize(out);
        self.w.serialize(out);
        self.h.serialize(out);
        self.rotation.serialize(out);
        if let Some(v) = &self.radius {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for MediaAreaCoordinatesConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let x = <f64>::deserialize_depth(input, depth)?;
        let y = <f64>::deserialize_depth(input, depth)?;
        let w = <f64>::deserialize_depth(input, depth)?;
        let h = <f64>::deserialize_depth(input, depth)?;
        let rotation = <f64>::deserialize_depth(input, depth)?;
        let radius = if flags & (1u32 << 0) != 0 { Some(<f64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { x, y, w, h, rotation, radius })
    }
}
/// `mediaAreaVenue` combinator.
#[derive(Clone, PartialEq)]
pub struct MediaAreaVenueConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `geo`.
    pub geo: crate::generated::types::GeoPoint,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `address`.
    pub address: crate::ByteString,
    /// Field `provider`.
    pub provider: crate::ByteString,
    /// Field `venue_id`.
    pub venue_id: crate::ByteString,
    /// Field `venue_type`.
    pub venue_type: crate::ByteString,
}
impl std::fmt::Debug for MediaAreaVenueConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MediaAreaVenueConstructor")
            .field("coordinates", &self.coordinates)
            .field("geo", &self.geo)
            .field("title", &self.title)
            .field("address", &self.address)
            .field("provider", &self.provider)
            .field("venue_id", &self.venue_id)
            .field("venue_type", &self.venue_type)
            .finish()
    }
}
impl MediaAreaVenueConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbe82db9c;
}
impl crate::Serialize for MediaAreaVenueConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.coordinates.serialize(out);
        self.geo.serialize(out);
        self.title.serialize(out);
        self.address.serialize(out);
        self.provider.serialize(out);
        self.venue_id.serialize(out);
        self.venue_type.serialize(out);
    }
}
impl crate::Deserialize for MediaAreaVenueConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let coordinates = <crate::generated::types::MediaAreaCoordinates>::deserialize_depth(input, depth)?;
        let geo = <crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let address = <crate::ByteString>::deserialize_depth(input, depth)?;
        let provider = <crate::ByteString>::deserialize_depth(input, depth)?;
        let venue_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let venue_type = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { coordinates, geo, title, address, provider, venue_id, venue_type })
    }
}
/// `inputMediaAreaVenue` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMediaAreaVenueConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `result_id`.
    pub result_id: crate::ByteString,
}
impl std::fmt::Debug for InputMediaAreaVenueConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMediaAreaVenueConstructor")
            .field("coordinates", &self.coordinates)
            .field("query_id", &self.query_id)
            .field("result_id", &self.result_id)
            .finish()
    }
}
impl InputMediaAreaVenueConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb282217f;
}
impl crate::Serialize for InputMediaAreaVenueConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.coordinates.serialize(out);
        self.query_id.serialize(out);
        self.result_id.serialize(out);
    }
}
impl crate::Deserialize for InputMediaAreaVenueConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let coordinates = <crate::generated::types::MediaAreaCoordinates>::deserialize_depth(input, depth)?;
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let result_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { coordinates, query_id, result_id })
    }
}
/// `mediaAreaGeoPoint` combinator.
#[derive(Clone, PartialEq)]
pub struct MediaAreaGeoPointConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `geo`.
    pub geo: crate::generated::types::GeoPoint,
    /// Field `address`.
    pub address: Option<crate::generated::types::GeoPointAddress>,
}
impl std::fmt::Debug for MediaAreaGeoPointConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MediaAreaGeoPointConstructor")
            .field("coordinates", &self.coordinates)
            .field("geo", &self.geo)
            .field("address", &self.address)
            .finish()
    }
}
impl MediaAreaGeoPointConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcad5452d;
}
impl crate::Serialize for MediaAreaGeoPointConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.address.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.coordinates.serialize(out);
        self.geo.serialize(out);
        if let Some(v) = &self.address {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for MediaAreaGeoPointConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let coordinates = <crate::generated::types::MediaAreaCoordinates>::deserialize_depth(input, depth)?;
        let geo = <crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?;
        let address = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::GeoPointAddress>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { coordinates, geo, address })
    }
}
/// `mediaAreaSuggestedReaction` combinator.
#[derive(Clone, PartialEq)]
pub struct MediaAreaSuggestedReactionConstructor {
    /// Field `dark`.
    pub dark: bool,
    /// Field `flipped`.
    pub flipped: bool,
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
}
impl std::fmt::Debug for MediaAreaSuggestedReactionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MediaAreaSuggestedReactionConstructor")
            .field("dark", &self.dark)
            .field("flipped", &self.flipped)
            .field("coordinates", &self.coordinates)
            .field("reaction", &self.reaction)
            .finish()
    }
}
impl MediaAreaSuggestedReactionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x14455871;
}
impl crate::Serialize for MediaAreaSuggestedReactionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.dark { 1u32 << 0 } else { 0 } | if self.flipped { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.coordinates.serialize(out);
        self.reaction.serialize(out);
    }
}
impl crate::Deserialize for MediaAreaSuggestedReactionConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let dark = flags & (1u32 << 0) != 0;
        let flipped = flags & (1u32 << 1) != 0;
        let coordinates = <crate::generated::types::MediaAreaCoordinates>::deserialize_depth(input, depth)?;
        let reaction = <crate::generated::types::Reaction>::deserialize_depth(input, depth)?;
        Ok(Self { dark, flipped, coordinates, reaction })
    }
}
/// `mediaAreaChannelPost` combinator.
#[derive(Clone, PartialEq)]
pub struct MediaAreaChannelPostConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `msg_id`.
    pub msg_id: i32,
}
impl std::fmt::Debug for MediaAreaChannelPostConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MediaAreaChannelPostConstructor")
            .field("coordinates", &self.coordinates)
            .field("channel_id", &self.channel_id)
            .field("msg_id", &self.msg_id)
            .finish()
    }
}
impl MediaAreaChannelPostConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x770416af;
}
impl crate::Serialize for MediaAreaChannelPostConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.coordinates.serialize(out);
        self.channel_id.serialize(out);
        self.msg_id.serialize(out);
    }
}
impl crate::Deserialize for MediaAreaChannelPostConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let coordinates = <crate::generated::types::MediaAreaCoordinates>::deserialize_depth(input, depth)?;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { coordinates, channel_id, msg_id })
    }
}
/// `inputMediaAreaChannelPost` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMediaAreaChannelPostConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `channel`.
    pub channel: crate::generated::types::InputChannel,
    /// Field `msg_id`.
    pub msg_id: i32,
}
impl std::fmt::Debug for InputMediaAreaChannelPostConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMediaAreaChannelPostConstructor")
            .field("coordinates", &self.coordinates)
            .field("channel", &self.channel)
            .field("msg_id", &self.msg_id)
            .finish()
    }
}
impl InputMediaAreaChannelPostConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2271f2bf;
}
impl crate::Serialize for InputMediaAreaChannelPostConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.coordinates.serialize(out);
        self.channel.serialize(out);
        self.msg_id.serialize(out);
    }
}
impl crate::Deserialize for InputMediaAreaChannelPostConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let coordinates = <crate::generated::types::MediaAreaCoordinates>::deserialize_depth(input, depth)?;
        let channel = <crate::generated::types::InputChannel>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { coordinates, channel, msg_id })
    }
}
/// `mediaAreaUrl` combinator.
#[derive(Clone, PartialEq)]
pub struct MediaAreaUrlConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for MediaAreaUrlConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MediaAreaUrlConstructor")
            .field("coordinates", &self.coordinates)
            .field("url", &self.url)
            .finish()
    }
}
impl MediaAreaUrlConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x37381085;
}
impl crate::Serialize for MediaAreaUrlConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.coordinates.serialize(out);
        self.url.serialize(out);
    }
}
impl crate::Deserialize for MediaAreaUrlConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let coordinates = <crate::generated::types::MediaAreaCoordinates>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { coordinates, url })
    }
}
/// `mediaAreaWeather` combinator.
#[derive(Clone, PartialEq)]
pub struct MediaAreaWeatherConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `emoji`.
    pub emoji: crate::ByteString,
    /// Field `temperature_c`.
    pub temperature_c: f64,
    /// Field `color`.
    pub color: i32,
}
impl std::fmt::Debug for MediaAreaWeatherConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MediaAreaWeatherConstructor")
            .field("coordinates", &self.coordinates)
            .field("emoji", &self.emoji)
            .field("temperature_c", &self.temperature_c)
            .field("color", &self.color)
            .finish()
    }
}
impl MediaAreaWeatherConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x49a6549c;
}
impl crate::Serialize for MediaAreaWeatherConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.coordinates.serialize(out);
        self.emoji.serialize(out);
        self.temperature_c.serialize(out);
        self.color.serialize(out);
    }
}
impl crate::Deserialize for MediaAreaWeatherConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let coordinates = <crate::generated::types::MediaAreaCoordinates>::deserialize_depth(input, depth)?;
        let emoji = <crate::ByteString>::deserialize_depth(input, depth)?;
        let temperature_c = <f64>::deserialize_depth(input, depth)?;
        let color = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { coordinates, emoji, temperature_c, color })
    }
}
/// `mediaAreaStarGift` combinator.
#[derive(Clone, PartialEq)]
pub struct MediaAreaStarGiftConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `slug`.
    pub slug: crate::ByteString,
}
impl std::fmt::Debug for MediaAreaStarGiftConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MediaAreaStarGiftConstructor")
            .field("coordinates", &self.coordinates)
            .field("slug", &self.slug)
            .finish()
    }
}
impl MediaAreaStarGiftConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5787686d;
}
impl crate::Serialize for MediaAreaStarGiftConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.coordinates.serialize(out);
        self.slug.serialize(out);
    }
}
impl crate::Deserialize for MediaAreaStarGiftConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let coordinates = <crate::generated::types::MediaAreaCoordinates>::deserialize_depth(input, depth)?;
        let slug = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { coordinates, slug })
    }
}
/// `peerStories` combinator.
#[derive(Clone, PartialEq)]
pub struct PeerStoriesConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `max_read_id`.
    pub max_read_id: Option<i32>,
    /// Field `stories`.
    pub stories: Vec<crate::generated::types::StoryItem>,
}
impl std::fmt::Debug for PeerStoriesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeerStoriesConstructor")
            .field("peer", &self.peer)
            .field("max_read_id", &self.max_read_id)
            .field("stories", &self.stories)
            .finish()
    }
}
impl PeerStoriesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9a35e999;
}
impl crate::Serialize for PeerStoriesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.max_read_id.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        if let Some(v) = &self.max_read_id {
            v.serialize(out);
        }
        self.stories.serialize(out);
    }
}
impl crate::Deserialize for PeerStoriesConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let max_read_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let stories = <Vec<crate::generated::types::StoryItem>>::deserialize_depth(input, depth)?;
        Ok(Self { peer, max_read_id, stories })
    }
}
/// `premiumGiftCodeOption` combinator.
#[derive(Clone, PartialEq)]
pub struct PremiumGiftCodeOptionConstructor {
    /// Field `users`.
    pub users: i32,
    /// Field `months`.
    pub months: i32,
    /// Field `store_product`.
    pub store_product: Option<crate::ByteString>,
    /// Field `store_quantity`.
    pub store_quantity: Option<i32>,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
}
impl std::fmt::Debug for PremiumGiftCodeOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PremiumGiftCodeOptionConstructor")
            .field("users", &self.users)
            .field("months", &self.months)
            .field("store_product", &self.store_product)
            .field("store_quantity", &self.store_quantity)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .finish()
    }
}
impl PremiumGiftCodeOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x257e962b;
}
impl crate::Serialize for PremiumGiftCodeOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.store_product.is_some() { 1u32 << 0 } else { 0 } | if self.store_quantity.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.users.serialize(out);
        self.months.serialize(out);
        if let Some(v) = &self.store_product {
            v.serialize(out);
        }
        if let Some(v) = &self.store_quantity {
            v.serialize(out);
        }
        self.currency.serialize(out);
        self.amount.serialize(out);
    }
}
impl crate::Deserialize for PremiumGiftCodeOptionConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let users = <i32>::deserialize_depth(input, depth)?;
        let months = <i32>::deserialize_depth(input, depth)?;
        let store_product = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let store_quantity = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { users, months, store_product, store_quantity, currency, amount })
    }
}
/// `prepaidGiveaway` combinator.
#[derive(Clone, PartialEq)]
pub struct PrepaidGiveawayConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `months`.
    pub months: i32,
    /// Field `quantity`.
    pub quantity: i32,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for PrepaidGiveawayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrepaidGiveawayConstructor")
            .field("id", &self.id)
            .field("months", &self.months)
            .field("quantity", &self.quantity)
            .field("date", &self.date)
            .finish()
    }
}
impl PrepaidGiveawayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb2539d54;
}
impl crate::Serialize for PrepaidGiveawayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.months.serialize(out);
        self.quantity.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for PrepaidGiveawayConstructor {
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
        let months = <i32>::deserialize_depth(input, depth)?;
        let quantity = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { id, months, quantity, date })
    }
}
/// `prepaidStarsGiveaway` combinator.
#[derive(Clone, PartialEq)]
pub struct PrepaidStarsGiveawayConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `stars`.
    pub stars: i64,
    /// Field `quantity`.
    pub quantity: i32,
    /// Field `boosts`.
    pub boosts: i32,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for PrepaidStarsGiveawayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrepaidStarsGiveawayConstructor")
            .field("id", &self.id)
            .field("stars", &self.stars)
            .field("quantity", &self.quantity)
            .field("boosts", &self.boosts)
            .field("date", &self.date)
            .finish()
    }
}
impl PrepaidStarsGiveawayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9a9d77e0;
}
impl crate::Serialize for PrepaidStarsGiveawayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.stars.serialize(out);
        self.quantity.serialize(out);
        self.boosts.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for PrepaidStarsGiveawayConstructor {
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
        let stars = <i64>::deserialize_depth(input, depth)?;
        let quantity = <i32>::deserialize_depth(input, depth)?;
        let boosts = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { id, stars, quantity, boosts, date })
    }
}
/// Fields sharing bit 2 of `flags` in `boost`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct BoostConstructorFlags2 {
    /// Field `giveaway_msg_id`.
    pub giveaway_msg_id: i32,
}
impl std::fmt::Debug for BoostConstructorFlags2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BoostConstructorFlags2")
            .field("giveaway_msg_id", &self.giveaway_msg_id)
            .finish()
    }
}
/// `boost` combinator.
#[derive(Clone, PartialEq)]
pub struct BoostConstructor {
    /// Field `gift`.
    pub gift: bool,
    /// Shared-bit group for bit 2 of `flags`.
    pub giveaway: Option<BoostConstructorFlags2>,
    /// Field `unclaimed`.
    pub unclaimed: bool,
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `user_id`.
    pub user_id: Option<i64>,
    /// Field `date`.
    pub date: i32,
    /// Field `expires`.
    pub expires: i32,
    /// Field `used_gift_slug`.
    pub used_gift_slug: Option<crate::ByteString>,
    /// Field `multiplier`.
    pub multiplier: Option<i32>,
    /// Field `stars`.
    pub stars: Option<i64>,
}
impl std::fmt::Debug for BoostConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BoostConstructor")
            .field("gift", &self.gift)
            .field("giveaway", &self.giveaway)
            .field("unclaimed", &self.unclaimed)
            .field("id", &self.id)
            .field("user_id", &self.user_id)
            .field("date", &self.date)
            .field("expires", &self.expires)
            .field("used_gift_slug", &self.used_gift_slug)
            .field("multiplier", &self.multiplier)
            .field("stars", &self.stars)
            .finish()
    }
}
impl BoostConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4b3e14d6;
}
impl crate::Serialize for BoostConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.gift { 1u32 << 1 } else { 0 } | if self.giveaway.is_some() { 1u32 << 2 } else { 0 } | if self.unclaimed { 1u32 << 3 } else { 0 } | if self.user_id.is_some() { 1u32 << 0 } else { 0 } | if self.used_gift_slug.is_some() { 1u32 << 4 } else { 0 } | if self.multiplier.is_some() { 1u32 << 5 } else { 0 } | if self.stars.is_some() { 1u32 << 6 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        if let Some(v) = &self.user_id {
            v.serialize(out);
        }
        if let Some(g) = &self.giveaway {
            g.giveaway_msg_id.serialize(out);
        }
        self.date.serialize(out);
        self.expires.serialize(out);
        if let Some(v) = &self.used_gift_slug {
            v.serialize(out);
        }
        if let Some(v) = &self.multiplier {
            v.serialize(out);
        }
        if let Some(v) = &self.stars {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BoostConstructor {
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
        if flags & !0x0000007f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000007f)); }
        let gift = flags & (1u32 << 1) != 0;
        let unclaimed = flags & (1u32 << 3) != 0;
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let user_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let giveaway_msg_id = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let date = <i32>::deserialize_depth(input, depth)?;
        let expires = <i32>::deserialize_depth(input, depth)?;
        let used_gift_slug = if flags & (1u32 << 4) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let multiplier = if flags & (1u32 << 5) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let stars = if flags & (1u32 << 6) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { gift, giveaway: giveaway_msg_id.map(|giveaway_msg_id| BoostConstructorFlags2 { giveaway_msg_id }), unclaimed, id, user_id, date, expires, used_gift_slug, multiplier, stars })
    }
}
/// `myBoost` combinator.
#[derive(Clone, PartialEq)]
pub struct MyBoostConstructor {
    /// Field `slot`.
    pub slot: i32,
    /// Field `peer`.
    pub peer: Option<crate::generated::types::Peer>,
    /// Field `date`.
    pub date: i32,
    /// Field `expires`.
    pub expires: i32,
    /// Field `cooldown_until_date`.
    pub cooldown_until_date: Option<i32>,
}
impl std::fmt::Debug for MyBoostConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MyBoostConstructor")
            .field("slot", &self.slot)
            .field("peer", &self.peer)
            .field("date", &self.date)
            .field("expires", &self.expires)
            .field("cooldown_until_date", &self.cooldown_until_date)
            .finish()
    }
}
impl MyBoostConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc448415c;
}
impl crate::Serialize for MyBoostConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.peer.is_some() { 1u32 << 0 } else { 0 } | if self.cooldown_until_date.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.slot.serialize(out);
        if let Some(v) = &self.peer {
            v.serialize(out);
        }
        self.date.serialize(out);
        self.expires.serialize(out);
        if let Some(v) = &self.cooldown_until_date {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for MyBoostConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let slot = <i32>::deserialize_depth(input, depth)?;
        let peer = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let date = <i32>::deserialize_depth(input, depth)?;
        let expires = <i32>::deserialize_depth(input, depth)?;
        let cooldown_until_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { slot, peer, date, expires, cooldown_until_date })
    }
}
/// `storyFwdHeader` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryFwdHeaderConstructor {
    /// Field `modified`.
    pub modified: bool,
    /// Field `from`.
    pub from: Option<crate::generated::types::Peer>,
    /// Field `from_name`.
    pub from_name: Option<crate::ByteString>,
    /// Field `story_id`.
    pub story_id: Option<i32>,
}
impl std::fmt::Debug for StoryFwdHeaderConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryFwdHeaderConstructor")
            .field("modified", &self.modified)
            .field("from", &self.from)
            .field("from_name", &self.from_name)
            .field("story_id", &self.story_id)
            .finish()
    }
}
impl StoryFwdHeaderConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb826e150;
}
impl crate::Serialize for StoryFwdHeaderConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.modified { 1u32 << 3 } else { 0 } | if self.from.is_some() { 1u32 << 0 } else { 0 } | if self.from_name.is_some() { 1u32 << 1 } else { 0 } | if self.story_id.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.from {
            v.serialize(out);
        }
        if let Some(v) = &self.from_name {
            v.serialize(out);
        }
        if let Some(v) = &self.story_id {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StoryFwdHeaderConstructor {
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let modified = flags & (1u32 << 3) != 0;
        let from = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let from_name = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let story_id = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { modified, from, from_name, story_id })
    }
}
/// `postInteractionCountersMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct PostInteractionCountersMessageConstructor {
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `views`.
    pub views: i32,
    /// Field `forwards`.
    pub forwards: i32,
    /// Field `reactions`.
    pub reactions: i32,
}
impl std::fmt::Debug for PostInteractionCountersMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PostInteractionCountersMessageConstructor")
            .field("msg_id", &self.msg_id)
            .field("views", &self.views)
            .field("forwards", &self.forwards)
            .field("reactions", &self.reactions)
            .finish()
    }
}
impl PostInteractionCountersMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe7058e7f;
}
impl crate::Serialize for PostInteractionCountersMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.msg_id.serialize(out);
        self.views.serialize(out);
        self.forwards.serialize(out);
        self.reactions.serialize(out);
    }
}
impl crate::Deserialize for PostInteractionCountersMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let views = <i32>::deserialize_depth(input, depth)?;
        let forwards = <i32>::deserialize_depth(input, depth)?;
        let reactions = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { msg_id, views, forwards, reactions })
    }
}
/// `postInteractionCountersStory` combinator.
#[derive(Clone, PartialEq)]
pub struct PostInteractionCountersStoryConstructor {
    /// Field `story_id`.
    pub story_id: i32,
    /// Field `views`.
    pub views: i32,
    /// Field `forwards`.
    pub forwards: i32,
    /// Field `reactions`.
    pub reactions: i32,
}
impl std::fmt::Debug for PostInteractionCountersStoryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PostInteractionCountersStoryConstructor")
            .field("story_id", &self.story_id)
            .field("views", &self.views)
            .field("forwards", &self.forwards)
            .field("reactions", &self.reactions)
            .finish()
    }
}
impl PostInteractionCountersStoryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8a480e27;
}
impl crate::Serialize for PostInteractionCountersStoryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.story_id.serialize(out);
        self.views.serialize(out);
        self.forwards.serialize(out);
        self.reactions.serialize(out);
    }
}
impl crate::Deserialize for PostInteractionCountersStoryConstructor {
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
        let views = <i32>::deserialize_depth(input, depth)?;
        let forwards = <i32>::deserialize_depth(input, depth)?;
        let reactions = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { story_id, views, forwards, reactions })
    }
}
/// `publicForwardMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct PublicForwardMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl std::fmt::Debug for PublicForwardMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PublicForwardMessageConstructor")
            .field("message", &self.message)
            .finish()
    }
}
impl PublicForwardMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x01f2bf4a;
}
impl crate::Serialize for PublicForwardMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
    }
}
impl crate::Deserialize for PublicForwardMessageConstructor {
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
/// `publicForwardStory` combinator.
#[derive(Clone, PartialEq)]
pub struct PublicForwardStoryConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `story`.
    pub story: crate::generated::types::StoryItem,
}
impl std::fmt::Debug for PublicForwardStoryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PublicForwardStoryConstructor")
            .field("peer", &self.peer)
            .field("story", &self.story)
            .finish()
    }
}
impl PublicForwardStoryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xedf3add0;
}
impl crate::Serialize for PublicForwardStoryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.story.serialize(out);
    }
}
impl crate::Deserialize for PublicForwardStoryConstructor {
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
/// `peerColor` combinator.
#[derive(Clone, PartialEq)]
pub struct PeerColorConstructor {
    /// Field `color`.
    pub color: Option<i32>,
    /// Field `background_emoji_id`.
    pub background_emoji_id: Option<i64>,
}
impl std::fmt::Debug for PeerColorConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeerColorConstructor")
            .field("color", &self.color)
            .field("background_emoji_id", &self.background_emoji_id)
            .finish()
    }
}
impl PeerColorConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb54b5acf;
}
impl crate::Serialize for PeerColorConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.color.is_some() { 1u32 << 0 } else { 0 } | if self.background_emoji_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.color {
            v.serialize(out);
        }
        if let Some(v) = &self.background_emoji_id {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PeerColorConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let color = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let background_emoji_id = if flags & (1u32 << 1) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { color, background_emoji_id })
    }
}
/// `peerColorCollectible` combinator.
#[derive(Clone, PartialEq)]
pub struct PeerColorCollectibleConstructor {
    /// Field `collectible_id`.
    pub collectible_id: i64,
    /// Field `gift_emoji_id`.
    pub gift_emoji_id: i64,
    /// Field `background_emoji_id`.
    pub background_emoji_id: i64,
    /// Field `accent_color`.
    pub accent_color: i32,
    /// Field `colors`.
    pub colors: Vec<i32>,
    /// Field `dark_accent_color`.
    pub dark_accent_color: Option<i32>,
    /// Field `dark_colors`.
    pub dark_colors: Option<Vec<i32>>,
}
impl std::fmt::Debug for PeerColorCollectibleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeerColorCollectibleConstructor")
            .field("collectible_id", &self.collectible_id)
            .field("gift_emoji_id", &self.gift_emoji_id)
            .field("background_emoji_id", &self.background_emoji_id)
            .field("accent_color", &self.accent_color)
            .field("colors", &self.colors)
            .field("dark_accent_color", &self.dark_accent_color)
            .field("dark_colors", &self.dark_colors)
            .finish()
    }
}
impl PeerColorCollectibleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb9c0639a;
}
impl crate::Serialize for PeerColorCollectibleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.dark_accent_color.is_some() { 1u32 << 0 } else { 0 } | if self.dark_colors.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.collectible_id.serialize(out);
        self.gift_emoji_id.serialize(out);
        self.background_emoji_id.serialize(out);
        self.accent_color.serialize(out);
        self.colors.serialize(out);
        if let Some(v) = &self.dark_accent_color {
            v.serialize(out);
        }
        if let Some(v) = &self.dark_colors {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PeerColorCollectibleConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let collectible_id = <i64>::deserialize_depth(input, depth)?;
        let gift_emoji_id = <i64>::deserialize_depth(input, depth)?;
        let background_emoji_id = <i64>::deserialize_depth(input, depth)?;
        let accent_color = <i32>::deserialize_depth(input, depth)?;
        let colors = <Vec<i32>>::deserialize_depth(input, depth)?;
        let dark_accent_color = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let dark_colors = if flags & (1u32 << 1) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { collectible_id, gift_emoji_id, background_emoji_id, accent_color, colors, dark_accent_color, dark_colors })
    }
}
/// `inputPeerColorCollectible` combinator.
#[derive(Clone, PartialEq)]
pub struct InputPeerColorCollectibleConstructor {
    /// Field `collectible_id`.
    pub collectible_id: i64,
}
impl std::fmt::Debug for InputPeerColorCollectibleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPeerColorCollectibleConstructor")
            .field("collectible_id", &self.collectible_id)
            .finish()
    }
}
impl InputPeerColorCollectibleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb8ea86a9;
}
impl crate::Serialize for InputPeerColorCollectibleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.collectible_id.serialize(out);
    }
}
impl crate::Deserialize for InputPeerColorCollectibleConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let collectible_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { collectible_id })
    }
}
/// `storyReaction` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryReactionConstructor {
    /// Field `peer_id`.
    pub peer_id: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
}
impl std::fmt::Debug for StoryReactionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryReactionConstructor")
            .field("peer_id", &self.peer_id)
            .field("date", &self.date)
            .field("reaction", &self.reaction)
            .finish()
    }
}
impl StoryReactionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6090d6d5;
}
impl crate::Serialize for StoryReactionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer_id.serialize(out);
        self.date.serialize(out);
        self.reaction.serialize(out);
    }
}
impl crate::Deserialize for StoryReactionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let reaction = <crate::generated::types::Reaction>::deserialize_depth(input, depth)?;
        Ok(Self { peer_id, date, reaction })
    }
}
/// `storyReactionPublicForward` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryReactionPublicForwardConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl std::fmt::Debug for StoryReactionPublicForwardConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryReactionPublicForwardConstructor")
            .field("message", &self.message)
            .finish()
    }
}
impl StoryReactionPublicForwardConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbbab2643;
}
impl crate::Serialize for StoryReactionPublicForwardConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
    }
}
impl crate::Deserialize for StoryReactionPublicForwardConstructor {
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
/// `storyReactionPublicRepost` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryReactionPublicRepostConstructor {
    /// Field `peer_id`.
    pub peer_id: crate::generated::types::Peer,
    /// Field `story`.
    pub story: crate::generated::types::StoryItem,
}
impl std::fmt::Debug for StoryReactionPublicRepostConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryReactionPublicRepostConstructor")
            .field("peer_id", &self.peer_id)
            .field("story", &self.story)
            .finish()
    }
}
impl StoryReactionPublicRepostConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcfcd0f13;
}
impl crate::Serialize for StoryReactionPublicRepostConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer_id.serialize(out);
        self.story.serialize(out);
    }
}
impl crate::Deserialize for StoryReactionPublicRepostConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let story = <crate::generated::types::StoryItem>::deserialize_depth(input, depth)?;
        Ok(Self { peer_id, story })
    }
}
/// `savedDialog` combinator.
#[derive(Clone, PartialEq)]
pub struct SavedDialogConstructor {
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `top_message`.
    pub top_message: i32,
}
impl std::fmt::Debug for SavedDialogConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SavedDialogConstructor")
            .field("pinned", &self.pinned)
            .field("peer", &self.peer)
            .field("top_message", &self.top_message)
            .finish()
    }
}
impl SavedDialogConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbd87cb6c;
}
impl crate::Serialize for SavedDialogConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.pinned { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.top_message.serialize(out);
    }
}
impl crate::Deserialize for SavedDialogConstructor {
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
        if flags & !0x00000004 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000004)); }
        let pinned = flags & (1u32 << 2) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let top_message = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { pinned, peer, top_message })
    }
}
/// `monoForumDialog` combinator.
#[derive(Clone, PartialEq)]
pub struct MonoForumDialogConstructor {
    /// Field `unread_mark`.
    pub unread_mark: bool,
    /// Field `nopaid_messages_exception`.
    pub nopaid_messages_exception: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `top_message`.
    pub top_message: i32,
    /// Field `read_inbox_max_id`.
    pub read_inbox_max_id: i32,
    /// Field `read_outbox_max_id`.
    pub read_outbox_max_id: i32,
    /// Field `unread_count`.
    pub unread_count: i32,
    /// Field `unread_reactions_count`.
    pub unread_reactions_count: i32,
    /// Field `draft`.
    pub draft: Option<crate::generated::types::DraftMessage>,
}
impl std::fmt::Debug for MonoForumDialogConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MonoForumDialogConstructor")
            .field("unread_mark", &self.unread_mark)
            .field("nopaid_messages_exception", &self.nopaid_messages_exception)
            .field("peer", &self.peer)
            .field("top_message", &self.top_message)
            .field("read_inbox_max_id", &self.read_inbox_max_id)
            .field("read_outbox_max_id", &self.read_outbox_max_id)
            .field("unread_count", &self.unread_count)
            .field("unread_reactions_count", &self.unread_reactions_count)
            .field("draft", &self.draft)
            .finish()
    }
}
impl MonoForumDialogConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x64407ea7;
}
impl crate::Serialize for MonoForumDialogConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.unread_mark { 1u32 << 3 } else { 0 } | if self.nopaid_messages_exception { 1u32 << 4 } else { 0 } | if self.draft.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.top_message.serialize(out);
        self.read_inbox_max_id.serialize(out);
        self.read_outbox_max_id.serialize(out);
        self.unread_count.serialize(out);
        self.unread_reactions_count.serialize(out);
        if let Some(v) = &self.draft {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for MonoForumDialogConstructor {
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
        if flags & !0x0000001a != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000001a)); }
        let unread_mark = flags & (1u32 << 3) != 0;
        let nopaid_messages_exception = flags & (1u32 << 4) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let top_message = <i32>::deserialize_depth(input, depth)?;
        let read_inbox_max_id = <i32>::deserialize_depth(input, depth)?;
        let read_outbox_max_id = <i32>::deserialize_depth(input, depth)?;
        let unread_count = <i32>::deserialize_depth(input, depth)?;
        let unread_reactions_count = <i32>::deserialize_depth(input, depth)?;
        let draft = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::DraftMessage>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { unread_mark, nopaid_messages_exception, peer, top_message, read_inbox_max_id, read_outbox_max_id, unread_count, unread_reactions_count, draft })
    }
}
/// `savedReactionTag` combinator.
#[derive(Clone, PartialEq)]
pub struct SavedReactionTagConstructor {
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `count`.
    pub count: i32,
}
impl std::fmt::Debug for SavedReactionTagConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SavedReactionTagConstructor")
            .field("reaction", &self.reaction)
            .field("title", &self.title)
            .field("count", &self.count)
            .finish()
    }
}
impl SavedReactionTagConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcb6ff828;
}
impl crate::Serialize for SavedReactionTagConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.title.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.reaction.serialize(out);
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        self.count.serialize(out);
    }
}
impl crate::Deserialize for SavedReactionTagConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let reaction = <crate::generated::types::Reaction>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { reaction, title, count })
    }
}
/// `outboxReadDate` combinator.
#[derive(Clone, PartialEq)]
pub struct OutboxReadDateConstructor {
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for OutboxReadDateConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OutboxReadDateConstructor")
            .field("date", &self.date)
            .finish()
    }
}
impl OutboxReadDateConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3bb842ac;
}
impl crate::Serialize for OutboxReadDateConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.date.serialize(out);
    }
}
impl crate::Deserialize for OutboxReadDateConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { date })
    }
}
/// `smsJob` combinator.
#[derive(Clone, PartialEq)]
pub struct SmsJobConstructor {
    /// Field `job_id`.
    pub job_id: crate::ByteString,
    /// Field `phone_number`.
    pub phone_number: crate::ByteString,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for SmsJobConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SmsJobConstructor")
            .field("job_id", &self.job_id)
            .field("phone_number", &self.phone_number)
            .field("text", &self.text)
            .finish()
    }
}
impl SmsJobConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe6a1eeb8;
}
impl crate::Serialize for SmsJobConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.job_id.serialize(out);
        self.phone_number.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for SmsJobConstructor {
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
        let phone_number = <crate::ByteString>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { job_id, phone_number, text })
    }
}
/// `businessWeeklyOpen` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessWeeklyOpenConstructor {
    /// Field `start_minute`.
    pub start_minute: i32,
    /// Field `end_minute`.
    pub end_minute: i32,
}
impl std::fmt::Debug for BusinessWeeklyOpenConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessWeeklyOpenConstructor")
            .field("start_minute", &self.start_minute)
            .field("end_minute", &self.end_minute)
            .finish()
    }
}
impl BusinessWeeklyOpenConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x120b1ab9;
}
impl crate::Serialize for BusinessWeeklyOpenConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.start_minute.serialize(out);
        self.end_minute.serialize(out);
    }
}
impl crate::Deserialize for BusinessWeeklyOpenConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let start_minute = <i32>::deserialize_depth(input, depth)?;
        let end_minute = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { start_minute, end_minute })
    }
}
/// `businessWorkHours` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessWorkHoursConstructor {
    /// Field `open_now`.
    pub open_now: bool,
    /// Field `timezone_id`.
    pub timezone_id: crate::ByteString,
    /// Field `weekly_open`.
    pub weekly_open: Vec<crate::generated::types::BusinessWeeklyOpen>,
}
impl std::fmt::Debug for BusinessWorkHoursConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessWorkHoursConstructor")
            .field("open_now", &self.open_now)
            .field("timezone_id", &self.timezone_id)
            .field("weekly_open", &self.weekly_open)
            .finish()
    }
}
impl BusinessWorkHoursConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8c92b098;
}
impl crate::Serialize for BusinessWorkHoursConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.open_now { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.timezone_id.serialize(out);
        self.weekly_open.serialize(out);
    }
}
impl crate::Deserialize for BusinessWorkHoursConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let open_now = flags & (1u32 << 0) != 0;
        let timezone_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let weekly_open = <Vec<crate::generated::types::BusinessWeeklyOpen>>::deserialize_depth(input, depth)?;
        Ok(Self { open_now, timezone_id, weekly_open })
    }
}
/// `businessLocation` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessLocationConstructor {
    /// Field `geo_point`.
    pub geo_point: Option<crate::generated::types::GeoPoint>,
    /// Field `address`.
    pub address: crate::ByteString,
}
impl std::fmt::Debug for BusinessLocationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessLocationConstructor")
            .field("geo_point", &self.geo_point)
            .field("address", &self.address)
            .finish()
    }
}
impl BusinessLocationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xac5c1af7;
}
impl crate::Serialize for BusinessLocationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.geo_point.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.geo_point {
            v.serialize(out);
        }
        self.address.serialize(out);
    }
}
impl crate::Deserialize for BusinessLocationConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let geo_point = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?) } else { None };
        let address = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { geo_point, address })
    }
}
/// `inputBusinessRecipients` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBusinessRecipientsConstructor {
    /// Field `existing_chats`.
    pub existing_chats: bool,
    /// Field `new_chats`.
    pub new_chats: bool,
    /// Field `contacts`.
    pub contacts: bool,
    /// Field `non_contacts`.
    pub non_contacts: bool,
    /// Field `exclude_selected`.
    pub exclude_selected: bool,
    /// Field `users`.
    pub users: Option<Vec<crate::generated::types::InputUser>>,
}
impl std::fmt::Debug for InputBusinessRecipientsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBusinessRecipientsConstructor")
            .field("existing_chats", &self.existing_chats)
            .field("new_chats", &self.new_chats)
            .field("contacts", &self.contacts)
            .field("non_contacts", &self.non_contacts)
            .field("exclude_selected", &self.exclude_selected)
            .field("users", &self.users)
            .finish()
    }
}
impl InputBusinessRecipientsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6f8b32aa;
}
impl crate::Serialize for InputBusinessRecipientsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.existing_chats { 1u32 << 0 } else { 0 } | if self.new_chats { 1u32 << 1 } else { 0 } | if self.contacts { 1u32 << 2 } else { 0 } | if self.non_contacts { 1u32 << 3 } else { 0 } | if self.exclude_selected { 1u32 << 5 } else { 0 } | if self.users.is_some() { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.users {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBusinessRecipientsConstructor {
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
        if flags & !0x0000003f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000003f)); }
        let existing_chats = flags & (1u32 << 0) != 0;
        let new_chats = flags & (1u32 << 1) != 0;
        let contacts = flags & (1u32 << 2) != 0;
        let non_contacts = flags & (1u32 << 3) != 0;
        let exclude_selected = flags & (1u32 << 5) != 0;
        let users = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::InputUser>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { existing_chats, new_chats, contacts, non_contacts, exclude_selected, users })
    }
}
/// `businessRecipients` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessRecipientsConstructor {
    /// Field `existing_chats`.
    pub existing_chats: bool,
    /// Field `new_chats`.
    pub new_chats: bool,
    /// Field `contacts`.
    pub contacts: bool,
    /// Field `non_contacts`.
    pub non_contacts: bool,
    /// Field `exclude_selected`.
    pub exclude_selected: bool,
    /// Field `users`.
    pub users: Option<Vec<i64>>,
}
impl std::fmt::Debug for BusinessRecipientsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessRecipientsConstructor")
            .field("existing_chats", &self.existing_chats)
            .field("new_chats", &self.new_chats)
            .field("contacts", &self.contacts)
            .field("non_contacts", &self.non_contacts)
            .field("exclude_selected", &self.exclude_selected)
            .field("users", &self.users)
            .finish()
    }
}
impl BusinessRecipientsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x21108ff7;
}
impl crate::Serialize for BusinessRecipientsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.existing_chats { 1u32 << 0 } else { 0 } | if self.new_chats { 1u32 << 1 } else { 0 } | if self.contacts { 1u32 << 2 } else { 0 } | if self.non_contacts { 1u32 << 3 } else { 0 } | if self.exclude_selected { 1u32 << 5 } else { 0 } | if self.users.is_some() { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.users {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BusinessRecipientsConstructor {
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
        if flags & !0x0000003f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000003f)); }
        let existing_chats = flags & (1u32 << 0) != 0;
        let new_chats = flags & (1u32 << 1) != 0;
        let contacts = flags & (1u32 << 2) != 0;
        let non_contacts = flags & (1u32 << 3) != 0;
        let exclude_selected = flags & (1u32 << 5) != 0;
        let users = if flags & (1u32 << 4) != 0 { Some(<Vec<i64>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { existing_chats, new_chats, contacts, non_contacts, exclude_selected, users })
    }
}
/// `businessAwayMessageScheduleAlways` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessAwayMessageScheduleAlwaysConstructor {
}
impl std::fmt::Debug for BusinessAwayMessageScheduleAlwaysConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessAwayMessageScheduleAlwaysConstructor")
            .finish()
    }
}
impl BusinessAwayMessageScheduleAlwaysConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc9b9e2b9;
}
impl crate::Serialize for BusinessAwayMessageScheduleAlwaysConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BusinessAwayMessageScheduleAlwaysConstructor {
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
/// `businessAwayMessageScheduleOutsideWorkHours` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessAwayMessageScheduleOutsideWorkHoursConstructor {
}
impl std::fmt::Debug for BusinessAwayMessageScheduleOutsideWorkHoursConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessAwayMessageScheduleOutsideWorkHoursConstructor")
            .finish()
    }
}
impl BusinessAwayMessageScheduleOutsideWorkHoursConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc3f2f501;
}
impl crate::Serialize for BusinessAwayMessageScheduleOutsideWorkHoursConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BusinessAwayMessageScheduleOutsideWorkHoursConstructor {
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
/// `businessAwayMessageScheduleCustom` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessAwayMessageScheduleCustomConstructor {
    /// Field `start_date`.
    pub start_date: i32,
    /// Field `end_date`.
    pub end_date: i32,
}
impl std::fmt::Debug for BusinessAwayMessageScheduleCustomConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessAwayMessageScheduleCustomConstructor")
            .field("start_date", &self.start_date)
            .field("end_date", &self.end_date)
            .finish()
    }
}
impl BusinessAwayMessageScheduleCustomConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcc4d9ecc;
}
impl crate::Serialize for BusinessAwayMessageScheduleCustomConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.start_date.serialize(out);
        self.end_date.serialize(out);
    }
}
impl crate::Deserialize for BusinessAwayMessageScheduleCustomConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let start_date = <i32>::deserialize_depth(input, depth)?;
        let end_date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { start_date, end_date })
    }
}
/// `inputBusinessGreetingMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBusinessGreetingMessageConstructor {
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
    /// Field `recipients`.
    pub recipients: crate::generated::types::InputBusinessRecipients,
    /// Field `no_activity_days`.
    pub no_activity_days: i32,
}
impl std::fmt::Debug for InputBusinessGreetingMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBusinessGreetingMessageConstructor")
            .field("shortcut_id", &self.shortcut_id)
            .field("recipients", &self.recipients)
            .field("no_activity_days", &self.no_activity_days)
            .finish()
    }
}
impl InputBusinessGreetingMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0194cb3b;
}
impl crate::Serialize for InputBusinessGreetingMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.shortcut_id.serialize(out);
        self.recipients.serialize(out);
        self.no_activity_days.serialize(out);
    }
}
impl crate::Deserialize for InputBusinessGreetingMessageConstructor {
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
        let recipients = <crate::generated::types::InputBusinessRecipients>::deserialize_depth(input, depth)?;
        let no_activity_days = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { shortcut_id, recipients, no_activity_days })
    }
}
/// `businessGreetingMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessGreetingMessageConstructor {
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
    /// Field `recipients`.
    pub recipients: crate::generated::types::BusinessRecipients,
    /// Field `no_activity_days`.
    pub no_activity_days: i32,
}
impl std::fmt::Debug for BusinessGreetingMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessGreetingMessageConstructor")
            .field("shortcut_id", &self.shortcut_id)
            .field("recipients", &self.recipients)
            .field("no_activity_days", &self.no_activity_days)
            .finish()
    }
}
impl BusinessGreetingMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe519abab;
}
impl crate::Serialize for BusinessGreetingMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.shortcut_id.serialize(out);
        self.recipients.serialize(out);
        self.no_activity_days.serialize(out);
    }
}
impl crate::Deserialize for BusinessGreetingMessageConstructor {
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
        let recipients = <crate::generated::types::BusinessRecipients>::deserialize_depth(input, depth)?;
        let no_activity_days = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { shortcut_id, recipients, no_activity_days })
    }
}
/// `inputBusinessAwayMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBusinessAwayMessageConstructor {
    /// Field `offline_only`.
    pub offline_only: bool,
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
    /// Field `schedule`.
    pub schedule: crate::generated::types::BusinessAwayMessageSchedule,
    /// Field `recipients`.
    pub recipients: crate::generated::types::InputBusinessRecipients,
}
impl std::fmt::Debug for InputBusinessAwayMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBusinessAwayMessageConstructor")
            .field("offline_only", &self.offline_only)
            .field("shortcut_id", &self.shortcut_id)
            .field("schedule", &self.schedule)
            .field("recipients", &self.recipients)
            .finish()
    }
}
impl InputBusinessAwayMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x832175e0;
}
impl crate::Serialize for InputBusinessAwayMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.offline_only { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.shortcut_id.serialize(out);
        self.schedule.serialize(out);
        self.recipients.serialize(out);
    }
}
impl crate::Deserialize for InputBusinessAwayMessageConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let offline_only = flags & (1u32 << 0) != 0;
        let shortcut_id = <i32>::deserialize_depth(input, depth)?;
        let schedule = <crate::generated::types::BusinessAwayMessageSchedule>::deserialize_depth(input, depth)?;
        let recipients = <crate::generated::types::InputBusinessRecipients>::deserialize_depth(input, depth)?;
        Ok(Self { offline_only, shortcut_id, schedule, recipients })
    }
}
/// `businessAwayMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessAwayMessageConstructor {
    /// Field `offline_only`.
    pub offline_only: bool,
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
    /// Field `schedule`.
    pub schedule: crate::generated::types::BusinessAwayMessageSchedule,
    /// Field `recipients`.
    pub recipients: crate::generated::types::BusinessRecipients,
}
impl std::fmt::Debug for BusinessAwayMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessAwayMessageConstructor")
            .field("offline_only", &self.offline_only)
            .field("shortcut_id", &self.shortcut_id)
            .field("schedule", &self.schedule)
            .field("recipients", &self.recipients)
            .finish()
    }
}
impl BusinessAwayMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xef156a5c;
}
impl crate::Serialize for BusinessAwayMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.offline_only { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.shortcut_id.serialize(out);
        self.schedule.serialize(out);
        self.recipients.serialize(out);
    }
}
impl crate::Deserialize for BusinessAwayMessageConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let offline_only = flags & (1u32 << 0) != 0;
        let shortcut_id = <i32>::deserialize_depth(input, depth)?;
        let schedule = <crate::generated::types::BusinessAwayMessageSchedule>::deserialize_depth(input, depth)?;
        let recipients = <crate::generated::types::BusinessRecipients>::deserialize_depth(input, depth)?;
        Ok(Self { offline_only, shortcut_id, schedule, recipients })
    }
}
/// `timezone` combinator.
#[derive(Clone, PartialEq)]
pub struct TimezoneConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `name`.
    pub name: crate::ByteString,
    /// Field `utc_offset`.
    pub utc_offset: i32,
}
impl std::fmt::Debug for TimezoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TimezoneConstructor")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("utc_offset", &self.utc_offset)
            .finish()
    }
}
impl TimezoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xff9289f5;
}
impl crate::Serialize for TimezoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.name.serialize(out);
        self.utc_offset.serialize(out);
    }
}
impl crate::Deserialize for TimezoneConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let utc_offset = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { id, name, utc_offset })
    }
}
/// `quickReply` combinator.
#[derive(Clone, PartialEq)]
pub struct QuickReplyConstructor {
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
    /// Field `shortcut`.
    pub shortcut: crate::ByteString,
    /// Field `top_message`.
    pub top_message: i32,
    /// Field `count`.
    pub count: i32,
}
impl std::fmt::Debug for QuickReplyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QuickReplyConstructor")
            .field("shortcut_id", &self.shortcut_id)
            .field("shortcut", &self.shortcut)
            .field("top_message", &self.top_message)
            .field("count", &self.count)
            .finish()
    }
}
impl QuickReplyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0697102b;
}
impl crate::Serialize for QuickReplyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.shortcut_id.serialize(out);
        self.shortcut.serialize(out);
        self.top_message.serialize(out);
        self.count.serialize(out);
    }
}
impl crate::Deserialize for QuickReplyConstructor {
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
        let shortcut = <crate::ByteString>::deserialize_depth(input, depth)?;
        let top_message = <i32>::deserialize_depth(input, depth)?;
        let count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { shortcut_id, shortcut, top_message, count })
    }
}
/// `inputQuickReplyShortcut` combinator.
#[derive(Clone, PartialEq)]
pub struct InputQuickReplyShortcutConstructor {
    /// Field `shortcut`.
    pub shortcut: crate::ByteString,
}
impl std::fmt::Debug for InputQuickReplyShortcutConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputQuickReplyShortcutConstructor")
            .field("shortcut", &self.shortcut)
            .finish()
    }
}
impl InputQuickReplyShortcutConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x24596d41;
}
impl crate::Serialize for InputQuickReplyShortcutConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.shortcut.serialize(out);
    }
}
impl crate::Deserialize for InputQuickReplyShortcutConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let shortcut = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { shortcut })
    }
}
/// `inputQuickReplyShortcutId` combinator.
#[derive(Clone, PartialEq)]
pub struct InputQuickReplyShortcutIdConstructor {
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
}
impl std::fmt::Debug for InputQuickReplyShortcutIdConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputQuickReplyShortcutIdConstructor")
            .field("shortcut_id", &self.shortcut_id)
            .finish()
    }
}
impl InputQuickReplyShortcutIdConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x01190cf1;
}
impl crate::Serialize for InputQuickReplyShortcutIdConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.shortcut_id.serialize(out);
    }
}
impl crate::Deserialize for InputQuickReplyShortcutIdConstructor {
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
/// `connectedBot` combinator.
#[derive(Clone, PartialEq)]
pub struct ConnectedBotConstructor {
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `recipients`.
    pub recipients: crate::generated::types::BusinessBotRecipients,
    /// Field `rights`.
    pub rights: crate::generated::types::BusinessBotRights,
}
impl std::fmt::Debug for ConnectedBotConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConnectedBotConstructor")
            .field("bot_id", &self.bot_id)
            .field("recipients", &self.recipients)
            .field("rights", &self.rights)
            .finish()
    }
}
impl ConnectedBotConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcd64636c;
}
impl crate::Serialize for ConnectedBotConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = 0;
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.bot_id.serialize(out);
        self.recipients.serialize(out);
        self.rights.serialize(out);
    }
}
impl crate::Deserialize for ConnectedBotConstructor {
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
        if flags & !0x00000000 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000000)); }
        let bot_id = <i64>::deserialize_depth(input, depth)?;
        let recipients = <crate::generated::types::BusinessBotRecipients>::deserialize_depth(input, depth)?;
        let rights = <crate::generated::types::BusinessBotRights>::deserialize_depth(input, depth)?;
        Ok(Self { bot_id, recipients, rights })
    }
}
/// `birthday` combinator.
#[derive(Clone, PartialEq)]
pub struct BirthdayConstructor {
    /// Field `day`.
    pub day: i32,
    /// Field `month`.
    pub month: i32,
    /// Field `year`.
    pub year: Option<i32>,
}
impl std::fmt::Debug for BirthdayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BirthdayConstructor")
            .field("day", &self.day)
            .field("month", &self.month)
            .field("year", &self.year)
            .finish()
    }
}
impl BirthdayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6c8e1e06;
}
impl crate::Serialize for BirthdayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.year.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.day.serialize(out);
        self.month.serialize(out);
        if let Some(v) = &self.year {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BirthdayConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let day = <i32>::deserialize_depth(input, depth)?;
        let month = <i32>::deserialize_depth(input, depth)?;
        let year = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { day, month, year })
    }
}
/// `botBusinessConnection` combinator.
#[derive(Clone, PartialEq)]
pub struct BotBusinessConnectionConstructor {
    /// Field `disabled`.
    pub disabled: bool,
    /// Field `connection_id`.
    pub connection_id: crate::ByteString,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `dc_id`.
    pub dc_id: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `rights`.
    pub rights: Option<crate::generated::types::BusinessBotRights>,
}
impl std::fmt::Debug for BotBusinessConnectionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotBusinessConnectionConstructor")
            .field("disabled", &self.disabled)
            .field("connection_id", &self.connection_id)
            .field("user_id", &self.user_id)
            .field("dc_id", &self.dc_id)
            .field("date", &self.date)
            .field("rights", &self.rights)
            .finish()
    }
}
impl BotBusinessConnectionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8f34b2f5;
}
impl crate::Serialize for BotBusinessConnectionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.disabled { 1u32 << 1 } else { 0 } | if self.rights.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.connection_id.serialize(out);
        self.user_id.serialize(out);
        self.dc_id.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.rights {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BotBusinessConnectionConstructor {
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
        if flags & !0x00000006 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000006)); }
        let disabled = flags & (1u32 << 1) != 0;
        let connection_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let dc_id = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let rights = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::BusinessBotRights>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { disabled, connection_id, user_id, dc_id, date, rights })
    }
}
/// `inputBusinessIntro` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBusinessIntroConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `description`.
    pub description: crate::ByteString,
    /// Field `sticker`.
    pub sticker: Option<crate::generated::types::InputDocument>,
}
impl std::fmt::Debug for InputBusinessIntroConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBusinessIntroConstructor")
            .field("title", &self.title)
            .field("description", &self.description)
            .field("sticker", &self.sticker)
            .finish()
    }
}
impl InputBusinessIntroConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x09c469cd;
}
impl crate::Serialize for InputBusinessIntroConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.sticker.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.title.serialize(out);
        self.description.serialize(out);
        if let Some(v) = &self.sticker {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBusinessIntroConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        let sticker = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputDocument>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { title, description, sticker })
    }
}
/// `businessIntro` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessIntroConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `description`.
    pub description: crate::ByteString,
    /// Field `sticker`.
    pub sticker: Option<crate::generated::types::Document>,
}
impl std::fmt::Debug for BusinessIntroConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessIntroConstructor")
            .field("title", &self.title)
            .field("description", &self.description)
            .field("sticker", &self.sticker)
            .finish()
    }
}
impl BusinessIntroConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5a0a066d;
}
impl crate::Serialize for BusinessIntroConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.sticker.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.title.serialize(out);
        self.description.serialize(out);
        if let Some(v) = &self.sticker {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BusinessIntroConstructor {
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        let sticker = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { title, description, sticker })
    }
}
/// `inputCollectibleUsername` combinator.
#[derive(Clone, PartialEq)]
pub struct InputCollectibleUsernameConstructor {
    /// Field `username`.
    pub username: crate::ByteString,
}
impl std::fmt::Debug for InputCollectibleUsernameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputCollectibleUsernameConstructor")
            .field("username", &self.username)
            .finish()
    }
}
impl InputCollectibleUsernameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe39460a9;
}
impl crate::Serialize for InputCollectibleUsernameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.username.serialize(out);
    }
}
impl crate::Deserialize for InputCollectibleUsernameConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let username = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { username })
    }
}
/// `inputCollectiblePhone` combinator.
#[derive(Clone, PartialEq)]
pub struct InputCollectiblePhoneConstructor {
    /// Field `phone`.
    pub phone: crate::ByteString,
}
impl std::fmt::Debug for InputCollectiblePhoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputCollectiblePhoneConstructor")
            .field("phone", &self.phone)
            .finish()
    }
}
impl InputCollectiblePhoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa2e214a4;
}
impl crate::Serialize for InputCollectiblePhoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.phone.serialize(out);
    }
}
impl crate::Deserialize for InputCollectiblePhoneConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let phone = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { phone })
    }
}
/// `inputBusinessBotRecipients` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBusinessBotRecipientsConstructor {
    /// Field `existing_chats`.
    pub existing_chats: bool,
    /// Field `new_chats`.
    pub new_chats: bool,
    /// Field `contacts`.
    pub contacts: bool,
    /// Field `non_contacts`.
    pub non_contacts: bool,
    /// Field `exclude_selected`.
    pub exclude_selected: bool,
    /// Field `users`.
    pub users: Option<Vec<crate::generated::types::InputUser>>,
    /// Field `exclude_users`.
    pub exclude_users: Option<Vec<crate::generated::types::InputUser>>,
}
impl std::fmt::Debug for InputBusinessBotRecipientsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBusinessBotRecipientsConstructor")
            .field("existing_chats", &self.existing_chats)
            .field("new_chats", &self.new_chats)
            .field("contacts", &self.contacts)
            .field("non_contacts", &self.non_contacts)
            .field("exclude_selected", &self.exclude_selected)
            .field("users", &self.users)
            .field("exclude_users", &self.exclude_users)
            .finish()
    }
}
impl InputBusinessBotRecipientsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc4e5921e;
}
impl crate::Serialize for InputBusinessBotRecipientsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.existing_chats { 1u32 << 0 } else { 0 } | if self.new_chats { 1u32 << 1 } else { 0 } | if self.contacts { 1u32 << 2 } else { 0 } | if self.non_contacts { 1u32 << 3 } else { 0 } | if self.exclude_selected { 1u32 << 5 } else { 0 } | if self.users.is_some() { 1u32 << 4 } else { 0 } | if self.exclude_users.is_some() { 1u32 << 6 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.users {
            v.serialize(out);
        }
        if let Some(v) = &self.exclude_users {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBusinessBotRecipientsConstructor {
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
        if flags & !0x0000007f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000007f)); }
        let existing_chats = flags & (1u32 << 0) != 0;
        let new_chats = flags & (1u32 << 1) != 0;
        let contacts = flags & (1u32 << 2) != 0;
        let non_contacts = flags & (1u32 << 3) != 0;
        let exclude_selected = flags & (1u32 << 5) != 0;
        let users = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::InputUser>>::deserialize_depth(input, depth)?) } else { None };
        let exclude_users = if flags & (1u32 << 6) != 0 { Some(<Vec<crate::generated::types::InputUser>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { existing_chats, new_chats, contacts, non_contacts, exclude_selected, users, exclude_users })
    }
}
/// `businessBotRecipients` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessBotRecipientsConstructor {
    /// Field `existing_chats`.
    pub existing_chats: bool,
    /// Field `new_chats`.
    pub new_chats: bool,
    /// Field `contacts`.
    pub contacts: bool,
    /// Field `non_contacts`.
    pub non_contacts: bool,
    /// Field `exclude_selected`.
    pub exclude_selected: bool,
    /// Field `users`.
    pub users: Option<Vec<i64>>,
    /// Field `exclude_users`.
    pub exclude_users: Option<Vec<i64>>,
}
impl std::fmt::Debug for BusinessBotRecipientsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessBotRecipientsConstructor")
            .field("existing_chats", &self.existing_chats)
            .field("new_chats", &self.new_chats)
            .field("contacts", &self.contacts)
            .field("non_contacts", &self.non_contacts)
            .field("exclude_selected", &self.exclude_selected)
            .field("users", &self.users)
            .field("exclude_users", &self.exclude_users)
            .finish()
    }
}
impl BusinessBotRecipientsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb88cf373;
}
impl crate::Serialize for BusinessBotRecipientsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.existing_chats { 1u32 << 0 } else { 0 } | if self.new_chats { 1u32 << 1 } else { 0 } | if self.contacts { 1u32 << 2 } else { 0 } | if self.non_contacts { 1u32 << 3 } else { 0 } | if self.exclude_selected { 1u32 << 5 } else { 0 } | if self.users.is_some() { 1u32 << 4 } else { 0 } | if self.exclude_users.is_some() { 1u32 << 6 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.users {
            v.serialize(out);
        }
        if let Some(v) = &self.exclude_users {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BusinessBotRecipientsConstructor {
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
        if flags & !0x0000007f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000007f)); }
        let existing_chats = flags & (1u32 << 0) != 0;
        let new_chats = flags & (1u32 << 1) != 0;
        let contacts = flags & (1u32 << 2) != 0;
        let non_contacts = flags & (1u32 << 3) != 0;
        let exclude_selected = flags & (1u32 << 5) != 0;
        let users = if flags & (1u32 << 4) != 0 { Some(<Vec<i64>>::deserialize_depth(input, depth)?) } else { None };
        let exclude_users = if flags & (1u32 << 6) != 0 { Some(<Vec<i64>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { existing_chats, new_chats, contacts, non_contacts, exclude_selected, users, exclude_users })
    }
}
/// `contactBirthday` combinator.
#[derive(Clone, PartialEq)]
pub struct ContactBirthdayConstructor {
    /// Field `contact_id`.
    pub contact_id: i64,
    /// Field `birthday`.
    pub birthday: crate::generated::types::Birthday,
}
impl std::fmt::Debug for ContactBirthdayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContactBirthdayConstructor")
            .field("contact_id", &self.contact_id)
            .field("birthday", &self.birthday)
            .finish()
    }
}
impl ContactBirthdayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1d998733;
}
impl crate::Serialize for ContactBirthdayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.contact_id.serialize(out);
        self.birthday.serialize(out);
    }
}
impl crate::Deserialize for ContactBirthdayConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let contact_id = <i64>::deserialize_depth(input, depth)?;
        let birthday = <crate::generated::types::Birthday>::deserialize_depth(input, depth)?;
        Ok(Self { contact_id, birthday })
    }
}
/// `missingInvitee` combinator.
#[derive(Clone, PartialEq)]
pub struct MissingInviteeConstructor {
    /// Field `premium_would_allow_invite`.
    pub premium_would_allow_invite: bool,
    /// Field `premium_required_for_pm`.
    pub premium_required_for_pm: bool,
    /// Field `user_id`.
    pub user_id: i64,
}
impl std::fmt::Debug for MissingInviteeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MissingInviteeConstructor")
            .field("premium_would_allow_invite", &self.premium_would_allow_invite)
            .field("premium_required_for_pm", &self.premium_required_for_pm)
            .field("user_id", &self.user_id)
            .finish()
    }
}
impl MissingInviteeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x628c9224;
}
impl crate::Serialize for MissingInviteeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.premium_would_allow_invite { 1u32 << 0 } else { 0 } | if self.premium_required_for_pm { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
    }
}
impl crate::Deserialize for MissingInviteeConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let premium_would_allow_invite = flags & (1u32 << 0) != 0;
        let premium_required_for_pm = flags & (1u32 << 1) != 0;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { premium_would_allow_invite, premium_required_for_pm, user_id })
    }
}
/// `inputBusinessChatLink` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBusinessChatLinkConstructor {
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
}
impl std::fmt::Debug for InputBusinessChatLinkConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBusinessChatLinkConstructor")
            .field("message", &self.message)
            .field("entities", &self.entities)
            .field("title", &self.title)
            .finish()
    }
}
impl InputBusinessChatLinkConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x11679fa7;
}
impl crate::Serialize for InputBusinessChatLinkConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.entities.is_some() { 1u32 << 0 } else { 0 } | if self.title.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.message.serialize(out);
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        if let Some(v) = &self.title {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBusinessChatLinkConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let title = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { message, entities, title })
    }
}
/// `businessChatLink` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessChatLinkConstructor {
    /// Field `link`.
    pub link: crate::ByteString,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `views`.
    pub views: i32,
}
impl std::fmt::Debug for BusinessChatLinkConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessChatLinkConstructor")
            .field("link", &self.link)
            .field("message", &self.message)
            .field("entities", &self.entities)
            .field("title", &self.title)
            .field("views", &self.views)
            .finish()
    }
}
impl BusinessChatLinkConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb4ae666f;
}
impl crate::Serialize for BusinessChatLinkConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.entities.is_some() { 1u32 << 0 } else { 0 } | if self.title.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.link.serialize(out);
        self.message.serialize(out);
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        self.views.serialize(out);
    }
}
impl crate::Deserialize for BusinessChatLinkConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let link = <crate::ByteString>::deserialize_depth(input, depth)?;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let title = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let views = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { link, message, entities, title, views })
    }
}
/// Fields sharing bit 0 of `flags` in `requestedPeerUser`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct RequestedPeerUserConstructorFlags0 {
    /// Field `first_name`.
    pub first_name: crate::ByteString,
    /// Field `last_name`.
    pub last_name: crate::ByteString,
}
impl std::fmt::Debug for RequestedPeerUserConstructorFlags0 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequestedPeerUserConstructorFlags0")
            .field("first_name", &self.first_name)
            .field("last_name", &self.last_name)
            .finish()
    }
}
/// `requestedPeerUser` combinator.
#[derive(Clone, PartialEq)]
pub struct RequestedPeerUserConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Shared-bit group for bit 0 of `flags`.
    pub flags_bit0: Option<RequestedPeerUserConstructorFlags0>,
    /// Field `username`.
    pub username: Option<crate::ByteString>,
    /// Field `photo`.
    pub photo: Option<crate::generated::types::Photo>,
}
impl std::fmt::Debug for RequestedPeerUserConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequestedPeerUserConstructor")
            .field("user_id", &self.user_id)
            .field("flags_bit0", &self.flags_bit0)
            .field("username", &self.username)
            .field("photo", &self.photo)
            .finish()
    }
}
impl RequestedPeerUserConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd62ff46a;
}
impl crate::Serialize for RequestedPeerUserConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.flags_bit0.is_some() { 1u32 << 0 } else { 0 } | if self.username.is_some() { 1u32 << 1 } else { 0 } | if self.photo.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
        if let Some(g) = &self.flags_bit0 {
            g.first_name.serialize(out);
        }
        if let Some(g) = &self.flags_bit0 {
            g.last_name.serialize(out);
        }
        if let Some(v) = &self.username {
            v.serialize(out);
        }
        if let Some(v) = &self.photo {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for RequestedPeerUserConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let first_name = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let last_name = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let username = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let photo = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { user_id, flags_bit0: match (first_name, last_name) { (Some(first_name), Some(last_name)) => Some(RequestedPeerUserConstructorFlags0 { first_name, last_name }), _ => None }, username, photo })
    }
}
/// `requestedPeerChat` combinator.
#[derive(Clone, PartialEq)]
pub struct RequestedPeerChatConstructor {
    /// Field `chat_id`.
    pub chat_id: i64,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `photo`.
    pub photo: Option<crate::generated::types::Photo>,
}
impl std::fmt::Debug for RequestedPeerChatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequestedPeerChatConstructor")
            .field("chat_id", &self.chat_id)
            .field("title", &self.title)
            .field("photo", &self.photo)
            .finish()
    }
}
impl RequestedPeerChatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7307544f;
}
impl crate::Serialize for RequestedPeerChatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.title.is_some() { 1u32 << 0 } else { 0 } | if self.photo.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.chat_id.serialize(out);
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.photo {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for RequestedPeerChatConstructor {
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
        if flags & !0x00000005 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000005)); }
        let chat_id = <i64>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let photo = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { chat_id, title, photo })
    }
}
/// `requestedPeerChannel` combinator.
#[derive(Clone, PartialEq)]
pub struct RequestedPeerChannelConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `username`.
    pub username: Option<crate::ByteString>,
    /// Field `photo`.
    pub photo: Option<crate::generated::types::Photo>,
}
impl std::fmt::Debug for RequestedPeerChannelConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequestedPeerChannelConstructor")
            .field("channel_id", &self.channel_id)
            .field("title", &self.title)
            .field("username", &self.username)
            .field("photo", &self.photo)
            .finish()
    }
}
impl RequestedPeerChannelConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8ba403e4;
}
impl crate::Serialize for RequestedPeerChannelConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.title.is_some() { 1u32 << 0 } else { 0 } | if self.username.is_some() { 1u32 << 1 } else { 0 } | if self.photo.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.channel_id.serialize(out);
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.username {
            v.serialize(out);
        }
        if let Some(v) = &self.photo {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for RequestedPeerChannelConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let username = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let photo = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { channel_id, title, username, photo })
    }
}
/// `sponsoredMessageReportOption` combinator.
#[derive(Clone, PartialEq)]
pub struct SponsoredMessageReportOptionConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `option`.
    pub option: crate::Bytes,
}
impl std::fmt::Debug for SponsoredMessageReportOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SponsoredMessageReportOptionConstructor")
            .field("text", &self.text)
            .field("option", &format_args!("<redacted>"))
            .finish()
    }
}
impl SponsoredMessageReportOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x430d3150;
}
impl crate::Serialize for SponsoredMessageReportOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.option.serialize(out);
    }
}
impl crate::Deserialize for SponsoredMessageReportOptionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let option = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { text, option })
    }
}
/// `reactionNotificationsFromContacts` combinator.
#[derive(Clone, PartialEq)]
pub struct ReactionNotificationsFromContactsConstructor {
}
impl std::fmt::Debug for ReactionNotificationsFromContactsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReactionNotificationsFromContactsConstructor")
            .finish()
    }
}
impl ReactionNotificationsFromContactsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbac3a61a;
}
impl crate::Serialize for ReactionNotificationsFromContactsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ReactionNotificationsFromContactsConstructor {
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
/// `reactionNotificationsFromAll` combinator.
#[derive(Clone, PartialEq)]
pub struct ReactionNotificationsFromAllConstructor {
}
impl std::fmt::Debug for ReactionNotificationsFromAllConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReactionNotificationsFromAllConstructor")
            .finish()
    }
}
impl ReactionNotificationsFromAllConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4b9e22a0;
}
impl crate::Serialize for ReactionNotificationsFromAllConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ReactionNotificationsFromAllConstructor {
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
/// `reactionsNotifySettings` combinator.
#[derive(Clone, PartialEq)]
pub struct ReactionsNotifySettingsConstructor {
    /// Field `messages_notify_from`.
    pub messages_notify_from: Option<crate::generated::types::ReactionNotificationsFrom>,
    /// Field `stories_notify_from`.
    pub stories_notify_from: Option<crate::generated::types::ReactionNotificationsFrom>,
    /// Field `poll_votes_notify_from`.
    pub poll_votes_notify_from: Option<crate::generated::types::ReactionNotificationsFrom>,
    /// Field `sound`.
    pub sound: crate::generated::types::NotificationSound,
    /// Field `show_previews`.
    pub show_previews: crate::generated::types::Bool,
}
impl std::fmt::Debug for ReactionsNotifySettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReactionsNotifySettingsConstructor")
            .field("messages_notify_from", &self.messages_notify_from)
            .field("stories_notify_from", &self.stories_notify_from)
            .field("poll_votes_notify_from", &self.poll_votes_notify_from)
            .field("sound", &self.sound)
            .field("show_previews", &self.show_previews)
            .finish()
    }
}
impl ReactionsNotifySettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x71e4ea58;
}
impl crate::Serialize for ReactionsNotifySettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.messages_notify_from.is_some() { 1u32 << 0 } else { 0 } | if self.stories_notify_from.is_some() { 1u32 << 1 } else { 0 } | if self.poll_votes_notify_from.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.messages_notify_from {
            v.serialize(out);
        }
        if let Some(v) = &self.stories_notify_from {
            v.serialize(out);
        }
        if let Some(v) = &self.poll_votes_notify_from {
            v.serialize(out);
        }
        self.sound.serialize(out);
        self.show_previews.serialize(out);
    }
}
impl crate::Deserialize for ReactionsNotifySettingsConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let messages_notify_from = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::ReactionNotificationsFrom>::deserialize_depth(input, depth)?) } else { None };
        let stories_notify_from = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ReactionNotificationsFrom>::deserialize_depth(input, depth)?) } else { None };
        let poll_votes_notify_from = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReactionNotificationsFrom>::deserialize_depth(input, depth)?) } else { None };
        let sound = <crate::generated::types::NotificationSound>::deserialize_depth(input, depth)?;
        let show_previews = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { messages_notify_from, stories_notify_from, poll_votes_notify_from, sound, show_previews })
    }
}
/// `availableEffect` combinator.
#[derive(Clone, PartialEq)]
pub struct AvailableEffectConstructor {
    /// Field `premium_required`.
    pub premium_required: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
    /// Field `static_icon_id`.
    pub static_icon_id: Option<i64>,
    /// Field `effect_sticker_id`.
    pub effect_sticker_id: i64,
    /// Field `effect_animation_id`.
    pub effect_animation_id: Option<i64>,
}
impl std::fmt::Debug for AvailableEffectConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AvailableEffectConstructor")
            .field("premium_required", &self.premium_required)
            .field("id", &self.id)
            .field("emoticon", &self.emoticon)
            .field("static_icon_id", &self.static_icon_id)
            .field("effect_sticker_id", &self.effect_sticker_id)
            .field("effect_animation_id", &self.effect_animation_id)
            .finish()
    }
}
impl AvailableEffectConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x93c3e27e;
}
impl crate::Serialize for AvailableEffectConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.premium_required { 1u32 << 2 } else { 0 } | if self.static_icon_id.is_some() { 1u32 << 0 } else { 0 } | if self.effect_animation_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.emoticon.serialize(out);
        if let Some(v) = &self.static_icon_id {
            v.serialize(out);
        }
        self.effect_sticker_id.serialize(out);
        if let Some(v) = &self.effect_animation_id {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for AvailableEffectConstructor {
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let premium_required = flags & (1u32 << 2) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let emoticon = <crate::ByteString>::deserialize_depth(input, depth)?;
        let static_icon_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let effect_sticker_id = <i64>::deserialize_depth(input, depth)?;
        let effect_animation_id = if flags & (1u32 << 1) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { premium_required, id, emoticon, static_icon_id, effect_sticker_id, effect_animation_id })
    }
}
/// Fields sharing bit 1 of `flags` in `factCheck`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct FactCheckConstructorFlags1 {
    /// Field `country`.
    pub country: crate::ByteString,
    /// Field `text`.
    pub text: crate::generated::types::TextWithEntities,
}
impl std::fmt::Debug for FactCheckConstructorFlags1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FactCheckConstructorFlags1")
            .field("country", &self.country)
            .field("text", &self.text)
            .finish()
    }
}
/// `factCheck` combinator.
#[derive(Clone, PartialEq)]
pub struct FactCheckConstructor {
    /// Field `need_check`.
    pub need_check: bool,
    /// Shared-bit group for bit 1 of `flags`.
    pub flags_bit1: Option<FactCheckConstructorFlags1>,
    /// Field `hash`.
    pub hash: i64,
}
impl std::fmt::Debug for FactCheckConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FactCheckConstructor")
            .field("need_check", &self.need_check)
            .field("flags_bit1", &self.flags_bit1)
            .field("hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl FactCheckConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb89bfccf;
}
impl crate::Serialize for FactCheckConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.need_check { 1u32 << 0 } else { 0 } | if self.flags_bit1.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(g) = &self.flags_bit1 {
            g.country.serialize(out);
        }
        if let Some(g) = &self.flags_bit1 {
            g.text.serialize(out);
        }
        self.hash.serialize(out);
    }
}
impl crate::Deserialize for FactCheckConstructor {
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let need_check = flags & (1u32 << 0) != 0;
        let country = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let text = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        let hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { need_check, flags_bit1: match (country, text) { (Some(country), Some(text)) => Some(FactCheckConstructorFlags1 { country, text }), _ => None }, hash })
    }
}
/// `starsTransactionPeerUnsupported` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionPeerUnsupportedConstructor {
}
impl std::fmt::Debug for StarsTransactionPeerUnsupportedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionPeerUnsupportedConstructor")
            .finish()
    }
}
impl StarsTransactionPeerUnsupportedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x95f2bfe4;
}
impl crate::Serialize for StarsTransactionPeerUnsupportedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarsTransactionPeerUnsupportedConstructor {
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
/// `starsTransactionPeerAppStore` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionPeerAppStoreConstructor {
}
impl std::fmt::Debug for StarsTransactionPeerAppStoreConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionPeerAppStoreConstructor")
            .finish()
    }
}
impl StarsTransactionPeerAppStoreConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb457b375;
}
impl crate::Serialize for StarsTransactionPeerAppStoreConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarsTransactionPeerAppStoreConstructor {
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
/// `starsTransactionPeerPlayMarket` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionPeerPlayMarketConstructor {
}
impl std::fmt::Debug for StarsTransactionPeerPlayMarketConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionPeerPlayMarketConstructor")
            .finish()
    }
}
impl StarsTransactionPeerPlayMarketConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7b560a0b;
}
impl crate::Serialize for StarsTransactionPeerPlayMarketConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarsTransactionPeerPlayMarketConstructor {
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
