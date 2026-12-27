/// `inputPeerNotifySettings` combinator.
#[derive(Clone, PartialEq)]
pub struct InputPeerNotifySettingsConstructor {
    /// Field `show_previews`.
    pub show_previews: Option<crate::generated::types::Bool>,
    /// Field `silent`.
    pub silent: Option<crate::generated::types::Bool>,
    /// Field `mute_until`.
    pub mute_until: Option<i32>,
    /// Field `sound`.
    pub sound: Option<crate::generated::types::NotificationSound>,
    /// Field `stories_muted`.
    pub stories_muted: Option<crate::generated::types::Bool>,
    /// Field `stories_hide_sender`.
    pub stories_hide_sender: Option<crate::generated::types::Bool>,
    /// Field `stories_sound`.
    pub stories_sound: Option<crate::generated::types::NotificationSound>,
}
impl std::fmt::Debug for InputPeerNotifySettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPeerNotifySettingsConstructor")
            .field("show_previews", &self.show_previews)
            .field("silent", &self.silent)
            .field("mute_until", &self.mute_until)
            .field("sound", &self.sound)
            .field("stories_muted", &self.stories_muted)
            .field("stories_hide_sender", &self.stories_hide_sender)
            .field("stories_sound", &self.stories_sound)
            .finish()
    }
}
impl InputPeerNotifySettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcacb6ae2;
}
impl crate::Serialize for InputPeerNotifySettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.show_previews.is_some() { 1u32 << 0 } else { 0 } | if self.silent.is_some() { 1u32 << 1 } else { 0 } | if self.mute_until.is_some() { 1u32 << 2 } else { 0 } | if self.sound.is_some() { 1u32 << 3 } else { 0 } | if self.stories_muted.is_some() { 1u32 << 6 } else { 0 } | if self.stories_hide_sender.is_some() { 1u32 << 7 } else { 0 } | if self.stories_sound.is_some() { 1u32 << 8 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.show_previews {
            v.serialize(out);
        }
        if let Some(v) = &self.silent {
            v.serialize(out);
        }
        if let Some(v) = &self.mute_until {
            v.serialize(out);
        }
        if let Some(v) = &self.sound {
            v.serialize(out);
        }
        if let Some(v) = &self.stories_muted {
            v.serialize(out);
        }
        if let Some(v) = &self.stories_hide_sender {
            v.serialize(out);
        }
        if let Some(v) = &self.stories_sound {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputPeerNotifySettingsConstructor {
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
        if flags & !0x000001cf != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000001cf)); }
        let show_previews = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let silent = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let mute_until = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let sound = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::NotificationSound>::deserialize_depth(input, depth)?) } else { None };
        let stories_muted = if flags & (1u32 << 6) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let stories_hide_sender = if flags & (1u32 << 7) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let stories_sound = if flags & (1u32 << 8) != 0 { Some(<crate::generated::types::NotificationSound>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { show_previews, silent, mute_until, sound, stories_muted, stories_hide_sender, stories_sound })
    }
}
/// `peerNotifySettings` combinator.
#[derive(Clone, PartialEq)]
pub struct PeerNotifySettingsConstructor {
    /// Field `show_previews`.
    pub show_previews: Option<crate::generated::types::Bool>,
    /// Field `silent`.
    pub silent: Option<crate::generated::types::Bool>,
    /// Field `mute_until`.
    pub mute_until: Option<i32>,
    /// Field `ios_sound`.
    pub ios_sound: Option<crate::generated::types::NotificationSound>,
    /// Field `android_sound`.
    pub android_sound: Option<crate::generated::types::NotificationSound>,
    /// Field `other_sound`.
    pub other_sound: Option<crate::generated::types::NotificationSound>,
    /// Field `stories_muted`.
    pub stories_muted: Option<crate::generated::types::Bool>,
    /// Field `stories_hide_sender`.
    pub stories_hide_sender: Option<crate::generated::types::Bool>,
    /// Field `stories_ios_sound`.
    pub stories_ios_sound: Option<crate::generated::types::NotificationSound>,
    /// Field `stories_android_sound`.
    pub stories_android_sound: Option<crate::generated::types::NotificationSound>,
    /// Field `stories_other_sound`.
    pub stories_other_sound: Option<crate::generated::types::NotificationSound>,
}
impl std::fmt::Debug for PeerNotifySettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeerNotifySettingsConstructor")
            .field("show_previews", &self.show_previews)
            .field("silent", &self.silent)
            .field("mute_until", &self.mute_until)
            .field("ios_sound", &self.ios_sound)
            .field("android_sound", &self.android_sound)
            .field("other_sound", &self.other_sound)
            .field("stories_muted", &self.stories_muted)
            .field("stories_hide_sender", &self.stories_hide_sender)
            .field("stories_ios_sound", &self.stories_ios_sound)
            .field("stories_android_sound", &self.stories_android_sound)
            .field("stories_other_sound", &self.stories_other_sound)
            .finish()
    }
}
impl PeerNotifySettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x99622c0c;
}
impl crate::Serialize for PeerNotifySettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.show_previews.is_some() { 1u32 << 0 } else { 0 } | if self.silent.is_some() { 1u32 << 1 } else { 0 } | if self.mute_until.is_some() { 1u32 << 2 } else { 0 } | if self.ios_sound.is_some() { 1u32 << 3 } else { 0 } | if self.android_sound.is_some() { 1u32 << 4 } else { 0 } | if self.other_sound.is_some() { 1u32 << 5 } else { 0 } | if self.stories_muted.is_some() { 1u32 << 6 } else { 0 } | if self.stories_hide_sender.is_some() { 1u32 << 7 } else { 0 } | if self.stories_ios_sound.is_some() { 1u32 << 8 } else { 0 } | if self.stories_android_sound.is_some() { 1u32 << 9 } else { 0 } | if self.stories_other_sound.is_some() { 1u32 << 10 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.show_previews {
            v.serialize(out);
        }
        if let Some(v) = &self.silent {
            v.serialize(out);
        }
        if let Some(v) = &self.mute_until {
            v.serialize(out);
        }
        if let Some(v) = &self.ios_sound {
            v.serialize(out);
        }
        if let Some(v) = &self.android_sound {
            v.serialize(out);
        }
        if let Some(v) = &self.other_sound {
            v.serialize(out);
        }
        if let Some(v) = &self.stories_muted {
            v.serialize(out);
        }
        if let Some(v) = &self.stories_hide_sender {
            v.serialize(out);
        }
        if let Some(v) = &self.stories_ios_sound {
            v.serialize(out);
        }
        if let Some(v) = &self.stories_android_sound {
            v.serialize(out);
        }
        if let Some(v) = &self.stories_other_sound {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PeerNotifySettingsConstructor {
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
        if flags & !0x000007ff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000007ff)); }
        let show_previews = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let silent = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let mute_until = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let ios_sound = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::NotificationSound>::deserialize_depth(input, depth)?) } else { None };
        let android_sound = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::NotificationSound>::deserialize_depth(input, depth)?) } else { None };
        let other_sound = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::NotificationSound>::deserialize_depth(input, depth)?) } else { None };
        let stories_muted = if flags & (1u32 << 6) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let stories_hide_sender = if flags & (1u32 << 7) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let stories_ios_sound = if flags & (1u32 << 8) != 0 { Some(<crate::generated::types::NotificationSound>::deserialize_depth(input, depth)?) } else { None };
        let stories_android_sound = if flags & (1u32 << 9) != 0 { Some(<crate::generated::types::NotificationSound>::deserialize_depth(input, depth)?) } else { None };
        let stories_other_sound = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::NotificationSound>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { show_previews, silent, mute_until, ios_sound, android_sound, other_sound, stories_muted, stories_hide_sender, stories_ios_sound, stories_android_sound, stories_other_sound })
    }
}
/// Fields sharing bit 9 of `flags` in `peerSettings`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct PeerSettingsConstructorFlags9 {
    /// Field `request_chat_title`.
    pub request_chat_title: crate::ByteString,
    /// Field `request_chat_date`.
    pub request_chat_date: i32,
}
impl std::fmt::Debug for PeerSettingsConstructorFlags9 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeerSettingsConstructorFlags9")
            .field("request_chat_title", &self.request_chat_title)
            .field("request_chat_date", &self.request_chat_date)
            .finish()
    }
}
/// Fields sharing bit 13 of `flags` in `peerSettings`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct PeerSettingsConstructorFlags13 {
    /// Field `business_bot_id`.
    pub business_bot_id: i64,
    /// Field `business_bot_manage_url`.
    pub business_bot_manage_url: crate::ByteString,
}
impl std::fmt::Debug for PeerSettingsConstructorFlags13 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeerSettingsConstructorFlags13")
            .field("business_bot_id", &self.business_bot_id)
            .field("business_bot_manage_url", &self.business_bot_manage_url)
            .finish()
    }
}
/// `peerSettings` combinator.
#[derive(Clone, PartialEq)]
pub struct PeerSettingsConstructor {
    /// Field `report_spam`.
    pub report_spam: bool,
    /// Field `add_contact`.
    pub add_contact: bool,
    /// Field `block_contact`.
    pub block_contact: bool,
    /// Field `share_contact`.
    pub share_contact: bool,
    /// Field `need_contacts_exception`.
    pub need_contacts_exception: bool,
    /// Field `report_geo`.
    pub report_geo: bool,
    /// Field `autoarchived`.
    pub autoarchived: bool,
    /// Field `invite_members`.
    pub invite_members: bool,
    /// Field `request_chat_broadcast`.
    pub request_chat_broadcast: bool,
    /// Field `business_bot_paused`.
    pub business_bot_paused: bool,
    /// Field `business_bot_can_reply`.
    pub business_bot_can_reply: bool,
    /// Field `geo_distance`.
    pub geo_distance: Option<i32>,
    /// Shared-bit group for bit 9 of `flags`.
    pub flags_bit9: Option<PeerSettingsConstructorFlags9>,
    /// Shared-bit group for bit 13 of `flags`.
    pub flags_bit13: Option<PeerSettingsConstructorFlags13>,
    /// Field `charge_paid_message_stars`.
    pub charge_paid_message_stars: Option<i64>,
    /// Field `registration_month`.
    pub registration_month: Option<crate::ByteString>,
    /// Field `phone_country`.
    pub phone_country: Option<crate::ByteString>,
    /// Field `name_change_date`.
    pub name_change_date: Option<i32>,
    /// Field `photo_change_date`.
    pub photo_change_date: Option<i32>,
}
impl std::fmt::Debug for PeerSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeerSettingsConstructor")
            .field("report_spam", &self.report_spam)
            .field("add_contact", &self.add_contact)
            .field("block_contact", &self.block_contact)
            .field("share_contact", &self.share_contact)
            .field("need_contacts_exception", &self.need_contacts_exception)
            .field("report_geo", &self.report_geo)
            .field("autoarchived", &self.autoarchived)
            .field("invite_members", &self.invite_members)
            .field("request_chat_broadcast", &self.request_chat_broadcast)
            .field("business_bot_paused", &self.business_bot_paused)
            .field("business_bot_can_reply", &self.business_bot_can_reply)
            .field("geo_distance", &self.geo_distance)
            .field("flags_bit9", &self.flags_bit9)
            .field("flags_bit13", &self.flags_bit13)
            .field("charge_paid_message_stars", &self.charge_paid_message_stars)
            .field("registration_month", &self.registration_month)
            .field("phone_country", &self.phone_country)
            .field("name_change_date", &self.name_change_date)
            .field("photo_change_date", &self.photo_change_date)
            .finish()
    }
}
impl PeerSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf47741f7;
}
impl crate::Serialize for PeerSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.report_spam { 1u32 << 0 } else { 0 } | if self.add_contact { 1u32 << 1 } else { 0 } | if self.block_contact { 1u32 << 2 } else { 0 } | if self.share_contact { 1u32 << 3 } else { 0 } | if self.need_contacts_exception { 1u32 << 4 } else { 0 } | if self.report_geo { 1u32 << 5 } else { 0 } | if self.autoarchived { 1u32 << 7 } else { 0 } | if self.invite_members { 1u32 << 8 } else { 0 } | if self.request_chat_broadcast { 1u32 << 10 } else { 0 } | if self.business_bot_paused { 1u32 << 11 } else { 0 } | if self.business_bot_can_reply { 1u32 << 12 } else { 0 } | if self.geo_distance.is_some() { 1u32 << 6 } else { 0 } | if self.flags_bit9.is_some() { 1u32 << 9 } else { 0 } | if self.flags_bit13.is_some() { 1u32 << 13 } else { 0 } | if self.charge_paid_message_stars.is_some() { 1u32 << 14 } else { 0 } | if self.registration_month.is_some() { 1u32 << 15 } else { 0 } | if self.phone_country.is_some() { 1u32 << 16 } else { 0 } | if self.name_change_date.is_some() { 1u32 << 17 } else { 0 } | if self.photo_change_date.is_some() { 1u32 << 18 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.geo_distance {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit9 {
            g.request_chat_title.serialize(out);
        }
        if let Some(g) = &self.flags_bit9 {
            g.request_chat_date.serialize(out);
        }
        if let Some(g) = &self.flags_bit13 {
            g.business_bot_id.serialize(out);
        }
        if let Some(g) = &self.flags_bit13 {
            g.business_bot_manage_url.serialize(out);
        }
        if let Some(v) = &self.charge_paid_message_stars {
            v.serialize(out);
        }
        if let Some(v) = &self.registration_month {
            v.serialize(out);
        }
        if let Some(v) = &self.phone_country {
            v.serialize(out);
        }
        if let Some(v) = &self.name_change_date {
            v.serialize(out);
        }
        if let Some(v) = &self.photo_change_date {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PeerSettingsConstructor {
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
        if flags & !0x0007ffff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0007ffff)); }
        let report_spam = flags & (1u32 << 0) != 0;
        let add_contact = flags & (1u32 << 1) != 0;
        let block_contact = flags & (1u32 << 2) != 0;
        let share_contact = flags & (1u32 << 3) != 0;
        let need_contacts_exception = flags & (1u32 << 4) != 0;
        let report_geo = flags & (1u32 << 5) != 0;
        let autoarchived = flags & (1u32 << 7) != 0;
        let invite_members = flags & (1u32 << 8) != 0;
        let request_chat_broadcast = flags & (1u32 << 10) != 0;
        let business_bot_paused = flags & (1u32 << 11) != 0;
        let business_bot_can_reply = flags & (1u32 << 12) != 0;
        let geo_distance = if flags & (1u32 << 6) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let request_chat_title = if flags & (1u32 << 9) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let request_chat_date = if flags & (1u32 << 9) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let business_bot_id = if flags & (1u32 << 13) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let business_bot_manage_url = if flags & (1u32 << 13) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let charge_paid_message_stars = if flags & (1u32 << 14) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let registration_month = if flags & (1u32 << 15) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let phone_country = if flags & (1u32 << 16) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let name_change_date = if flags & (1u32 << 17) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let photo_change_date = if flags & (1u32 << 18) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { report_spam, add_contact, block_contact, share_contact, need_contacts_exception, report_geo, autoarchived, invite_members, request_chat_broadcast, business_bot_paused, business_bot_can_reply, geo_distance, flags_bit9: match (request_chat_title, request_chat_date) { (Some(request_chat_title), Some(request_chat_date)) => Some(PeerSettingsConstructorFlags9 { request_chat_title, request_chat_date }), _ => None }, flags_bit13: match (business_bot_id, business_bot_manage_url) { (Some(business_bot_id), Some(business_bot_manage_url)) => Some(PeerSettingsConstructorFlags13 { business_bot_id, business_bot_manage_url }), _ => None }, charge_paid_message_stars, registration_month, phone_country, name_change_date, photo_change_date })
    }
}
/// `wallPaper` combinator.
#[derive(Clone, PartialEq)]
pub struct WallPaperConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `creator`.
    pub creator: bool,
    /// Field `default`.
    pub default: bool,
    /// Field `pattern`.
    pub pattern: bool,
    /// Field `dark`.
    pub dark: bool,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `slug`.
    pub slug: crate::ByteString,
    /// Field `document`.
    pub document: crate::generated::types::Document,
    /// Field `settings`.
    pub settings: Option<crate::generated::types::WallPaperSettings>,
}
impl std::fmt::Debug for WallPaperConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WallPaperConstructor")
            .field("id", &self.id)
            .field("creator", &self.creator)
            .field("default", &self.default)
            .field("pattern", &self.pattern)
            .field("dark", &self.dark)
            .field("access_hash", &format_args!("<redacted>"))
            .field("slug", &self.slug)
            .field("document", &self.document)
            .field("settings", &self.settings)
            .finish()
    }
}
impl WallPaperConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa437c3ed;
}
impl crate::Serialize for WallPaperConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        let flags_out: u32 = if self.creator { 1u32 << 0 } else { 0 } | if self.default { 1u32 << 1 } else { 0 } | if self.pattern { 1u32 << 3 } else { 0 } | if self.dark { 1u32 << 4 } else { 0 } | if self.settings.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.access_hash.serialize(out);
        self.slug.serialize(out);
        self.document.serialize(out);
        if let Some(v) = &self.settings {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for WallPaperConstructor {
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
        let flags = u32::deserialize_depth(input, depth)?;
        if flags & !0x0000001f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000001f)); }
        let creator = flags & (1u32 << 0) != 0;
        let default = flags & (1u32 << 1) != 0;
        let pattern = flags & (1u32 << 3) != 0;
        let dark = flags & (1u32 << 4) != 0;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let slug = <crate::ByteString>::deserialize_depth(input, depth)?;
        let document = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        let settings = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::WallPaperSettings>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { id, creator, default, pattern, dark, access_hash, slug, document, settings })
    }
}
/// `wallPaperNoFile` combinator.
#[derive(Clone, PartialEq)]
pub struct WallPaperNoFileConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `default`.
    pub default: bool,
    /// Field `dark`.
    pub dark: bool,
    /// Field `settings`.
    pub settings: Option<crate::generated::types::WallPaperSettings>,
}
impl std::fmt::Debug for WallPaperNoFileConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WallPaperNoFileConstructor")
            .field("id", &self.id)
            .field("default", &self.default)
            .field("dark", &self.dark)
            .field("settings", &self.settings)
            .finish()
    }
}
impl WallPaperNoFileConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe0804116;
}
impl crate::Serialize for WallPaperNoFileConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        let flags_out: u32 = if self.default { 1u32 << 1 } else { 0 } | if self.dark { 1u32 << 4 } else { 0 } | if self.settings.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.settings {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for WallPaperNoFileConstructor {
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
        let flags = u32::deserialize_depth(input, depth)?;
        if flags & !0x00000016 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000016)); }
        let default = flags & (1u32 << 1) != 0;
        let dark = flags & (1u32 << 4) != 0;
        let settings = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::WallPaperSettings>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { id, default, dark, settings })
    }
}
/// `inputReportReasonSpam` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReportReasonSpamConstructor {
}
impl std::fmt::Debug for InputReportReasonSpamConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReportReasonSpamConstructor")
            .finish()
    }
}
impl InputReportReasonSpamConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x58dbcab8;
}
impl crate::Serialize for InputReportReasonSpamConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputReportReasonSpamConstructor {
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
/// `inputReportReasonViolence` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReportReasonViolenceConstructor {
}
impl std::fmt::Debug for InputReportReasonViolenceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReportReasonViolenceConstructor")
            .finish()
    }
}
impl InputReportReasonViolenceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1e22c78d;
}
impl crate::Serialize for InputReportReasonViolenceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputReportReasonViolenceConstructor {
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
/// `inputReportReasonPornography` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReportReasonPornographyConstructor {
}
impl std::fmt::Debug for InputReportReasonPornographyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReportReasonPornographyConstructor")
            .finish()
    }
}
impl InputReportReasonPornographyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2e59d922;
}
impl crate::Serialize for InputReportReasonPornographyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputReportReasonPornographyConstructor {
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
/// `inputReportReasonChildAbuse` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReportReasonChildAbuseConstructor {
}
impl std::fmt::Debug for InputReportReasonChildAbuseConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReportReasonChildAbuseConstructor")
            .finish()
    }
}
impl InputReportReasonChildAbuseConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xadf44ee3;
}
impl crate::Serialize for InputReportReasonChildAbuseConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputReportReasonChildAbuseConstructor {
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
/// `inputReportReasonOther` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReportReasonOtherConstructor {
}
impl std::fmt::Debug for InputReportReasonOtherConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReportReasonOtherConstructor")
            .finish()
    }
}
impl InputReportReasonOtherConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc1e4a2b1;
}
impl crate::Serialize for InputReportReasonOtherConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputReportReasonOtherConstructor {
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
/// `inputReportReasonCopyright` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReportReasonCopyrightConstructor {
}
impl std::fmt::Debug for InputReportReasonCopyrightConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReportReasonCopyrightConstructor")
            .finish()
    }
}
impl InputReportReasonCopyrightConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9b89f93a;
}
impl crate::Serialize for InputReportReasonCopyrightConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputReportReasonCopyrightConstructor {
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
/// `inputReportReasonGeoIrrelevant` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReportReasonGeoIrrelevantConstructor {
}
impl std::fmt::Debug for InputReportReasonGeoIrrelevantConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReportReasonGeoIrrelevantConstructor")
            .finish()
    }
}
impl InputReportReasonGeoIrrelevantConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdbd4feed;
}
impl crate::Serialize for InputReportReasonGeoIrrelevantConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputReportReasonGeoIrrelevantConstructor {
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
/// `inputReportReasonFake` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReportReasonFakeConstructor {
}
impl std::fmt::Debug for InputReportReasonFakeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReportReasonFakeConstructor")
            .finish()
    }
}
impl InputReportReasonFakeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf5ddd6e7;
}
impl crate::Serialize for InputReportReasonFakeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputReportReasonFakeConstructor {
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
/// `inputReportReasonIllegalDrugs` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReportReasonIllegalDrugsConstructor {
}
impl std::fmt::Debug for InputReportReasonIllegalDrugsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReportReasonIllegalDrugsConstructor")
            .finish()
    }
}
impl InputReportReasonIllegalDrugsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0a8eb2be;
}
impl crate::Serialize for InputReportReasonIllegalDrugsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputReportReasonIllegalDrugsConstructor {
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
/// `inputReportReasonPersonalDetails` combinator.
#[derive(Clone, PartialEq)]
pub struct InputReportReasonPersonalDetailsConstructor {
}
impl std::fmt::Debug for InputReportReasonPersonalDetailsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputReportReasonPersonalDetailsConstructor")
            .finish()
    }
}
impl InputReportReasonPersonalDetailsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9ec7863d;
}
impl crate::Serialize for InputReportReasonPersonalDetailsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputReportReasonPersonalDetailsConstructor {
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
/// Fields sharing bit 6 of `flags2` in `userFull`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct UserFullConstructorFlags26 {
    /// Field `personal_channel_id`.
    pub personal_channel_id: i64,
    /// Field `personal_channel_message`.
    pub personal_channel_message: i32,
}
impl std::fmt::Debug for UserFullConstructorFlags26 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UserFullConstructorFlags26")
            .field("personal_channel_id", &self.personal_channel_id)
            .field("personal_channel_message", &self.personal_channel_message)
            .finish()
    }
}
/// Fields sharing bit 18 of `flags2` in `userFull`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct UserFullConstructorFlags218 {
    /// Field `stars_my_pending_rating`.
    pub stars_my_pending_rating: crate::generated::types::StarsRating,
    /// Field `stars_my_pending_rating_date`.
    pub stars_my_pending_rating_date: i32,
}
impl std::fmt::Debug for UserFullConstructorFlags218 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UserFullConstructorFlags218")
            .field("stars_my_pending_rating", &self.stars_my_pending_rating)
            .field("stars_my_pending_rating_date", &self.stars_my_pending_rating_date)
            .finish()
    }
}
/// `userFull` combinator.
#[derive(Clone, PartialEq)]
pub struct UserFullConstructor {
    /// Field `blocked`.
    pub blocked: bool,
    /// Field `phone_calls_available`.
    pub phone_calls_available: bool,
    /// Field `phone_calls_private`.
    pub phone_calls_private: bool,
    /// Field `can_pin_message`.
    pub can_pin_message: bool,
    /// Field `has_scheduled`.
    pub has_scheduled: bool,
    /// Field `video_calls_available`.
    pub video_calls_available: bool,
    /// Field `voice_messages_forbidden`.
    pub voice_messages_forbidden: bool,
    /// Field `translations_disabled`.
    pub translations_disabled: bool,
    /// Field `stories_pinned_available`.
    pub stories_pinned_available: bool,
    /// Field `blocked_my_stories_from`.
    pub blocked_my_stories_from: bool,
    /// Field `wallpaper_overridden`.
    pub wallpaper_overridden: bool,
    /// Field `contact_require_premium`.
    pub contact_require_premium: bool,
    /// Field `read_dates_private`.
    pub read_dates_private: bool,
    /// Field `sponsored_enabled`.
    pub sponsored_enabled: bool,
    /// Field `can_view_revenue`.
    pub can_view_revenue: bool,
    /// Field `bot_can_manage_emoji_status`.
    pub bot_can_manage_emoji_status: bool,
    /// Field `display_gifts_button`.
    pub display_gifts_button: bool,
    /// Field `noforwards_my_enabled`.
    pub noforwards_my_enabled: bool,
    /// Field `noforwards_peer_enabled`.
    pub noforwards_peer_enabled: bool,
    /// Field `unofficial_security_risk`.
    pub unofficial_security_risk: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `about`.
    pub about: Option<crate::ByteString>,
    /// Field `settings`.
    pub settings: crate::generated::types::PeerSettings,
    /// Field `personal_photo`.
    pub personal_photo: Option<crate::generated::types::Photo>,
    /// Field `profile_photo`.
    pub profile_photo: Option<crate::generated::types::Photo>,
    /// Field `fallback_photo`.
    pub fallback_photo: Option<crate::generated::types::Photo>,
    /// Field `notify_settings`.
    pub notify_settings: crate::generated::types::PeerNotifySettings,
    /// Field `bot_info`.
    pub bot_info: Option<crate::generated::types::BotInfo>,
    /// Field `pinned_msg_id`.
    pub pinned_msg_id: Option<i32>,
    /// Field `common_chats_count`.
    pub common_chats_count: i32,
    /// Field `folder_id`.
    pub folder_id: Option<i32>,
    /// Field `ttl_period`.
    pub ttl_period: Option<i32>,
    /// Field `theme`.
    pub theme: Option<crate::generated::types::ChatTheme>,
    /// Field `private_forward_name`.
    pub private_forward_name: Option<crate::ByteString>,
    /// Field `bot_group_admin_rights`.
    pub bot_group_admin_rights: Option<crate::generated::types::ChatAdminRights>,
    /// Field `bot_broadcast_admin_rights`.
    pub bot_broadcast_admin_rights: Option<crate::generated::types::ChatAdminRights>,
    /// Field `wallpaper`.
    pub wallpaper: Option<crate::generated::types::WallPaper>,
    /// Field `stories`.
    pub stories: Option<crate::generated::types::PeerStories>,
    /// Field `business_work_hours`.
    pub business_work_hours: Option<crate::generated::types::BusinessWorkHours>,
    /// Field `business_location`.
    pub business_location: Option<crate::generated::types::BusinessLocation>,
    /// Field `business_greeting_message`.
    pub business_greeting_message: Option<crate::generated::types::BusinessGreetingMessage>,
    /// Field `business_away_message`.
    pub business_away_message: Option<crate::generated::types::BusinessAwayMessage>,
    /// Field `business_intro`.
    pub business_intro: Option<crate::generated::types::BusinessIntro>,
    /// Field `birthday`.
    pub birthday: Option<crate::generated::types::Birthday>,
    /// Shared-bit group for bit 6 of `flags2`.
    pub flags2_bit6: Option<UserFullConstructorFlags26>,
    /// Field `stargifts_count`.
    pub stargifts_count: Option<i32>,
    /// Field `starref_program`.
    pub starref_program: Option<crate::generated::types::StarRefProgram>,
    /// Field `bot_verification`.
    pub bot_verification: Option<crate::generated::types::BotVerification>,
    /// Field `send_paid_messages_stars`.
    pub send_paid_messages_stars: Option<i64>,
    /// Field `disallowed_gifts`.
    pub disallowed_gifts: Option<crate::generated::types::DisallowedGiftsSettings>,
    /// Field `stars_rating`.
    pub stars_rating: Option<crate::generated::types::StarsRating>,
    /// Shared-bit group for bit 18 of `flags2`.
    pub flags2_bit18: Option<UserFullConstructorFlags218>,
    /// Field `main_tab`.
    pub main_tab: Option<crate::generated::types::ProfileTab>,
    /// Field `saved_music`.
    pub saved_music: Option<crate::generated::types::Document>,
    /// Field `note`.
    pub note: Option<crate::generated::types::TextWithEntities>,
    /// Field `bot_manager_id`.
    pub bot_manager_id: Option<i64>,
}
impl std::fmt::Debug for UserFullConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UserFullConstructor")
            .field("blocked", &self.blocked)
            .field("phone_calls_available", &self.phone_calls_available)
            .field("phone_calls_private", &self.phone_calls_private)
            .field("can_pin_message", &self.can_pin_message)
            .field("has_scheduled", &self.has_scheduled)
            .field("video_calls_available", &self.video_calls_available)
            .field("voice_messages_forbidden", &self.voice_messages_forbidden)
            .field("translations_disabled", &self.translations_disabled)
            .field("stories_pinned_available", &self.stories_pinned_available)
            .field("blocked_my_stories_from", &self.blocked_my_stories_from)
            .field("wallpaper_overridden", &self.wallpaper_overridden)
            .field("contact_require_premium", &self.contact_require_premium)
            .field("read_dates_private", &self.read_dates_private)
            .field("sponsored_enabled", &self.sponsored_enabled)
            .field("can_view_revenue", &self.can_view_revenue)
            .field("bot_can_manage_emoji_status", &self.bot_can_manage_emoji_status)
            .field("display_gifts_button", &self.display_gifts_button)
            .field("noforwards_my_enabled", &self.noforwards_my_enabled)
            .field("noforwards_peer_enabled", &self.noforwards_peer_enabled)
            .field("unofficial_security_risk", &self.unofficial_security_risk)
            .field("id", &self.id)
            .field("about", &self.about)
            .field("settings", &self.settings)
            .field("personal_photo", &self.personal_photo)
            .field("profile_photo", &self.profile_photo)
            .field("fallback_photo", &self.fallback_photo)
            .field("notify_settings", &self.notify_settings)
            .field("bot_info", &self.bot_info)
            .field("pinned_msg_id", &self.pinned_msg_id)
            .field("common_chats_count", &self.common_chats_count)
            .field("folder_id", &self.folder_id)
            .field("ttl_period", &self.ttl_period)
            .field("theme", &self.theme)
            .field("private_forward_name", &self.private_forward_name)
            .field("bot_group_admin_rights", &self.bot_group_admin_rights)
            .field("bot_broadcast_admin_rights", &self.bot_broadcast_admin_rights)
            .field("wallpaper", &self.wallpaper)
            .field("stories", &self.stories)
            .field("business_work_hours", &self.business_work_hours)
            .field("business_location", &self.business_location)
            .field("business_greeting_message", &self.business_greeting_message)
            .field("business_away_message", &self.business_away_message)
            .field("business_intro", &self.business_intro)
            .field("birthday", &self.birthday)
            .field("flags2_bit6", &self.flags2_bit6)
            .field("stargifts_count", &self.stargifts_count)
            .field("starref_program", &self.starref_program)
            .field("bot_verification", &self.bot_verification)
            .field("send_paid_messages_stars", &self.send_paid_messages_stars)
            .field("disallowed_gifts", &self.disallowed_gifts)
            .field("stars_rating", &self.stars_rating)
            .field("flags2_bit18", &self.flags2_bit18)
            .field("main_tab", &self.main_tab)
            .field("saved_music", &self.saved_music)
            .field("note", &self.note)
            .field("bot_manager_id", &self.bot_manager_id)
            .finish()
    }
}
impl UserFullConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x06cbe645;
}
impl crate::Serialize for UserFullConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.blocked { 1u32 << 0 } else { 0 } | if self.phone_calls_available { 1u32 << 4 } else { 0 } | if self.phone_calls_private { 1u32 << 5 } else { 0 } | if self.can_pin_message { 1u32 << 7 } else { 0 } | if self.has_scheduled { 1u32 << 12 } else { 0 } | if self.video_calls_available { 1u32 << 13 } else { 0 } | if self.voice_messages_forbidden { 1u32 << 20 } else { 0 } | if self.translations_disabled { 1u32 << 23 } else { 0 } | if self.stories_pinned_available { 1u32 << 26 } else { 0 } | if self.blocked_my_stories_from { 1u32 << 27 } else { 0 } | if self.wallpaper_overridden { 1u32 << 28 } else { 0 } | if self.contact_require_premium { 1u32 << 29 } else { 0 } | if self.read_dates_private { 1u32 << 30 } else { 0 } | if self.about.is_some() { 1u32 << 1 } else { 0 } | if self.personal_photo.is_some() { 1u32 << 21 } else { 0 } | if self.profile_photo.is_some() { 1u32 << 2 } else { 0 } | if self.fallback_photo.is_some() { 1u32 << 22 } else { 0 } | if self.bot_info.is_some() { 1u32 << 3 } else { 0 } | if self.pinned_msg_id.is_some() { 1u32 << 6 } else { 0 } | if self.folder_id.is_some() { 1u32 << 11 } else { 0 } | if self.ttl_period.is_some() { 1u32 << 14 } else { 0 } | if self.theme.is_some() { 1u32 << 15 } else { 0 } | if self.private_forward_name.is_some() { 1u32 << 16 } else { 0 } | if self.bot_group_admin_rights.is_some() { 1u32 << 17 } else { 0 } | if self.bot_broadcast_admin_rights.is_some() { 1u32 << 18 } else { 0 } | if self.wallpaper.is_some() { 1u32 << 24 } else { 0 } | if self.stories.is_some() { 1u32 << 25 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        let flags2_out: u32 = if self.sponsored_enabled { 1u32 << 7 } else { 0 } | if self.can_view_revenue { 1u32 << 9 } else { 0 } | if self.bot_can_manage_emoji_status { 1u32 << 10 } else { 0 } | if self.display_gifts_button { 1u32 << 16 } else { 0 } | if self.noforwards_my_enabled { 1u32 << 23 } else { 0 } | if self.noforwards_peer_enabled { 1u32 << 24 } else { 0 } | if self.unofficial_security_risk { 1u32 << 26 } else { 0 } | if self.business_work_hours.is_some() { 1u32 << 0 } else { 0 } | if self.business_location.is_some() { 1u32 << 1 } else { 0 } | if self.business_greeting_message.is_some() { 1u32 << 2 } else { 0 } | if self.business_away_message.is_some() { 1u32 << 3 } else { 0 } | if self.business_intro.is_some() { 1u32 << 4 } else { 0 } | if self.birthday.is_some() { 1u32 << 5 } else { 0 } | if self.flags2_bit6.is_some() { 1u32 << 6 } else { 0 } | if self.stargifts_count.is_some() { 1u32 << 8 } else { 0 } | if self.starref_program.is_some() { 1u32 << 11 } else { 0 } | if self.bot_verification.is_some() { 1u32 << 12 } else { 0 } | if self.send_paid_messages_stars.is_some() { 1u32 << 14 } else { 0 } | if self.disallowed_gifts.is_some() { 1u32 << 15 } else { 0 } | if self.stars_rating.is_some() { 1u32 << 17 } else { 0 } | if self.flags2_bit18.is_some() { 1u32 << 18 } else { 0 } | if self.main_tab.is_some() { 1u32 << 20 } else { 0 } | if self.saved_music.is_some() { 1u32 << 21 } else { 0 } | if self.note.is_some() { 1u32 << 22 } else { 0 } | if self.bot_manager_id.is_some() { 1u32 << 25 } else { 0 };
        out.extend_from_slice(&flags2_out.to_le_bytes());
        self.id.serialize(out);
        if let Some(v) = &self.about {
            v.serialize(out);
        }
        self.settings.serialize(out);
        if let Some(v) = &self.personal_photo {
            v.serialize(out);
        }
        if let Some(v) = &self.profile_photo {
            v.serialize(out);
        }
        if let Some(v) = &self.fallback_photo {
            v.serialize(out);
        }
        self.notify_settings.serialize(out);
        if let Some(v) = &self.bot_info {
            v.serialize(out);
        }
        if let Some(v) = &self.pinned_msg_id {
            v.serialize(out);
        }
        self.common_chats_count.serialize(out);
        if let Some(v) = &self.folder_id {
            v.serialize(out);
        }
        if let Some(v) = &self.ttl_period {
            v.serialize(out);
        }
        if let Some(v) = &self.theme {
            v.serialize(out);
        }
        if let Some(v) = &self.private_forward_name {
            v.serialize(out);
        }
        if let Some(v) = &self.bot_group_admin_rights {
            v.serialize(out);
        }
        if let Some(v) = &self.bot_broadcast_admin_rights {
            v.serialize(out);
        }
        if let Some(v) = &self.wallpaper {
            v.serialize(out);
        }
        if let Some(v) = &self.stories {
            v.serialize(out);
        }
        if let Some(v) = &self.business_work_hours {
            v.serialize(out);
        }
        if let Some(v) = &self.business_location {
            v.serialize(out);
        }
        if let Some(v) = &self.business_greeting_message {
            v.serialize(out);
        }
        if let Some(v) = &self.business_away_message {
            v.serialize(out);
        }
        if let Some(v) = &self.business_intro {
            v.serialize(out);
        }
        if let Some(v) = &self.birthday {
            v.serialize(out);
        }
        if let Some(g) = &self.flags2_bit6 {
            g.personal_channel_id.serialize(out);
        }
        if let Some(g) = &self.flags2_bit6 {
            g.personal_channel_message.serialize(out);
        }
        if let Some(v) = &self.stargifts_count {
            v.serialize(out);
        }
        if let Some(v) = &self.starref_program {
            v.serialize(out);
        }
        if let Some(v) = &self.bot_verification {
            v.serialize(out);
        }
        if let Some(v) = &self.send_paid_messages_stars {
            v.serialize(out);
        }
        if let Some(v) = &self.disallowed_gifts {
            v.serialize(out);
        }
        if let Some(v) = &self.stars_rating {
            v.serialize(out);
        }
        if let Some(g) = &self.flags2_bit18 {
            g.stars_my_pending_rating.serialize(out);
        }
        if let Some(g) = &self.flags2_bit18 {
            g.stars_my_pending_rating_date.serialize(out);
        }
        if let Some(v) = &self.main_tab {
            v.serialize(out);
        }
        if let Some(v) = &self.saved_music {
            v.serialize(out);
        }
        if let Some(v) = &self.note {
            v.serialize(out);
        }
        if let Some(v) = &self.bot_manager_id {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UserFullConstructor {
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
        if flags & !0x7ff7f8ff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x7ff7f8ff)); }
        let blocked = flags & (1u32 << 0) != 0;
        let phone_calls_available = flags & (1u32 << 4) != 0;
        let phone_calls_private = flags & (1u32 << 5) != 0;
        let can_pin_message = flags & (1u32 << 7) != 0;
        let has_scheduled = flags & (1u32 << 12) != 0;
        let video_calls_available = flags & (1u32 << 13) != 0;
        let voice_messages_forbidden = flags & (1u32 << 20) != 0;
        let translations_disabled = flags & (1u32 << 23) != 0;
        let stories_pinned_available = flags & (1u32 << 26) != 0;
        let blocked_my_stories_from = flags & (1u32 << 27) != 0;
        let wallpaper_overridden = flags & (1u32 << 28) != 0;
        let contact_require_premium = flags & (1u32 << 29) != 0;
        let read_dates_private = flags & (1u32 << 30) != 0;
        let flags2 = u32::deserialize_depth(input, depth)?;
        if flags2 & !0x07f7dfff != 0 { return Err(crate::Error::UnknownFlagBits(flags2 & !0x07f7dfff)); }
        let sponsored_enabled = flags2 & (1u32 << 7) != 0;
        let can_view_revenue = flags2 & (1u32 << 9) != 0;
        let bot_can_manage_emoji_status = flags2 & (1u32 << 10) != 0;
        let display_gifts_button = flags2 & (1u32 << 16) != 0;
        let noforwards_my_enabled = flags2 & (1u32 << 23) != 0;
        let noforwards_peer_enabled = flags2 & (1u32 << 24) != 0;
        let unofficial_security_risk = flags2 & (1u32 << 26) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let about = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let settings = <crate::generated::types::PeerSettings>::deserialize_depth(input, depth)?;
        let personal_photo = if flags & (1u32 << 21) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        let profile_photo = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        let fallback_photo = if flags & (1u32 << 22) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        let notify_settings = <crate::generated::types::PeerNotifySettings>::deserialize_depth(input, depth)?;
        let bot_info = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::BotInfo>::deserialize_depth(input, depth)?) } else { None };
        let pinned_msg_id = if flags & (1u32 << 6) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let common_chats_count = <i32>::deserialize_depth(input, depth)?;
        let folder_id = if flags & (1u32 << 11) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let ttl_period = if flags & (1u32 << 14) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let theme = if flags & (1u32 << 15) != 0 { Some(<crate::generated::types::ChatTheme>::deserialize_depth(input, depth)?) } else { None };
        let private_forward_name = if flags & (1u32 << 16) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let bot_group_admin_rights = if flags & (1u32 << 17) != 0 { Some(<crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?) } else { None };
        let bot_broadcast_admin_rights = if flags & (1u32 << 18) != 0 { Some(<crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?) } else { None };
        let wallpaper = if flags & (1u32 << 24) != 0 { Some(<crate::generated::types::WallPaper>::deserialize_depth(input, depth)?) } else { None };
        let stories = if flags & (1u32 << 25) != 0 { Some(<crate::generated::types::PeerStories>::deserialize_depth(input, depth)?) } else { None };
        let business_work_hours = if flags2 & (1u32 << 0) != 0 { Some(<crate::generated::types::BusinessWorkHours>::deserialize_depth(input, depth)?) } else { None };
        let business_location = if flags2 & (1u32 << 1) != 0 { Some(<crate::generated::types::BusinessLocation>::deserialize_depth(input, depth)?) } else { None };
        let business_greeting_message = if flags2 & (1u32 << 2) != 0 { Some(<crate::generated::types::BusinessGreetingMessage>::deserialize_depth(input, depth)?) } else { None };
        let business_away_message = if flags2 & (1u32 << 3) != 0 { Some(<crate::generated::types::BusinessAwayMessage>::deserialize_depth(input, depth)?) } else { None };
        let business_intro = if flags2 & (1u32 << 4) != 0 { Some(<crate::generated::types::BusinessIntro>::deserialize_depth(input, depth)?) } else { None };
        let birthday = if flags2 & (1u32 << 5) != 0 { Some(<crate::generated::types::Birthday>::deserialize_depth(input, depth)?) } else { None };
        let personal_channel_id = if flags2 & (1u32 << 6) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let personal_channel_message = if flags2 & (1u32 << 6) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let stargifts_count = if flags2 & (1u32 << 8) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let starref_program = if flags2 & (1u32 << 11) != 0 { Some(<crate::generated::types::StarRefProgram>::deserialize_depth(input, depth)?) } else { None };
        let bot_verification = if flags2 & (1u32 << 12) != 0 { Some(<crate::generated::types::BotVerification>::deserialize_depth(input, depth)?) } else { None };
        let send_paid_messages_stars = if flags2 & (1u32 << 14) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let disallowed_gifts = if flags2 & (1u32 << 15) != 0 { Some(<crate::generated::types::DisallowedGiftsSettings>::deserialize_depth(input, depth)?) } else { None };
        let stars_rating = if flags2 & (1u32 << 17) != 0 { Some(<crate::generated::types::StarsRating>::deserialize_depth(input, depth)?) } else { None };
        let stars_my_pending_rating = if flags2 & (1u32 << 18) != 0 { Some(<crate::generated::types::StarsRating>::deserialize_depth(input, depth)?) } else { None };
        let stars_my_pending_rating_date = if flags2 & (1u32 << 18) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let main_tab = if flags2 & (1u32 << 20) != 0 { Some(<crate::generated::types::ProfileTab>::deserialize_depth(input, depth)?) } else { None };
        let saved_music = if flags2 & (1u32 << 21) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        let note = if flags2 & (1u32 << 22) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        let bot_manager_id = if flags2 & (1u32 << 25) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { blocked, phone_calls_available, phone_calls_private, can_pin_message, has_scheduled, video_calls_available, voice_messages_forbidden, translations_disabled, stories_pinned_available, blocked_my_stories_from, wallpaper_overridden, contact_require_premium, read_dates_private, sponsored_enabled, can_view_revenue, bot_can_manage_emoji_status, display_gifts_button, noforwards_my_enabled, noforwards_peer_enabled, unofficial_security_risk, id, about, settings, personal_photo, profile_photo, fallback_photo, notify_settings, bot_info, pinned_msg_id, common_chats_count, folder_id, ttl_period, theme, private_forward_name, bot_group_admin_rights, bot_broadcast_admin_rights, wallpaper, stories, business_work_hours, business_location, business_greeting_message, business_away_message, business_intro, birthday, flags2_bit6: match (personal_channel_id, personal_channel_message) { (Some(personal_channel_id), Some(personal_channel_message)) => Some(UserFullConstructorFlags26 { personal_channel_id, personal_channel_message }), _ => None }, stargifts_count, starref_program, bot_verification, send_paid_messages_stars, disallowed_gifts, stars_rating, flags2_bit18: match (stars_my_pending_rating, stars_my_pending_rating_date) { (Some(stars_my_pending_rating), Some(stars_my_pending_rating_date)) => Some(UserFullConstructorFlags218 { stars_my_pending_rating, stars_my_pending_rating_date }), _ => None }, main_tab, saved_music, note, bot_manager_id })
    }
}
/// `contact` combinator.
#[derive(Clone, PartialEq)]
pub struct ContactConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `mutual`.
    pub mutual: crate::generated::types::Bool,
}
impl std::fmt::Debug for ContactConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContactConstructor")
            .field("user_id", &self.user_id)
            .field("mutual", &self.mutual)
            .finish()
    }
}
impl ContactConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x145ade0b;
}
impl crate::Serialize for ContactConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.mutual.serialize(out);
    }
}
impl crate::Deserialize for ContactConstructor {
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
        let mutual = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, mutual })
    }
}
/// `importedContact` combinator.
#[derive(Clone, PartialEq)]
pub struct ImportedContactConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `client_id`.
    pub client_id: i64,
}
impl std::fmt::Debug for ImportedContactConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImportedContactConstructor")
            .field("user_id", &self.user_id)
            .field("client_id", &self.client_id)
            .finish()
    }
}
impl ImportedContactConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc13e3c50;
}
impl crate::Serialize for ImportedContactConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.client_id.serialize(out);
    }
}
impl crate::Deserialize for ImportedContactConstructor {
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
        let client_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, client_id })
    }
}
/// `contactStatus` combinator.
#[derive(Clone, PartialEq)]
pub struct ContactStatusConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `status`.
    pub status: crate::generated::types::UserStatus,
}
impl std::fmt::Debug for ContactStatusConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContactStatusConstructor")
            .field("user_id", &self.user_id)
            .field("status", &self.status)
            .finish()
    }
}
impl ContactStatusConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x16d9703b;
}
impl crate::Serialize for ContactStatusConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.status.serialize(out);
    }
}
impl crate::Deserialize for ContactStatusConstructor {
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
        let status = <crate::generated::types::UserStatus>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, status })
    }
}
/// `inputMessagesFilterEmpty` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterEmptyConstructor {
}
impl std::fmt::Debug for InputMessagesFilterEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterEmptyConstructor")
            .finish()
    }
}
impl InputMessagesFilterEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x57e2f66c;
}
impl crate::Serialize for InputMessagesFilterEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterEmptyConstructor {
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
/// `inputMessagesFilterPhotos` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterPhotosConstructor {
}
impl std::fmt::Debug for InputMessagesFilterPhotosConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterPhotosConstructor")
            .finish()
    }
}
impl InputMessagesFilterPhotosConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9609a51c;
}
impl crate::Serialize for InputMessagesFilterPhotosConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterPhotosConstructor {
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
/// `inputMessagesFilterVideo` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterVideoConstructor {
}
impl std::fmt::Debug for InputMessagesFilterVideoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterVideoConstructor")
            .finish()
    }
}
impl InputMessagesFilterVideoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9fc00e65;
}
impl crate::Serialize for InputMessagesFilterVideoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterVideoConstructor {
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
/// `inputMessagesFilterPhotoVideo` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterPhotoVideoConstructor {
}
impl std::fmt::Debug for InputMessagesFilterPhotoVideoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterPhotoVideoConstructor")
            .finish()
    }
}
impl InputMessagesFilterPhotoVideoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x56e9f0e4;
}
impl crate::Serialize for InputMessagesFilterPhotoVideoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterPhotoVideoConstructor {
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
/// `inputMessagesFilterDocument` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterDocumentConstructor {
}
impl std::fmt::Debug for InputMessagesFilterDocumentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterDocumentConstructor")
            .finish()
    }
}
impl InputMessagesFilterDocumentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9eddf188;
}
impl crate::Serialize for InputMessagesFilterDocumentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterDocumentConstructor {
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
/// `inputMessagesFilterUrl` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterUrlConstructor {
}
impl std::fmt::Debug for InputMessagesFilterUrlConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterUrlConstructor")
            .finish()
    }
}
impl InputMessagesFilterUrlConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7ef0dd87;
}
impl crate::Serialize for InputMessagesFilterUrlConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterUrlConstructor {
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
/// `inputMessagesFilterGif` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterGifConstructor {
}
impl std::fmt::Debug for InputMessagesFilterGifConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterGifConstructor")
            .finish()
    }
}
impl InputMessagesFilterGifConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xffc86587;
}
impl crate::Serialize for InputMessagesFilterGifConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterGifConstructor {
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
/// `inputMessagesFilterVoice` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterVoiceConstructor {
}
impl std::fmt::Debug for InputMessagesFilterVoiceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterVoiceConstructor")
            .finish()
    }
}
impl InputMessagesFilterVoiceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x50f5c392;
}
impl crate::Serialize for InputMessagesFilterVoiceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterVoiceConstructor {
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
/// `inputMessagesFilterMusic` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterMusicConstructor {
}
impl std::fmt::Debug for InputMessagesFilterMusicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterMusicConstructor")
            .finish()
    }
}
impl InputMessagesFilterMusicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3751b49e;
}
impl crate::Serialize for InputMessagesFilterMusicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterMusicConstructor {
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
/// `inputMessagesFilterChatPhotos` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterChatPhotosConstructor {
}
impl std::fmt::Debug for InputMessagesFilterChatPhotosConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterChatPhotosConstructor")
            .finish()
    }
}
impl InputMessagesFilterChatPhotosConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3a20ecb8;
}
impl crate::Serialize for InputMessagesFilterChatPhotosConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterChatPhotosConstructor {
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
/// `inputMessagesFilterPhoneCalls` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterPhoneCallsConstructor {
    /// Field `missed`.
    pub missed: bool,
}
impl std::fmt::Debug for InputMessagesFilterPhoneCallsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterPhoneCallsConstructor")
            .field("missed", &self.missed)
            .finish()
    }
}
impl InputMessagesFilterPhoneCallsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x80c99768;
}
impl crate::Serialize for InputMessagesFilterPhoneCallsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.missed { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
    }
}
impl crate::Deserialize for InputMessagesFilterPhoneCallsConstructor {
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
        let missed = flags & (1u32 << 0) != 0;
        Ok(Self { missed })
    }
}
/// `inputMessagesFilterRoundVoice` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterRoundVoiceConstructor {
}
impl std::fmt::Debug for InputMessagesFilterRoundVoiceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterRoundVoiceConstructor")
            .finish()
    }
}
impl InputMessagesFilterRoundVoiceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7a7c17a4;
}
impl crate::Serialize for InputMessagesFilterRoundVoiceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterRoundVoiceConstructor {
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
/// `inputMessagesFilterRoundVideo` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterRoundVideoConstructor {
}
impl std::fmt::Debug for InputMessagesFilterRoundVideoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterRoundVideoConstructor")
            .finish()
    }
}
impl InputMessagesFilterRoundVideoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb549da53;
}
impl crate::Serialize for InputMessagesFilterRoundVideoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterRoundVideoConstructor {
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
/// `inputMessagesFilterMyMentions` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterMyMentionsConstructor {
}
impl std::fmt::Debug for InputMessagesFilterMyMentionsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterMyMentionsConstructor")
            .finish()
    }
}
impl InputMessagesFilterMyMentionsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc1f8e69a;
}
impl crate::Serialize for InputMessagesFilterMyMentionsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterMyMentionsConstructor {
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
/// `inputMessagesFilterGeo` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterGeoConstructor {
}
impl std::fmt::Debug for InputMessagesFilterGeoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterGeoConstructor")
            .finish()
    }
}
impl InputMessagesFilterGeoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe7026d0d;
}
impl crate::Serialize for InputMessagesFilterGeoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterGeoConstructor {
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
/// `inputMessagesFilterContacts` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterContactsConstructor {
}
impl std::fmt::Debug for InputMessagesFilterContactsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterContactsConstructor")
            .finish()
    }
}
impl InputMessagesFilterContactsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe062db83;
}
impl crate::Serialize for InputMessagesFilterContactsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterContactsConstructor {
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
/// `inputMessagesFilterPinned` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterPinnedConstructor {
}
impl std::fmt::Debug for InputMessagesFilterPinnedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterPinnedConstructor")
            .finish()
    }
}
impl InputMessagesFilterPinnedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1bb00451;
}
impl crate::Serialize for InputMessagesFilterPinnedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterPinnedConstructor {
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
/// `inputMessagesFilterPoll` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessagesFilterPollConstructor {
}
impl std::fmt::Debug for InputMessagesFilterPollConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagesFilterPollConstructor")
            .finish()
    }
}
impl InputMessagesFilterPollConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfa2bc90a;
}
impl crate::Serialize for InputMessagesFilterPollConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagesFilterPollConstructor {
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
/// `updateNewMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateNewMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl std::fmt::Debug for UpdateNewMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateNewMessageConstructor")
            .field("message", &self.message)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
}
impl UpdateNewMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1f2b0afd;
}
impl crate::Serialize for UpdateNewMessageConstructor {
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
impl crate::Deserialize for UpdateNewMessageConstructor {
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
/// `updateMessageID` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateMessageIDConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `random_id`.
    pub random_id: i64,
}
impl std::fmt::Debug for UpdateMessageIDConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateMessageIDConstructor")
            .field("id", &self.id)
            .field("random_id", &self.random_id)
            .finish()
    }
}
impl UpdateMessageIDConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4e90bfd6;
}
impl crate::Serialize for UpdateMessageIDConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.random_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateMessageIDConstructor {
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
/// `updateDeleteMessages` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateDeleteMessagesConstructor {
    /// Field `messages`.
    pub messages: Vec<i32>,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl std::fmt::Debug for UpdateDeleteMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDeleteMessagesConstructor")
            .field("messages", &self.messages)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
}
impl UpdateDeleteMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa20db0e5;
}
impl crate::Serialize for UpdateDeleteMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.messages.serialize(out);
        self.pts.serialize(out);
        self.pts_count.serialize(out);
    }
}
impl crate::Deserialize for UpdateDeleteMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { messages, pts, pts_count })
    }
}
/// `updateUserTyping` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateUserTypingConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `action`.
    pub action: crate::generated::types::SendMessageAction,
}
impl std::fmt::Debug for UpdateUserTypingConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateUserTypingConstructor")
            .field("user_id", &self.user_id)
            .field("top_msg_id", &self.top_msg_id)
            .field("action", &self.action)
            .finish()
    }
}
impl UpdateUserTypingConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2a17bf5c;
}
impl crate::Serialize for UpdateUserTypingConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.top_msg_id.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
        if let Some(v) = &self.top_msg_id {
            v.serialize(out);
        }
        self.action.serialize(out);
    }
}
impl crate::Deserialize for UpdateUserTypingConstructor {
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
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let action = <crate::generated::types::SendMessageAction>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, top_msg_id, action })
    }
}
/// `updateChatUserTyping` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateChatUserTypingConstructor {
    /// Field `chat_id`.
    pub chat_id: i64,
    /// Field `from_id`.
    pub from_id: crate::generated::types::Peer,
    /// Field `action`.
    pub action: crate::generated::types::SendMessageAction,
}
impl std::fmt::Debug for UpdateChatUserTypingConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChatUserTypingConstructor")
            .field("chat_id", &self.chat_id)
            .field("from_id", &self.from_id)
            .field("action", &self.action)
            .finish()
    }
}
impl UpdateChatUserTypingConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x83487af0;
}
impl crate::Serialize for UpdateChatUserTypingConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat_id.serialize(out);
        self.from_id.serialize(out);
        self.action.serialize(out);
    }
}
impl crate::Deserialize for UpdateChatUserTypingConstructor {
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
        let from_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let action = <crate::generated::types::SendMessageAction>::deserialize_depth(input, depth)?;
        Ok(Self { chat_id, from_id, action })
    }
}
/// `updateChatParticipants` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateChatParticipantsConstructor {
    /// Field `participants`.
    pub participants: crate::generated::types::ChatParticipants,
}
impl std::fmt::Debug for UpdateChatParticipantsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChatParticipantsConstructor")
            .field("participants", &self.participants)
            .finish()
    }
}
impl UpdateChatParticipantsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x07761198;
}
impl crate::Serialize for UpdateChatParticipantsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.participants.serialize(out);
    }
}
impl crate::Deserialize for UpdateChatParticipantsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let participants = <crate::generated::types::ChatParticipants>::deserialize_depth(input, depth)?;
        Ok(Self { participants })
    }
}
/// `updateUserStatus` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateUserStatusConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `status`.
    pub status: crate::generated::types::UserStatus,
}
impl std::fmt::Debug for UpdateUserStatusConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateUserStatusConstructor")
            .field("user_id", &self.user_id)
            .field("status", &self.status)
            .finish()
    }
}
impl UpdateUserStatusConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe5bdf8de;
}
impl crate::Serialize for UpdateUserStatusConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.status.serialize(out);
    }
}
impl crate::Deserialize for UpdateUserStatusConstructor {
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
        let status = <crate::generated::types::UserStatus>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, status })
    }
}
/// `updateUserName` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateUserNameConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `first_name`.
    pub first_name: crate::ByteString,
    /// Field `last_name`.
    pub last_name: crate::ByteString,
    /// Field `usernames`.
    pub usernames: Vec<crate::generated::types::Username>,
}
impl std::fmt::Debug for UpdateUserNameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateUserNameConstructor")
            .field("user_id", &self.user_id)
            .field("first_name", &self.first_name)
            .field("last_name", &self.last_name)
            .field("usernames", &self.usernames)
            .finish()
    }
}
impl UpdateUserNameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa7848924;
}
impl crate::Serialize for UpdateUserNameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.first_name.serialize(out);
        self.last_name.serialize(out);
        self.usernames.serialize(out);
    }
}
impl crate::Deserialize for UpdateUserNameConstructor {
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
        let first_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let last_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let usernames = <Vec<crate::generated::types::Username>>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, first_name, last_name, usernames })
    }
}
/// Fields sharing bit 0 of `flags` in `updateNewAuthorization`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct UpdateNewAuthorizationConstructorFlags0 {
    /// Field `date`.
    pub date: i32,
    /// Field `device`.
    pub device: crate::ByteString,
    /// Field `location`.
    pub location: crate::ByteString,
}
impl std::fmt::Debug for UpdateNewAuthorizationConstructorFlags0 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateNewAuthorizationConstructorFlags0")
            .field("date", &self.date)
            .field("device", &self.device)
            .field("location", &self.location)
            .finish()
    }
}
/// `updateNewAuthorization` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateNewAuthorizationConstructor {
    /// Shared-bit group for bit 0 of `flags`.
    pub unconfirmed: Option<UpdateNewAuthorizationConstructorFlags0>,
    /// Field `hash`.
    pub hash: i64,
}
impl std::fmt::Debug for UpdateNewAuthorizationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateNewAuthorizationConstructor")
            .field("unconfirmed", &self.unconfirmed)
            .field("hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl UpdateNewAuthorizationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8951abef;
}
impl crate::Serialize for UpdateNewAuthorizationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.unconfirmed.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.hash.serialize(out);
        if let Some(g) = &self.unconfirmed {
            g.date.serialize(out);
        }
        if let Some(g) = &self.unconfirmed {
            g.device.serialize(out);
        }
        if let Some(g) = &self.unconfirmed {
            g.location.serialize(out);
        }
    }
}
impl crate::Deserialize for UpdateNewAuthorizationConstructor {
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
        let hash = <i64>::deserialize_depth(input, depth)?;
        let date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let device = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let location = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { unconfirmed: match (date, device, location) { (Some(date), Some(device), Some(location)) => Some(UpdateNewAuthorizationConstructorFlags0 { date, device, location }), _ => None }, hash })
    }
}
/// `updateNewEncryptedMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateNewEncryptedMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::EncryptedMessage,
    /// Field `qts`.
    pub qts: i32,
}
impl std::fmt::Debug for UpdateNewEncryptedMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateNewEncryptedMessageConstructor")
            .field("message", &self.message)
            .field("qts", &self.qts)
            .finish()
    }
}
impl UpdateNewEncryptedMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x12bcbd9a;
}
impl crate::Serialize for UpdateNewEncryptedMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
        self.qts.serialize(out);
    }
}
impl crate::Deserialize for UpdateNewEncryptedMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let message = <crate::generated::types::EncryptedMessage>::deserialize_depth(input, depth)?;
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { message, qts })
    }
}
/// `updateEncryptedChatTyping` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateEncryptedChatTypingConstructor {
    /// Field `chat_id`.
    pub chat_id: i32,
}
impl std::fmt::Debug for UpdateEncryptedChatTypingConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateEncryptedChatTypingConstructor")
            .field("chat_id", &self.chat_id)
            .finish()
    }
}
impl UpdateEncryptedChatTypingConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1710f156;
}
impl crate::Serialize for UpdateEncryptedChatTypingConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat_id.serialize(out);
    }
}
impl crate::Deserialize for UpdateEncryptedChatTypingConstructor {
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
        Ok(Self { chat_id })
    }
}
/// `updateEncryption` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateEncryptionConstructor {
    /// Field `chat`.
    pub chat: crate::generated::types::EncryptedChat,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for UpdateEncryptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateEncryptionConstructor")
            .field("chat", &self.chat)
            .field("date", &self.date)
            .finish()
    }
}
impl UpdateEncryptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb4a2e88d;
}
impl crate::Serialize for UpdateEncryptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for UpdateEncryptionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let chat = <crate::generated::types::EncryptedChat>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { chat, date })
    }
}
/// `updateEncryptedMessagesRead` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateEncryptedMessagesReadConstructor {
    /// Field `chat_id`.
    pub chat_id: i32,
    /// Field `max_date`.
    pub max_date: i32,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for UpdateEncryptedMessagesReadConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateEncryptedMessagesReadConstructor")
            .field("chat_id", &self.chat_id)
            .field("max_date", &self.max_date)
            .field("date", &self.date)
            .finish()
    }
}
impl UpdateEncryptedMessagesReadConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x38fe25b7;
}
impl crate::Serialize for UpdateEncryptedMessagesReadConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.chat_id.serialize(out);
        self.max_date.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for UpdateEncryptedMessagesReadConstructor {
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
        let max_date = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { chat_id, max_date, date })
    }
}
/// `updateChatParticipantAdd` combinator.
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateChatParticipantAddConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChatParticipantAddConstructor")
            .field("chat_id", &self.chat_id)
            .field("user_id", &self.user_id)
            .field("inviter_id", &self.inviter_id)
            .field("date", &self.date)
            .field("version", &self.version)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateChatParticipantDeleteConstructor {
    /// Field `chat_id`.
    pub chat_id: i64,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `version`.
    pub version: i32,
}
impl std::fmt::Debug for UpdateChatParticipantDeleteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChatParticipantDeleteConstructor")
            .field("chat_id", &self.chat_id)
            .field("user_id", &self.user_id)
            .field("version", &self.version)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateDcOptionsConstructor {
    /// Field `dc_options`.
    pub dc_options: Vec<crate::generated::types::DcOption>,
}
impl std::fmt::Debug for UpdateDcOptionsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDcOptionsConstructor")
            .field("dc_options", &self.dc_options)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateNotifySettingsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::NotifyPeer,
    /// Field `notify_settings`.
    pub notify_settings: crate::generated::types::PeerNotifySettings,
}
impl std::fmt::Debug for UpdateNotifySettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateNotifySettingsConstructor")
            .field("peer", &self.peer)
            .field("notify_settings", &self.notify_settings)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateServiceNotificationConstructor {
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
impl std::fmt::Debug for UpdateServiceNotificationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateServiceNotificationConstructor")
            .field("popup", &self.popup)
            .field("invert_media", &self.invert_media)
            .field("inbox_date", &self.inbox_date)
            .field("type_", &self.type_)
            .field("message", &self.message)
            .field("media", &self.media)
            .field("entities", &self.entities)
            .finish()
    }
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
        let flags_out: u32 = if self.popup { 1u32 << 0 } else { 0 } | if self.invert_media { 1u32 << 2 } else { 0 } | if self.inbox_date.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let popup = flags & (1u32 << 0) != 0;
        let invert_media = flags & (1u32 << 2) != 0;
        let inbox_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let media = <crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?;
        let entities = <Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?;
        Ok(Self { popup, invert_media, inbox_date, type_, message, media, entities })
    }
}
/// `updatePrivacy` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdatePrivacyConstructor {
    /// Field `key`.
    pub key: crate::generated::types::PrivacyKey,
    /// Field `rules`.
    pub rules: Vec<crate::generated::types::PrivacyRule>,
}
impl std::fmt::Debug for UpdatePrivacyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePrivacyConstructor")
            .field("key", &format_args!("<redacted>"))
            .field("rules", &self.rules)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateUserPhoneConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `phone`.
    pub phone: crate::ByteString,
}
impl std::fmt::Debug for UpdateUserPhoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateUserPhoneConstructor")
            .field("user_id", &self.user_id)
            .field("phone", &self.phone)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateReadHistoryInboxConstructor {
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
impl std::fmt::Debug for UpdateReadHistoryInboxConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadHistoryInboxConstructor")
            .field("folder_id", &self.folder_id)
            .field("peer", &self.peer)
            .field("top_msg_id", &self.top_msg_id)
            .field("max_id", &self.max_id)
            .field("still_unread_count", &self.still_unread_count)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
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
        let flags_out: u32 = if self.folder_id.is_some() { 1u32 << 0 } else { 0 } | if self.top_msg_id.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let folder_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let max_id = <i32>::deserialize_depth(input, depth)?;
        let still_unread_count = <i32>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { folder_id, peer, top_msg_id, max_id, still_unread_count, pts, pts_count })
    }
}
/// `updateReadHistoryOutbox` combinator.
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateReadHistoryOutboxConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadHistoryOutboxConstructor")
            .field("peer", &self.peer)
            .field("max_id", &self.max_id)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateWebPageConstructor {
    /// Field `webpage`.
    pub webpage: crate::generated::types::WebPage,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl std::fmt::Debug for UpdateWebPageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateWebPageConstructor")
            .field("webpage", &self.webpage)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateReadMessagesContentsConstructor {
    /// Field `messages`.
    pub messages: Vec<i32>,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
    /// Field `date`.
    pub date: Option<i32>,
}
impl std::fmt::Debug for UpdateReadMessagesContentsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadMessagesContentsConstructor")
            .field("messages", &self.messages)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .field("date", &self.date)
            .finish()
    }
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
        let flags_out: u32 = if self.date.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        let date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { messages, pts, pts_count, date })
    }
}
/// `updateChannelTooLong` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateChannelTooLongConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `pts`.
    pub pts: Option<i32>,
}
impl std::fmt::Debug for UpdateChannelTooLongConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChannelTooLongConstructor")
            .field("channel_id", &self.channel_id)
            .field("pts", &self.pts)
            .finish()
    }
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
        let flags_out: u32 = if self.pts.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let pts = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { channel_id, pts })
    }
}
/// `updateChannel` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateChannelConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
}
impl std::fmt::Debug for UpdateChannelConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChannelConstructor")
            .field("channel_id", &self.channel_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateNewChannelMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl std::fmt::Debug for UpdateNewChannelMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateNewChannelMessageConstructor")
            .field("message", &self.message)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateReadChannelInboxConstructor {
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
impl std::fmt::Debug for UpdateReadChannelInboxConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadChannelInboxConstructor")
            .field("folder_id", &self.folder_id)
            .field("channel_id", &self.channel_id)
            .field("max_id", &self.max_id)
            .field("still_unread_count", &self.still_unread_count)
            .field("pts", &self.pts)
            .finish()
    }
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
        let flags_out: u32 = if self.folder_id.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let folder_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let max_id = <i32>::deserialize_depth(input, depth)?;
        let still_unread_count = <i32>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { folder_id, channel_id, max_id, still_unread_count, pts })
    }
}
/// `updateDeleteChannelMessages` combinator.
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateDeleteChannelMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDeleteChannelMessagesConstructor")
            .field("channel_id", &self.channel_id)
            .field("messages", &self.messages)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateChannelMessageViewsConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `id`.
    pub id: i32,
    /// Field `views`.
    pub views: i32,
}
impl std::fmt::Debug for UpdateChannelMessageViewsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChannelMessageViewsConstructor")
            .field("channel_id", &self.channel_id)
            .field("id", &self.id)
            .field("views", &self.views)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateChatParticipantAdminConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChatParticipantAdminConstructor")
            .field("chat_id", &self.chat_id)
            .field("user_id", &self.user_id)
            .field("is_admin", &self.is_admin)
            .field("version", &self.version)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateNewStickerSetConstructor {
    /// Field `stickerset`.
    pub stickerset: crate::generated::types::messages::StickerSet,
}
impl std::fmt::Debug for UpdateNewStickerSetConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateNewStickerSetConstructor")
            .field("stickerset", &self.stickerset)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateStickerSetsOrderConstructor {
    /// Field `masks`.
    pub masks: bool,
    /// Field `emojis`.
    pub emojis: bool,
    /// Field `order`.
    pub order: Vec<i64>,
}
impl std::fmt::Debug for UpdateStickerSetsOrderConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateStickerSetsOrderConstructor")
            .field("masks", &self.masks)
            .field("emojis", &self.emojis)
            .field("order", &self.order)
            .finish()
    }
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
        let flags_out: u32 = if self.masks { 1u32 << 0 } else { 0 } | if self.emojis { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let masks = flags & (1u32 << 0) != 0;
        let emojis = flags & (1u32 << 1) != 0;
        let order = <Vec<i64>>::deserialize_depth(input, depth)?;
        Ok(Self { masks, emojis, order })
    }
}
/// `updateStickerSets` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateStickerSetsConstructor {
    /// Field `masks`.
    pub masks: bool,
    /// Field `emojis`.
    pub emojis: bool,
}
impl std::fmt::Debug for UpdateStickerSetsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateStickerSetsConstructor")
            .field("masks", &self.masks)
            .field("emojis", &self.emojis)
            .finish()
    }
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
        let flags_out: u32 = if self.masks { 1u32 << 0 } else { 0 } | if self.emojis { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let masks = flags & (1u32 << 0) != 0;
        let emojis = flags & (1u32 << 1) != 0;
        Ok(Self { masks, emojis })
    }
}
/// `updateSavedGifs` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateSavedGifsConstructor {
}
impl std::fmt::Debug for UpdateSavedGifsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateSavedGifsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateBotInlineQueryConstructor {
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
impl std::fmt::Debug for UpdateBotInlineQueryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotInlineQueryConstructor")
            .field("query_id", &self.query_id)
            .field("user_id", &self.user_id)
            .field("query", &self.query)
            .field("geo", &self.geo)
            .field("peer_type", &self.peer_type)
            .field("offset", &self.offset)
            .finish()
    }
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
        let flags_out: u32 = if self.geo.is_some() { 1u32 << 0 } else { 0 } | if self.peer_type.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let query = <crate::ByteString>::deserialize_depth(input, depth)?;
        let geo = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?) } else { None };
        let peer_type = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::InlineQueryPeerType>::deserialize_depth(input, depth)?) } else { None };
        let offset = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { query_id, user_id, query, geo, peer_type, offset })
    }
}
/// `updateBotInlineSend` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateBotInlineSendConstructor {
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
impl std::fmt::Debug for UpdateBotInlineSendConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotInlineSendConstructor")
            .field("user_id", &self.user_id)
            .field("query", &self.query)
            .field("geo", &self.geo)
            .field("id", &self.id)
            .field("msg_id", &self.msg_id)
            .finish()
    }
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
        let flags_out: u32 = if self.geo.is_some() { 1u32 << 0 } else { 0 } | if self.msg_id.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let query = <crate::ByteString>::deserialize_depth(input, depth)?;
        let geo = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?) } else { None };
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let msg_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::InputBotInlineMessageID>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { user_id, query, geo, id, msg_id })
    }
}
/// `updateEditChannelMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateEditChannelMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl std::fmt::Debug for UpdateEditChannelMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateEditChannelMessageConstructor")
            .field("message", &self.message)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateBotCallbackQueryConstructor {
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
impl std::fmt::Debug for UpdateBotCallbackQueryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotCallbackQueryConstructor")
            .field("query_id", &self.query_id)
            .field("user_id", &self.user_id)
            .field("peer", &self.peer)
            .field("msg_id", &self.msg_id)
            .field("chat_instance", &self.chat_instance)
            .field("data", &format_args!("<redacted>"))
            .field("game_short_name", &self.game_short_name)
            .finish()
    }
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
        let flags_out: u32 = if self.data.is_some() { 1u32 << 0 } else { 0 } | if self.game_short_name.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let chat_instance = <i64>::deserialize_depth(input, depth)?;
        let data = if flags & (1u32 << 0) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        let game_short_name = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { query_id, user_id, peer, msg_id, chat_instance, data, game_short_name })
    }
}
/// `updateEditMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateEditMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl std::fmt::Debug for UpdateEditMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateEditMessageConstructor")
            .field("message", &self.message)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateInlineBotCallbackQueryConstructor {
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
impl std::fmt::Debug for UpdateInlineBotCallbackQueryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateInlineBotCallbackQueryConstructor")
            .field("query_id", &self.query_id)
            .field("user_id", &self.user_id)
            .field("msg_id", &self.msg_id)
            .field("chat_instance", &self.chat_instance)
            .field("data", &format_args!("<redacted>"))
            .field("game_short_name", &self.game_short_name)
            .finish()
    }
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
        let flags_out: u32 = if self.data.is_some() { 1u32 << 0 } else { 0 } | if self.game_short_name.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let msg_id = <crate::generated::types::InputBotInlineMessageID>::deserialize_depth(input, depth)?;
        let chat_instance = <i64>::deserialize_depth(input, depth)?;
        let data = if flags & (1u32 << 0) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        let game_short_name = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { query_id, user_id, msg_id, chat_instance, data, game_short_name })
    }
}
/// `updateReadChannelOutbox` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateReadChannelOutboxConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `max_id`.
    pub max_id: i32,
}
impl std::fmt::Debug for UpdateReadChannelOutboxConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadChannelOutboxConstructor")
            .field("channel_id", &self.channel_id)
            .field("max_id", &self.max_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateDraftMessageConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `saved_peer_id`.
    pub saved_peer_id: Option<crate::generated::types::Peer>,
    /// Field `draft`.
    pub draft: crate::generated::types::DraftMessage,
}
impl std::fmt::Debug for UpdateDraftMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDraftMessageConstructor")
            .field("peer", &self.peer)
            .field("top_msg_id", &self.top_msg_id)
            .field("saved_peer_id", &self.saved_peer_id)
            .field("draft", &self.draft)
            .finish()
    }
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
        let flags_out: u32 = if self.top_msg_id.is_some() { 1u32 << 0 } else { 0 } | if self.saved_peer_id.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let saved_peer_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let draft = <crate::generated::types::DraftMessage>::deserialize_depth(input, depth)?;
        Ok(Self { peer, top_msg_id, saved_peer_id, draft })
    }
}
/// `updateReadFeaturedStickers` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateReadFeaturedStickersConstructor {
}
impl std::fmt::Debug for UpdateReadFeaturedStickersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadFeaturedStickersConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateRecentStickersConstructor {
}
impl std::fmt::Debug for UpdateRecentStickersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateRecentStickersConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateConfigConstructor {
}
impl std::fmt::Debug for UpdateConfigConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateConfigConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdatePtsChangedConstructor {
}
impl std::fmt::Debug for UpdatePtsChangedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePtsChangedConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateChannelWebPageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChannelWebPageConstructor")
            .field("channel_id", &self.channel_id)
            .field("webpage", &self.webpage)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateDialogPinnedConstructor {
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `folder_id`.
    pub folder_id: Option<i32>,
    /// Field `peer`.
    pub peer: crate::generated::types::DialogPeer,
}
impl std::fmt::Debug for UpdateDialogPinnedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDialogPinnedConstructor")
            .field("pinned", &self.pinned)
            .field("folder_id", &self.folder_id)
            .field("peer", &self.peer)
            .finish()
    }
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
        let flags_out: u32 = if self.pinned { 1u32 << 0 } else { 0 } | if self.folder_id.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let pinned = flags & (1u32 << 0) != 0;
        let folder_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let peer = <crate::generated::types::DialogPeer>::deserialize_depth(input, depth)?;
        Ok(Self { pinned, folder_id, peer })
    }
}
/// `updatePinnedDialogs` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdatePinnedDialogsConstructor {
    /// Field `folder_id`.
    pub folder_id: Option<i32>,
    /// Field `order`.
    pub order: Option<Vec<crate::generated::types::DialogPeer>>,
}
impl std::fmt::Debug for UpdatePinnedDialogsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePinnedDialogsConstructor")
            .field("folder_id", &self.folder_id)
            .field("order", &self.order)
            .finish()
    }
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
        let flags_out: u32 = if self.folder_id.is_some() { 1u32 << 1 } else { 0 } | if self.order.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let folder_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let order = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::DialogPeer>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { folder_id, order })
    }
}
/// `updateBotWebhookJSON` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateBotWebhookJSONConstructor {
    /// Field `data`.
    pub data: crate::generated::types::DataJSON,
}
impl std::fmt::Debug for UpdateBotWebhookJSONConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotWebhookJSONConstructor")
            .field("data", &self.data)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateBotWebhookJSONQueryConstructor {
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `data`.
    pub data: crate::generated::types::DataJSON,
    /// Field `timeout`.
    pub timeout: i32,
}
impl std::fmt::Debug for UpdateBotWebhookJSONQueryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotWebhookJSONQueryConstructor")
            .field("query_id", &self.query_id)
            .field("data", &self.data)
            .field("timeout", &self.timeout)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateBotShippingQueryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotShippingQueryConstructor")
            .field("query_id", &self.query_id)
            .field("user_id", &self.user_id)
            .field("payload", &format_args!("<redacted>"))
            .field("shipping_address", &self.shipping_address)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateBotPrecheckoutQueryConstructor {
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
impl std::fmt::Debug for UpdateBotPrecheckoutQueryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotPrecheckoutQueryConstructor")
            .field("query_id", &self.query_id)
            .field("user_id", &self.user_id)
            .field("payload", &format_args!("<redacted>"))
            .field("info", &self.info)
            .field("shipping_option_id", &self.shipping_option_id)
            .field("currency", &self.currency)
            .field("total_amount", &self.total_amount)
            .finish()
    }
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
        let flags_out: u32 = if self.info.is_some() { 1u32 << 0 } else { 0 } | if self.shipping_option_id.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let payload = <crate::Bytes>::deserialize_depth(input, depth)?;
        let info = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::PaymentRequestedInfo>::deserialize_depth(input, depth)?) } else { None };
        let shipping_option_id = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let total_amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { query_id, user_id, payload, info, shipping_option_id, currency, total_amount })
    }
}
/// `updatePhoneCall` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdatePhoneCallConstructor {
    /// Field `phone_call`.
    pub phone_call: crate::generated::types::PhoneCall,
}
impl std::fmt::Debug for UpdatePhoneCallConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePhoneCallConstructor")
            .field("phone_call", &self.phone_call)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateLangPackTooLongConstructor {
    /// Field `lang_code`.
    pub lang_code: crate::ByteString,
}
impl std::fmt::Debug for UpdateLangPackTooLongConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateLangPackTooLongConstructor")
            .field("lang_code", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateLangPackConstructor {
    /// Field `difference`.
    pub difference: crate::generated::types::LangPackDifference,
}
impl std::fmt::Debug for UpdateLangPackConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateLangPackConstructor")
            .field("difference", &self.difference)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateFavedStickersConstructor {
}
impl std::fmt::Debug for UpdateFavedStickersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateFavedStickersConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateChannelReadMessagesContentsConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `saved_peer_id`.
    pub saved_peer_id: Option<crate::generated::types::Peer>,
    /// Field `messages`.
    pub messages: Vec<i32>,
}
impl std::fmt::Debug for UpdateChannelReadMessagesContentsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChannelReadMessagesContentsConstructor")
            .field("channel_id", &self.channel_id)
            .field("top_msg_id", &self.top_msg_id)
            .field("saved_peer_id", &self.saved_peer_id)
            .field("messages", &self.messages)
            .finish()
    }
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
        let flags_out: u32 = if self.top_msg_id.is_some() { 1u32 << 0 } else { 0 } | if self.saved_peer_id.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let saved_peer_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, top_msg_id, saved_peer_id, messages })
    }
}
/// `updateContactsReset` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateContactsResetConstructor {
}
impl std::fmt::Debug for UpdateContactsResetConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateContactsResetConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateChannelAvailableMessagesConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `available_min_id`.
    pub available_min_id: i32,
}
impl std::fmt::Debug for UpdateChannelAvailableMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChannelAvailableMessagesConstructor")
            .field("channel_id", &self.channel_id)
            .field("available_min_id", &self.available_min_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateDialogUnreadMarkConstructor {
    /// Field `unread`.
    pub unread: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::DialogPeer,
    /// Field `saved_peer_id`.
    pub saved_peer_id: Option<crate::generated::types::Peer>,
}
impl std::fmt::Debug for UpdateDialogUnreadMarkConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDialogUnreadMarkConstructor")
            .field("unread", &self.unread)
            .field("peer", &self.peer)
            .field("saved_peer_id", &self.saved_peer_id)
            .finish()
    }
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
        let flags_out: u32 = if self.unread { 1u32 << 0 } else { 0 } | if self.saved_peer_id.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let unread = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::DialogPeer>::deserialize_depth(input, depth)?;
        let saved_peer_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { unread, peer, saved_peer_id })
    }
}
/// Fields sharing bit 1 of `flags` in `updateMessagePoll`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct UpdateMessagePollConstructorFlags1 {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `msg_id`.
    pub msg_id: i32,
}
impl std::fmt::Debug for UpdateMessagePollConstructorFlags1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateMessagePollConstructorFlags1")
            .field("peer", &self.peer)
            .field("msg_id", &self.msg_id)
            .finish()
    }
}
/// `updateMessagePoll` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateMessagePollConstructor {
    /// Shared-bit group for bit 1 of `flags`.
    pub flags_bit1: Option<UpdateMessagePollConstructorFlags1>,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `poll_id`.
    pub poll_id: i64,
    /// Field `poll`.
    pub poll: Option<crate::generated::types::Poll>,
    /// Field `results`.
    pub results: crate::generated::types::PollResults,
}
impl std::fmt::Debug for UpdateMessagePollConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateMessagePollConstructor")
            .field("flags_bit1", &self.flags_bit1)
            .field("top_msg_id", &self.top_msg_id)
            .field("poll_id", &self.poll_id)
            .field("poll", &self.poll)
            .field("results", &self.results)
            .finish()
    }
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
        let flags_out: u32 = if self.flags_bit1.is_some() { 1u32 << 1 } else { 0 } | if self.top_msg_id.is_some() { 1u32 << 2 } else { 0 } | if self.poll.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(g) = &self.flags_bit1 {
            g.peer.serialize(out);
        }
        if let Some(g) = &self.flags_bit1 {
            g.msg_id.serialize(out);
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let peer = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let msg_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let top_msg_id = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let poll_id = <i64>::deserialize_depth(input, depth)?;
        let poll = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Poll>::deserialize_depth(input, depth)?) } else { None };
        let results = <crate::generated::types::PollResults>::deserialize_depth(input, depth)?;
        Ok(Self { flags_bit1: match (peer, msg_id) { (Some(peer), Some(msg_id)) => Some(UpdateMessagePollConstructorFlags1 { peer, msg_id }), _ => None }, top_msg_id, poll_id, poll, results })
    }
}
/// `updateChatDefaultBannedRights` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateChatDefaultBannedRightsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `default_banned_rights`.
    pub default_banned_rights: crate::generated::types::ChatBannedRights,
    /// Field `version`.
    pub version: i32,
}
impl std::fmt::Debug for UpdateChatDefaultBannedRightsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChatDefaultBannedRightsConstructor")
            .field("peer", &self.peer)
            .field("default_banned_rights", &self.default_banned_rights)
            .field("version", &self.version)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateFolderPeersConstructor {
    /// Field `folder_peers`.
    pub folder_peers: Vec<crate::generated::types::FolderPeer>,
    /// Field `pts`.
    pub pts: i32,
    /// Field `pts_count`.
    pub pts_count: i32,
}
impl std::fmt::Debug for UpdateFolderPeersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateFolderPeersConstructor")
            .field("folder_peers", &self.folder_peers)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdatePeerSettingsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `settings`.
    pub settings: crate::generated::types::PeerSettings,
}
impl std::fmt::Debug for UpdatePeerSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePeerSettingsConstructor")
            .field("peer", &self.peer)
            .field("settings", &self.settings)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdatePeerLocatedConstructor {
    /// Field `peers`.
    pub peers: Vec<crate::generated::types::PeerLocated>,
}
impl std::fmt::Debug for UpdatePeerLocatedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePeerLocatedConstructor")
            .field("peers", &self.peers)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateNewScheduledMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl std::fmt::Debug for UpdateNewScheduledMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateNewScheduledMessageConstructor")
            .field("message", &self.message)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateDeleteScheduledMessagesConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `messages`.
    pub messages: Vec<i32>,
    /// Field `sent_messages`.
    pub sent_messages: Option<Vec<i32>>,
}
impl std::fmt::Debug for UpdateDeleteScheduledMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDeleteScheduledMessagesConstructor")
            .field("peer", &self.peer)
            .field("messages", &self.messages)
            .field("sent_messages", &self.sent_messages)
            .finish()
    }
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
        let flags_out: u32 = if self.sent_messages.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        let sent_messages = if flags & (1u32 << 0) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { peer, messages, sent_messages })
    }
}
/// `updateTheme` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateThemeConstructor {
    /// Field `theme`.
    pub theme: crate::generated::types::Theme,
}
impl std::fmt::Debug for UpdateThemeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateThemeConstructor")
            .field("theme", &self.theme)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateGeoLiveViewedConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `msg_id`.
    pub msg_id: i32,
}
impl std::fmt::Debug for UpdateGeoLiveViewedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateGeoLiveViewedConstructor")
            .field("peer", &self.peer)
            .field("msg_id", &self.msg_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateLoginTokenConstructor {
}
impl std::fmt::Debug for UpdateLoginTokenConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateLoginTokenConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateMessagePollVoteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateMessagePollVoteConstructor")
            .field("poll_id", &self.poll_id)
            .field("peer", &self.peer)
            .field("options", &format_args!("<redacted>"))
            .field("positions", &self.positions)
            .field("qts", &self.qts)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateDialogFilterConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `filter`.
    pub filter: Option<crate::generated::types::DialogFilter>,
}
impl std::fmt::Debug for UpdateDialogFilterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDialogFilterConstructor")
            .field("id", &self.id)
            .field("filter", &self.filter)
            .finish()
    }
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
        let flags_out: u32 = if self.filter.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let id = <i32>::deserialize_depth(input, depth)?;
        let filter = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::DialogFilter>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { id, filter })
    }
}
/// `updateDialogFilterOrder` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateDialogFilterOrderConstructor {
    /// Field `order`.
    pub order: Vec<i32>,
}
impl std::fmt::Debug for UpdateDialogFilterOrderConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDialogFilterOrderConstructor")
            .field("order", &self.order)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateDialogFiltersConstructor {
}
impl std::fmt::Debug for UpdateDialogFiltersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDialogFiltersConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdatePhoneCallSignalingDataConstructor {
    /// Field `phone_call_id`.
    pub phone_call_id: i64,
    /// Field `data`.
    pub data: crate::Bytes,
}
impl std::fmt::Debug for UpdatePhoneCallSignalingDataConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePhoneCallSignalingDataConstructor")
            .field("phone_call_id", &self.phone_call_id)
            .field("data", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateChannelMessageForwardsConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `id`.
    pub id: i32,
    /// Field `forwards`.
    pub forwards: i32,
}
impl std::fmt::Debug for UpdateChannelMessageForwardsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChannelMessageForwardsConstructor")
            .field("channel_id", &self.channel_id)
            .field("id", &self.id)
            .field("forwards", &self.forwards)
            .finish()
    }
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
/// Fields sharing bit 0 of `flags` in `updateReadChannelDiscussionInbox`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct UpdateReadChannelDiscussionInboxConstructorFlags0 {
    /// Field `broadcast_id`.
    pub broadcast_id: i64,
    /// Field `broadcast_post`.
    pub broadcast_post: i32,
}
impl std::fmt::Debug for UpdateReadChannelDiscussionInboxConstructorFlags0 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadChannelDiscussionInboxConstructorFlags0")
            .field("broadcast_id", &self.broadcast_id)
            .field("broadcast_post", &self.broadcast_post)
            .finish()
    }
}
/// `updateReadChannelDiscussionInbox` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateReadChannelDiscussionInboxConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `top_msg_id`.
    pub top_msg_id: i32,
    /// Field `read_max_id`.
    pub read_max_id: i32,
    /// Shared-bit group for bit 0 of `flags`.
    pub flags_bit0: Option<UpdateReadChannelDiscussionInboxConstructorFlags0>,
}
impl std::fmt::Debug for UpdateReadChannelDiscussionInboxConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadChannelDiscussionInboxConstructor")
            .field("channel_id", &self.channel_id)
            .field("top_msg_id", &self.top_msg_id)
            .field("read_max_id", &self.read_max_id)
            .field("flags_bit0", &self.flags_bit0)
            .finish()
    }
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
        let flags_out: u32 = if self.flags_bit0.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.channel_id.serialize(out);
        self.top_msg_id.serialize(out);
        self.read_max_id.serialize(out);
        if let Some(g) = &self.flags_bit0 {
            g.broadcast_id.serialize(out);
        }
        if let Some(g) = &self.flags_bit0 {
            g.broadcast_post.serialize(out);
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let top_msg_id = <i32>::deserialize_depth(input, depth)?;
        let read_max_id = <i32>::deserialize_depth(input, depth)?;
        let broadcast_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let broadcast_post = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { channel_id, top_msg_id, read_max_id, flags_bit0: match (broadcast_id, broadcast_post) { (Some(broadcast_id), Some(broadcast_post)) => Some(UpdateReadChannelDiscussionInboxConstructorFlags0 { broadcast_id, broadcast_post }), _ => None } })
    }
}
/// `updateReadChannelDiscussionOutbox` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateReadChannelDiscussionOutboxConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `top_msg_id`.
    pub top_msg_id: i32,
    /// Field `read_max_id`.
    pub read_max_id: i32,
}
impl std::fmt::Debug for UpdateReadChannelDiscussionOutboxConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadChannelDiscussionOutboxConstructor")
            .field("channel_id", &self.channel_id)
            .field("top_msg_id", &self.top_msg_id)
            .field("read_max_id", &self.read_max_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdatePeerBlockedConstructor {
    /// Field `blocked`.
    pub blocked: bool,
    /// Field `blocked_my_stories_from`.
    pub blocked_my_stories_from: bool,
    /// Field `peer_id`.
    pub peer_id: crate::generated::types::Peer,
}
impl std::fmt::Debug for UpdatePeerBlockedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePeerBlockedConstructor")
            .field("blocked", &self.blocked)
            .field("blocked_my_stories_from", &self.blocked_my_stories_from)
            .field("peer_id", &self.peer_id)
            .finish()
    }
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
        let flags_out: u32 = if self.blocked { 1u32 << 0 } else { 0 } | if self.blocked_my_stories_from { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let blocked = flags & (1u32 << 0) != 0;
        let blocked_my_stories_from = flags & (1u32 << 1) != 0;
        let peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        Ok(Self { blocked, blocked_my_stories_from, peer_id })
    }
}
/// `updateChannelUserTyping` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateChannelUserTypingConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
    /// Field `from_id`.
    pub from_id: crate::generated::types::Peer,
    /// Field `action`.
    pub action: crate::generated::types::SendMessageAction,
}
impl std::fmt::Debug for UpdateChannelUserTypingConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChannelUserTypingConstructor")
            .field("channel_id", &self.channel_id)
            .field("top_msg_id", &self.top_msg_id)
            .field("from_id", &self.from_id)
            .field("action", &self.action)
            .finish()
    }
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
        let flags_out: u32 = if self.top_msg_id.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let from_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let action = <crate::generated::types::SendMessageAction>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, top_msg_id, from_id, action })
    }
}
/// `updatePinnedMessages` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdatePinnedMessagesConstructor {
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
impl std::fmt::Debug for UpdatePinnedMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePinnedMessagesConstructor")
            .field("pinned", &self.pinned)
            .field("peer", &self.peer)
            .field("messages", &self.messages)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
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
        let flags_out: u32 = if self.pinned { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let pinned = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { pinned, peer, messages, pts, pts_count })
    }
}
/// `updatePinnedChannelMessages` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdatePinnedChannelMessagesConstructor {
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
impl std::fmt::Debug for UpdatePinnedChannelMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePinnedChannelMessagesConstructor")
            .field("pinned", &self.pinned)
            .field("channel_id", &self.channel_id)
            .field("messages", &self.messages)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .finish()
    }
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
        let flags_out: u32 = if self.pinned { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let pinned = flags & (1u32 << 0) != 0;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let messages = <Vec<i32>>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { pinned, channel_id, messages, pts, pts_count })
    }
}
/// `updateChat` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateChatConstructor {
    /// Field `chat_id`.
    pub chat_id: i64,
}
impl std::fmt::Debug for UpdateChatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChatConstructor")
            .field("chat_id", &self.chat_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateGroupCallParticipantsConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
    /// Field `participants`.
    pub participants: Vec<crate::generated::types::GroupCallParticipant>,
    /// Field `version`.
    pub version: i32,
}
impl std::fmt::Debug for UpdateGroupCallParticipantsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateGroupCallParticipantsConstructor")
            .field("call", &self.call)
            .field("participants", &self.participants)
            .field("version", &self.version)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateGroupCallConstructor {
    /// Field `live_story`.
    pub live_story: bool,
    /// Field `peer`.
    pub peer: Option<crate::generated::types::Peer>,
    /// Field `call`.
    pub call: crate::generated::types::GroupCall,
}
impl std::fmt::Debug for UpdateGroupCallConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateGroupCallConstructor")
            .field("live_story", &self.live_story)
            .field("peer", &self.peer)
            .field("call", &self.call)
            .finish()
    }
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
        let flags_out: u32 = if self.live_story { 1u32 << 2 } else { 0 } | if self.peer.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000006 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000006)); }
        let live_story = flags & (1u32 << 2) != 0;
        let peer = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let call = <crate::generated::types::GroupCall>::deserialize_depth(input, depth)?;
        Ok(Self { live_story, peer, call })
    }
}
/// `updatePeerHistoryTTL` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdatePeerHistoryTTLConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `ttl_period`.
    pub ttl_period: Option<i32>,
}
impl std::fmt::Debug for UpdatePeerHistoryTTLConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePeerHistoryTTLConstructor")
            .field("peer", &self.peer)
            .field("ttl_period", &self.ttl_period)
            .finish()
    }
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
        let flags_out: u32 = if self.ttl_period.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let ttl_period = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { peer, ttl_period })
    }
}
/// `updateChatParticipant` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateChatParticipantConstructor {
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
impl std::fmt::Debug for UpdateChatParticipantConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChatParticipantConstructor")
            .field("chat_id", &self.chat_id)
            .field("date", &self.date)
            .field("actor_id", &self.actor_id)
            .field("user_id", &self.user_id)
            .field("prev_participant", &self.prev_participant)
            .field("new_participant", &self.new_participant)
            .field("invite", &self.invite)
            .field("qts", &self.qts)
            .finish()
    }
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
        let flags_out: u32 = if self.prev_participant.is_some() { 1u32 << 0 } else { 0 } | if self.new_participant.is_some() { 1u32 << 1 } else { 0 } | if self.invite.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let chat_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let actor_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let prev_participant = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::ChatParticipant>::deserialize_depth(input, depth)?) } else { None };
        let new_participant = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ChatParticipant>::deserialize_depth(input, depth)?) } else { None };
        let invite = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?) } else { None };
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { chat_id, date, actor_id, user_id, prev_participant, new_participant, invite, qts })
    }
}
/// `updateChannelParticipant` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateChannelParticipantConstructor {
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
impl std::fmt::Debug for UpdateChannelParticipantConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChannelParticipantConstructor")
            .field("via_chatlist", &self.via_chatlist)
            .field("channel_id", &self.channel_id)
            .field("date", &self.date)
            .field("actor_id", &self.actor_id)
            .field("user_id", &self.user_id)
            .field("prev_participant", &self.prev_participant)
            .field("new_participant", &self.new_participant)
            .field("invite", &self.invite)
            .field("qts", &self.qts)
            .finish()
    }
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
        let flags_out: u32 = if self.via_chatlist { 1u32 << 3 } else { 0 } | if self.prev_participant.is_some() { 1u32 << 0 } else { 0 } | if self.new_participant.is_some() { 1u32 << 1 } else { 0 } | if self.invite.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let via_chatlist = flags & (1u32 << 3) != 0;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let actor_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let prev_participant = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::ChannelParticipant>::deserialize_depth(input, depth)?) } else { None };
        let new_participant = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ChannelParticipant>::deserialize_depth(input, depth)?) } else { None };
        let invite = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?) } else { None };
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { via_chatlist, channel_id, date, actor_id, user_id, prev_participant, new_participant, invite, qts })
    }
}
/// `updateBotStopped` combinator.
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateBotStoppedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotStoppedConstructor")
            .field("user_id", &self.user_id)
            .field("date", &self.date)
            .field("stopped", &self.stopped)
            .field("qts", &self.qts)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateGroupCallConnectionConstructor {
    /// Field `presentation`.
    pub presentation: bool,
    /// Field `params`.
    pub params: crate::generated::types::DataJSON,
}
impl std::fmt::Debug for UpdateGroupCallConnectionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateGroupCallConnectionConstructor")
            .field("presentation", &self.presentation)
            .field("params", &self.params)
            .finish()
    }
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
        let flags_out: u32 = if self.presentation { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let presentation = flags & (1u32 << 0) != 0;
        let params = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        Ok(Self { presentation, params })
    }
}
/// `updateBotCommands` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateBotCommandsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `commands`.
    pub commands: Vec<crate::generated::types::BotCommand>,
}
impl std::fmt::Debug for UpdateBotCommandsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotCommandsConstructor")
            .field("peer", &self.peer)
            .field("bot_id", &self.bot_id)
            .field("commands", &self.commands)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdatePendingJoinRequestsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `requests_pending`.
    pub requests_pending: i32,
    /// Field `recent_requesters`.
    pub recent_requesters: Vec<i64>,
}
impl std::fmt::Debug for UpdatePendingJoinRequestsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePendingJoinRequestsConstructor")
            .field("peer", &self.peer)
            .field("requests_pending", &self.requests_pending)
            .field("recent_requesters", &self.recent_requesters)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateBotChatInviteRequesterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotChatInviteRequesterConstructor")
            .field("peer", &self.peer)
            .field("date", &self.date)
            .field("user_id", &self.user_id)
            .field("about", &self.about)
            .field("invite", &self.invite)
            .field("qts", &self.qts)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateMessageReactionsConstructor {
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
impl std::fmt::Debug for UpdateMessageReactionsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateMessageReactionsConstructor")
            .field("peer", &self.peer)
            .field("msg_id", &self.msg_id)
            .field("top_msg_id", &self.top_msg_id)
            .field("saved_peer_id", &self.saved_peer_id)
            .field("reactions", &self.reactions)
            .finish()
    }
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
        let flags_out: u32 = if self.top_msg_id.is_some() { 1u32 << 0 } else { 0 } | if self.saved_peer_id.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let saved_peer_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let reactions = <crate::generated::types::MessageReactions>::deserialize_depth(input, depth)?;
        Ok(Self { peer, msg_id, top_msg_id, saved_peer_id, reactions })
    }
}
/// `updateAttachMenuBots` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateAttachMenuBotsConstructor {
}
impl std::fmt::Debug for UpdateAttachMenuBotsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateAttachMenuBotsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateWebViewResultSentConstructor {
    /// Field `query_id`.
    pub query_id: i64,
}
impl std::fmt::Debug for UpdateWebViewResultSentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateWebViewResultSentConstructor")
            .field("query_id", &self.query_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateBotMenuButtonConstructor {
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `button`.
    pub button: crate::generated::types::BotMenuButton,
}
impl std::fmt::Debug for UpdateBotMenuButtonConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotMenuButtonConstructor")
            .field("bot_id", &self.bot_id)
            .field("button", &self.button)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateSavedRingtonesConstructor {
}
impl std::fmt::Debug for UpdateSavedRingtonesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateSavedRingtonesConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateTranscribedAudioConstructor {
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
impl std::fmt::Debug for UpdateTranscribedAudioConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateTranscribedAudioConstructor")
            .field("pending", &self.pending)
            .field("peer", &self.peer)
            .field("msg_id", &self.msg_id)
            .field("transcription_id", &self.transcription_id)
            .field("text", &self.text)
            .finish()
    }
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
        let flags_out: u32 = if self.pending { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let pending = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let msg_id = <i32>::deserialize_depth(input, depth)?;
        let transcription_id = <i64>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { pending, peer, msg_id, transcription_id, text })
    }
}
/// `updateReadFeaturedEmojiStickers` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateReadFeaturedEmojiStickersConstructor {
}
impl std::fmt::Debug for UpdateReadFeaturedEmojiStickersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadFeaturedEmojiStickersConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateUserEmojiStatusConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `emoji_status`.
    pub emoji_status: crate::generated::types::EmojiStatus,
}
impl std::fmt::Debug for UpdateUserEmojiStatusConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateUserEmojiStatusConstructor")
            .field("user_id", &self.user_id)
            .field("emoji_status", &self.emoji_status)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateRecentEmojiStatusesConstructor {
}
impl std::fmt::Debug for UpdateRecentEmojiStatusesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateRecentEmojiStatusesConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateRecentReactionsConstructor {
}
impl std::fmt::Debug for UpdateRecentReactionsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateRecentReactionsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateMoveStickerSetToTopConstructor {
    /// Field `masks`.
    pub masks: bool,
    /// Field `emojis`.
    pub emojis: bool,
    /// Field `stickerset`.
    pub stickerset: i64,
}
impl std::fmt::Debug for UpdateMoveStickerSetToTopConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateMoveStickerSetToTopConstructor")
            .field("masks", &self.masks)
            .field("emojis", &self.emojis)
            .field("stickerset", &self.stickerset)
            .finish()
    }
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
        let flags_out: u32 = if self.masks { 1u32 << 0 } else { 0 } | if self.emojis { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let masks = flags & (1u32 << 0) != 0;
        let emojis = flags & (1u32 << 1) != 0;
        let stickerset = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { masks, emojis, stickerset })
    }
}
/// `updateMessageExtendedMedia` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateMessageExtendedMediaConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `extended_media`.
    pub extended_media: Vec<crate::generated::types::MessageExtendedMedia>,
}
impl std::fmt::Debug for UpdateMessageExtendedMediaConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateMessageExtendedMediaConstructor")
            .field("peer", &self.peer)
            .field("msg_id", &self.msg_id)
            .field("extended_media", &self.extended_media)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateUserConstructor {
    /// Field `user_id`.
    pub user_id: i64,
}
impl std::fmt::Debug for UpdateUserConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateUserConstructor")
            .field("user_id", &self.user_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateAutoSaveSettingsConstructor {
}
impl std::fmt::Debug for UpdateAutoSaveSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateAutoSaveSettingsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateStoryConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `story`.
    pub story: crate::generated::types::StoryItem,
}
impl std::fmt::Debug for UpdateStoryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateStoryConstructor")
            .field("peer", &self.peer)
            .field("story", &self.story)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateReadStoriesConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `max_id`.
    pub max_id: i32,
}
impl std::fmt::Debug for UpdateReadStoriesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadStoriesConstructor")
            .field("peer", &self.peer)
            .field("max_id", &self.max_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateStoryIDConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `random_id`.
    pub random_id: i64,
}
impl std::fmt::Debug for UpdateStoryIDConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateStoryIDConstructor")
            .field("id", &self.id)
            .field("random_id", &self.random_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateStoriesStealthModeConstructor {
    /// Field `stealth_mode`.
    pub stealth_mode: crate::generated::types::StoriesStealthMode,
}
impl std::fmt::Debug for UpdateStoriesStealthModeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateStoriesStealthModeConstructor")
            .field("stealth_mode", &self.stealth_mode)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateSentStoryReactionConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `story_id`.
    pub story_id: i32,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
}
impl std::fmt::Debug for UpdateSentStoryReactionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateSentStoryReactionConstructor")
            .field("peer", &self.peer)
            .field("story_id", &self.story_id)
            .field("reaction", &self.reaction)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateBotChatBoostConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `boost`.
    pub boost: crate::generated::types::Boost,
    /// Field `qts`.
    pub qts: i32,
}
impl std::fmt::Debug for UpdateBotChatBoostConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotChatBoostConstructor")
            .field("peer", &self.peer)
            .field("boost", &self.boost)
            .field("qts", &self.qts)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateChannelViewForumAsMessagesConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `enabled`.
    pub enabled: crate::generated::types::Bool,
}
impl std::fmt::Debug for UpdateChannelViewForumAsMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChannelViewForumAsMessagesConstructor")
            .field("channel_id", &self.channel_id)
            .field("enabled", &self.enabled)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdatePeerWallpaperConstructor {
    /// Field `wallpaper_overridden`.
    pub wallpaper_overridden: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `wallpaper`.
    pub wallpaper: Option<crate::generated::types::WallPaper>,
}
impl std::fmt::Debug for UpdatePeerWallpaperConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePeerWallpaperConstructor")
            .field("wallpaper_overridden", &self.wallpaper_overridden)
            .field("peer", &self.peer)
            .field("wallpaper", &self.wallpaper)
            .finish()
    }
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
        let flags_out: u32 = if self.wallpaper_overridden { 1u32 << 1 } else { 0 } | if self.wallpaper.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let wallpaper_overridden = flags & (1u32 << 1) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let wallpaper = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::WallPaper>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { wallpaper_overridden, peer, wallpaper })
    }
}
/// `updateBotMessageReaction` combinator.
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateBotMessageReactionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotMessageReactionConstructor")
            .field("peer", &self.peer)
            .field("msg_id", &self.msg_id)
            .field("date", &self.date)
            .field("actor", &self.actor)
            .field("old_reactions", &self.old_reactions)
            .field("new_reactions", &self.new_reactions)
            .field("qts", &self.qts)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateBotMessageReactionsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotMessageReactionsConstructor")
            .field("peer", &self.peer)
            .field("msg_id", &self.msg_id)
            .field("date", &self.date)
            .field("reactions", &self.reactions)
            .field("qts", &self.qts)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateSavedDialogPinnedConstructor {
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::DialogPeer,
}
impl std::fmt::Debug for UpdateSavedDialogPinnedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateSavedDialogPinnedConstructor")
            .field("pinned", &self.pinned)
            .field("peer", &self.peer)
            .finish()
    }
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
        let flags_out: u32 = if self.pinned { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let pinned = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::DialogPeer>::deserialize_depth(input, depth)?;
        Ok(Self { pinned, peer })
    }
}
/// `updatePinnedSavedDialogs` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdatePinnedSavedDialogsConstructor {
    /// Field `order`.
    pub order: Option<Vec<crate::generated::types::DialogPeer>>,
}
impl std::fmt::Debug for UpdatePinnedSavedDialogsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePinnedSavedDialogsConstructor")
            .field("order", &self.order)
            .finish()
    }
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
        let flags_out: u32 = if self.order.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let order = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::DialogPeer>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { order })
    }
}
/// `updateSavedReactionTags` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateSavedReactionTagsConstructor {
}
impl std::fmt::Debug for UpdateSavedReactionTagsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateSavedReactionTagsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateSmsJobConstructor {
    /// Field `job_id`.
    pub job_id: crate::ByteString,
}
impl std::fmt::Debug for UpdateSmsJobConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateSmsJobConstructor")
            .field("job_id", &self.job_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateQuickRepliesConstructor {
    /// Field `quick_replies`.
    pub quick_replies: Vec<crate::generated::types::QuickReply>,
}
impl std::fmt::Debug for UpdateQuickRepliesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateQuickRepliesConstructor")
            .field("quick_replies", &self.quick_replies)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateNewQuickReplyConstructor {
    /// Field `quick_reply`.
    pub quick_reply: crate::generated::types::QuickReply,
}
impl std::fmt::Debug for UpdateNewQuickReplyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateNewQuickReplyConstructor")
            .field("quick_reply", &self.quick_reply)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateDeleteQuickReplyConstructor {
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
}
impl std::fmt::Debug for UpdateDeleteQuickReplyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDeleteQuickReplyConstructor")
            .field("shortcut_id", &self.shortcut_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateQuickReplyMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl std::fmt::Debug for UpdateQuickReplyMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateQuickReplyMessageConstructor")
            .field("message", &self.message)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateDeleteQuickReplyMessagesConstructor {
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
    /// Field `messages`.
    pub messages: Vec<i32>,
}
impl std::fmt::Debug for UpdateDeleteQuickReplyMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDeleteQuickReplyMessagesConstructor")
            .field("shortcut_id", &self.shortcut_id)
            .field("messages", &self.messages)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateBotBusinessConnectConstructor {
    /// Field `connection`.
    pub connection: crate::generated::types::BotBusinessConnection,
    /// Field `qts`.
    pub qts: i32,
}
impl std::fmt::Debug for UpdateBotBusinessConnectConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotBusinessConnectConstructor")
            .field("connection", &self.connection)
            .field("qts", &self.qts)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateBotNewBusinessMessageConstructor {
    /// Field `connection_id`.
    pub connection_id: crate::ByteString,
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `reply_to_message`.
    pub reply_to_message: Option<crate::generated::types::Message>,
    /// Field `qts`.
    pub qts: i32,
}
impl std::fmt::Debug for UpdateBotNewBusinessMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotNewBusinessMessageConstructor")
            .field("connection_id", &self.connection_id)
            .field("message", &self.message)
            .field("reply_to_message", &self.reply_to_message)
            .field("qts", &self.qts)
            .finish()
    }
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
        let flags_out: u32 = if self.reply_to_message.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let connection_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let reply_to_message = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Message>::deserialize_depth(input, depth)?) } else { None };
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { connection_id, message, reply_to_message, qts })
    }
}
/// `updateBotEditBusinessMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateBotEditBusinessMessageConstructor {
    /// Field `connection_id`.
    pub connection_id: crate::ByteString,
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `reply_to_message`.
    pub reply_to_message: Option<crate::generated::types::Message>,
    /// Field `qts`.
    pub qts: i32,
}
impl std::fmt::Debug for UpdateBotEditBusinessMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotEditBusinessMessageConstructor")
            .field("connection_id", &self.connection_id)
            .field("message", &self.message)
            .field("reply_to_message", &self.reply_to_message)
            .field("qts", &self.qts)
            .finish()
    }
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
        let flags_out: u32 = if self.reply_to_message.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let connection_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let reply_to_message = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Message>::deserialize_depth(input, depth)?) } else { None };
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { connection_id, message, reply_to_message, qts })
    }
}
/// `updateBotDeleteBusinessMessage` combinator.
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateBotDeleteBusinessMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotDeleteBusinessMessageConstructor")
            .field("connection_id", &self.connection_id)
            .field("peer", &self.peer)
            .field("messages", &self.messages)
            .field("qts", &self.qts)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateNewStoryReactionConstructor {
    /// Field `story_id`.
    pub story_id: i32,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
}
impl std::fmt::Debug for UpdateNewStoryReactionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateNewStoryReactionConstructor")
            .field("story_id", &self.story_id)
            .field("peer", &self.peer)
            .field("reaction", &self.reaction)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateStarsBalanceConstructor {
    /// Field `balance`.
    pub balance: crate::generated::types::StarsAmount,
}
impl std::fmt::Debug for UpdateStarsBalanceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateStarsBalanceConstructor")
            .field("balance", &self.balance)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateBusinessBotCallbackQueryConstructor {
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
impl std::fmt::Debug for UpdateBusinessBotCallbackQueryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBusinessBotCallbackQueryConstructor")
            .field("query_id", &self.query_id)
            .field("user_id", &self.user_id)
            .field("connection_id", &self.connection_id)
            .field("message", &self.message)
            .field("reply_to_message", &self.reply_to_message)
            .field("chat_instance", &self.chat_instance)
            .field("data", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.reply_to_message.is_some() { 1u32 << 2 } else { 0 } | if self.data.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000005 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000005)); }
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let connection_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let reply_to_message = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::Message>::deserialize_depth(input, depth)?) } else { None };
        let chat_instance = <i64>::deserialize_depth(input, depth)?;
        let data = if flags & (1u32 << 0) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { query_id, user_id, connection_id, message, reply_to_message, chat_instance, data })
    }
}
/// `updateStarsRevenueStatus` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateStarsRevenueStatusConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `status`.
    pub status: crate::generated::types::StarsRevenueStatus,
}
impl std::fmt::Debug for UpdateStarsRevenueStatusConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateStarsRevenueStatusConstructor")
            .field("peer", &self.peer)
            .field("status", &self.status)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateBotPurchasedPaidMediaConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `payload`.
    pub payload: crate::ByteString,
    /// Field `qts`.
    pub qts: i32,
}
impl std::fmt::Debug for UpdateBotPurchasedPaidMediaConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotPurchasedPaidMediaConstructor")
            .field("user_id", &self.user_id)
            .field("payload", &self.payload)
            .field("qts", &self.qts)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdatePaidReactionPrivacyConstructor {
    /// Field `private`.
    pub private: crate::generated::types::PaidReactionPrivacy,
}
impl std::fmt::Debug for UpdatePaidReactionPrivacyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePaidReactionPrivacyConstructor")
            .field("private", &self.private)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateSentPhoneCodeConstructor {
    /// Field `sent_code`.
    pub sent_code: crate::generated::types::auth::SentCode,
}
impl std::fmt::Debug for UpdateSentPhoneCodeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateSentPhoneCodeConstructor")
            .field("sent_code", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateGroupCallChainBlocksConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateGroupCallChainBlocksConstructor")
            .field("call", &self.call)
            .field("sub_chain_id", &self.sub_chain_id)
            .field("blocks", &format_args!("<redacted>"))
            .field("next_offset", &self.next_offset)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateReadMonoForumInboxConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `saved_peer_id`.
    pub saved_peer_id: crate::generated::types::Peer,
    /// Field `read_max_id`.
    pub read_max_id: i32,
}
impl std::fmt::Debug for UpdateReadMonoForumInboxConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadMonoForumInboxConstructor")
            .field("channel_id", &self.channel_id)
            .field("saved_peer_id", &self.saved_peer_id)
            .field("read_max_id", &self.read_max_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateReadMonoForumOutboxConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `saved_peer_id`.
    pub saved_peer_id: crate::generated::types::Peer,
    /// Field `read_max_id`.
    pub read_max_id: i32,
}
impl std::fmt::Debug for UpdateReadMonoForumOutboxConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateReadMonoForumOutboxConstructor")
            .field("channel_id", &self.channel_id)
            .field("saved_peer_id", &self.saved_peer_id)
            .field("read_max_id", &self.read_max_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateMonoForumNoPaidExceptionConstructor {
    /// Field `exception`.
    pub exception: bool,
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `saved_peer_id`.
    pub saved_peer_id: crate::generated::types::Peer,
}
impl std::fmt::Debug for UpdateMonoForumNoPaidExceptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateMonoForumNoPaidExceptionConstructor")
            .field("exception", &self.exception)
            .field("channel_id", &self.channel_id)
            .field("saved_peer_id", &self.saved_peer_id)
            .finish()
    }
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
        let flags_out: u32 = if self.exception { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let exception = flags & (1u32 << 0) != 0;
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        let saved_peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        Ok(Self { exception, channel_id, saved_peer_id })
    }
}
/// `updateGroupCallMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateGroupCallMessageConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
    /// Field `message`.
    pub message: crate::generated::types::GroupCallMessage,
}
impl std::fmt::Debug for UpdateGroupCallMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateGroupCallMessageConstructor")
            .field("call", &self.call)
            .field("message", &self.message)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateGroupCallEncryptedMessageConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
    /// Field `from_id`.
    pub from_id: crate::generated::types::Peer,
    /// Field `encrypted_message`.
    pub encrypted_message: crate::Bytes,
}
impl std::fmt::Debug for UpdateGroupCallEncryptedMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateGroupCallEncryptedMessageConstructor")
            .field("call", &self.call)
            .field("from_id", &self.from_id)
            .field("encrypted_message", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdatePinnedForumTopicConstructor {
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `topic_id`.
    pub topic_id: i32,
}
impl std::fmt::Debug for UpdatePinnedForumTopicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePinnedForumTopicConstructor")
            .field("pinned", &self.pinned)
            .field("peer", &self.peer)
            .field("topic_id", &self.topic_id)
            .finish()
    }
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
        let flags_out: u32 = if self.pinned { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let pinned = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let topic_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { pinned, peer, topic_id })
    }
}
/// `updatePinnedForumTopics` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdatePinnedForumTopicsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `order`.
    pub order: Option<Vec<i32>>,
}
impl std::fmt::Debug for UpdatePinnedForumTopicsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatePinnedForumTopicsConstructor")
            .field("peer", &self.peer)
            .field("order", &self.order)
            .finish()
    }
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
        let flags_out: u32 = if self.order.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let order = if flags & (1u32 << 0) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { peer, order })
    }
}
/// `updateDeleteGroupCallMessages` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateDeleteGroupCallMessagesConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
    /// Field `messages`.
    pub messages: Vec<i32>,
}
impl std::fmt::Debug for UpdateDeleteGroupCallMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateDeleteGroupCallMessagesConstructor")
            .field("call", &self.call)
            .field("messages", &self.messages)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateStarGiftAuctionStateConstructor {
    /// Field `gift_id`.
    pub gift_id: i64,
    /// Field `state`.
    pub state: crate::generated::types::StarGiftAuctionState,
}
impl std::fmt::Debug for UpdateStarGiftAuctionStateConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateStarGiftAuctionStateConstructor")
            .field("gift_id", &self.gift_id)
            .field("state", &self.state)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateStarGiftAuctionUserStateConstructor {
    /// Field `gift_id`.
    pub gift_id: i64,
    /// Field `user_state`.
    pub user_state: crate::generated::types::StarGiftAuctionUserState,
}
impl std::fmt::Debug for UpdateStarGiftAuctionUserStateConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateStarGiftAuctionUserStateConstructor")
            .field("gift_id", &self.gift_id)
            .field("user_state", &self.user_state)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateEmojiGameInfoConstructor {
    /// Field `info`.
    pub info: crate::generated::types::messages::EmojiGameInfo,
}
impl std::fmt::Debug for UpdateEmojiGameInfoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateEmojiGameInfoConstructor")
            .field("info", &self.info)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateStarGiftCraftFailConstructor {
}
impl std::fmt::Debug for UpdateStarGiftCraftFailConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateStarGiftCraftFailConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdateChatParticipantRankConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateChatParticipantRankConstructor")
            .field("chat_id", &self.chat_id)
            .field("user_id", &self.user_id)
            .field("rank", &self.rank)
            .field("version", &self.version)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateManagedBotConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `qts`.
    pub qts: i32,
}
impl std::fmt::Debug for UpdateManagedBotConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateManagedBotConstructor")
            .field("user_id", &self.user_id)
            .field("bot_id", &self.bot_id)
            .field("qts", &self.qts)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateBotGuestChatQueryConstructor {
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `message`.
    pub message: crate::generated::types::Message,
    /// Field `reference_messages`.
    pub reference_messages: Option<Vec<crate::generated::types::Message>>,
    /// Field `qts`.
    pub qts: i32,
}
impl std::fmt::Debug for UpdateBotGuestChatQueryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateBotGuestChatQueryConstructor")
            .field("query_id", &self.query_id)
            .field("message", &self.message)
            .field("reference_messages", &self.reference_messages)
            .field("qts", &self.qts)
            .finish()
    }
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
        let flags_out: u32 = if self.reference_messages.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let query_id = <i64>::deserialize_depth(input, depth)?;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let reference_messages = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::Message>>::deserialize_depth(input, depth)?) } else { None };
        let qts = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { query_id, message, reference_messages, qts })
    }
}
/// `updateAiComposeTones` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateAiComposeTonesConstructor {
}
impl std::fmt::Debug for UpdateAiComposeTonesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateAiComposeTonesConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdatesTooLongConstructor {
}
impl std::fmt::Debug for UpdatesTooLongConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatesTooLongConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateShortMessageConstructor {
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
impl std::fmt::Debug for UpdateShortMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateShortMessageConstructor")
            .field("out", &self.out)
            .field("mentioned", &self.mentioned)
            .field("media_unread", &self.media_unread)
            .field("silent", &self.silent)
            .field("id", &self.id)
            .field("user_id", &self.user_id)
            .field("message", &self.message)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .field("date", &self.date)
            .field("fwd_from", &self.fwd_from)
            .field("via_bot_id", &self.via_bot_id)
            .field("reply_to", &self.reply_to)
            .field("entities", &self.entities)
            .field("ttl_period", &self.ttl_period)
            .finish()
    }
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
        let flags_out: u32 = if self.out { 1u32 << 1 } else { 0 } | if self.mentioned { 1u32 << 4 } else { 0 } | if self.media_unread { 1u32 << 5 } else { 0 } | if self.silent { 1u32 << 13 } else { 0 } | if self.fwd_from.is_some() { 1u32 << 2 } else { 0 } | if self.via_bot_id.is_some() { 1u32 << 11 } else { 0 } | if self.reply_to.is_some() { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 7 } else { 0 } | if self.ttl_period.is_some() { 1u32 << 25 } else { 0 };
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
        if flags & !0x020028be != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x020028be)); }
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
        Ok(Self { out, mentioned, media_unread, silent, id, user_id, message, pts, pts_count, date, fwd_from, via_bot_id, reply_to, entities, ttl_period })
    }
}
/// `updateShortChatMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateShortChatMessageConstructor {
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
impl std::fmt::Debug for UpdateShortChatMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateShortChatMessageConstructor")
            .field("out", &self.out)
            .field("mentioned", &self.mentioned)
            .field("media_unread", &self.media_unread)
            .field("silent", &self.silent)
            .field("id", &self.id)
            .field("from_id", &self.from_id)
            .field("chat_id", &self.chat_id)
            .field("message", &self.message)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .field("date", &self.date)
            .field("fwd_from", &self.fwd_from)
            .field("via_bot_id", &self.via_bot_id)
            .field("reply_to", &self.reply_to)
            .field("entities", &self.entities)
            .field("ttl_period", &self.ttl_period)
            .finish()
    }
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
        let flags_out: u32 = if self.out { 1u32 << 1 } else { 0 } | if self.mentioned { 1u32 << 4 } else { 0 } | if self.media_unread { 1u32 << 5 } else { 0 } | if self.silent { 1u32 << 13 } else { 0 } | if self.fwd_from.is_some() { 1u32 << 2 } else { 0 } | if self.via_bot_id.is_some() { 1u32 << 11 } else { 0 } | if self.reply_to.is_some() { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 7 } else { 0 } | if self.ttl_period.is_some() { 1u32 << 25 } else { 0 };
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
        if flags & !0x020028be != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x020028be)); }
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
        Ok(Self { out, mentioned, media_unread, silent, id, from_id, chat_id, message, pts, pts_count, date, fwd_from, via_bot_id, reply_to, entities, ttl_period })
    }
}
/// `updateShort` combinator.
#[derive(Clone, PartialEq)]
pub struct UpdateShortConstructor {
    /// Field `update`.
    pub update: crate::generated::types::Update,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for UpdateShortConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateShortConstructor")
            .field("update", &self.update)
            .field("date", &self.date)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdatesCombinedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatesCombinedConstructor")
            .field("updates", &self.updates)
            .field("users", &self.users)
            .field("chats", &self.chats)
            .field("date", &self.date)
            .field("seq_start", &self.seq_start)
            .field("seq", &self.seq)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for UpdatesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdatesConstructor")
            .field("updates", &self.updates)
            .field("users", &self.users)
            .field("chats", &self.chats)
            .field("date", &self.date)
            .field("seq", &self.seq)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct UpdateShortSentMessageConstructor {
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
impl std::fmt::Debug for UpdateShortSentMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateShortSentMessageConstructor")
            .field("out", &self.out)
            .field("id", &self.id)
            .field("pts", &self.pts)
            .field("pts_count", &self.pts_count)
            .field("date", &self.date)
            .field("media", &self.media)
            .field("entities", &self.entities)
            .field("ttl_period", &self.ttl_period)
            .finish()
    }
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
        let flags_out: u32 = if self.out { 1u32 << 1 } else { 0 } | if self.media.is_some() { 1u32 << 9 } else { 0 } | if self.entities.is_some() { 1u32 << 7 } else { 0 } | if self.ttl_period.is_some() { 1u32 << 25 } else { 0 };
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
        if flags & !0x02000282 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x02000282)); }
        let out = flags & (1u32 << 1) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let pts = <i32>::deserialize_depth(input, depth)?;
        let pts_count = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let media = if flags & (1u32 << 9) != 0 { Some(<crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?) } else { None };
        let entities = if flags & (1u32 << 7) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let ttl_period = if flags & (1u32 << 25) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { out, id, pts, pts_count, date, media, entities, ttl_period })
    }
}
/// `dcOption` combinator.
#[derive(Clone, PartialEq)]
pub struct DcOptionConstructor {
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
impl std::fmt::Debug for DcOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DcOptionConstructor")
            .field("ipv6", &self.ipv6)
            .field("media_only", &self.media_only)
            .field("tcpo_only", &self.tcpo_only)
            .field("cdn", &self.cdn)
            .field("static_", &self.static_)
            .field("this_port_only", &self.this_port_only)
            .field("id", &self.id)
            .field("ip_address", &self.ip_address)
            .field("port", &self.port)
            .field("secret", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.ipv6 { 1u32 << 0 } else { 0 } | if self.media_only { 1u32 << 1 } else { 0 } | if self.tcpo_only { 1u32 << 2 } else { 0 } | if self.cdn { 1u32 << 3 } else { 0 } | if self.static_ { 1u32 << 4 } else { 0 } | if self.this_port_only { 1u32 << 5 } else { 0 } | if self.secret.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x0000043f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000043f)); }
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
        Ok(Self { ipv6, media_only, tcpo_only, cdn, static_, this_port_only, id, ip_address, port, secret })
    }
}
/// Fields sharing bit 2 of `flags` in `config`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct ConfigConstructorFlags2 {
    /// Field `suggested_lang_code`.
    pub suggested_lang_code: crate::ByteString,
    /// Field `lang_pack_version`.
    pub lang_pack_version: i32,
    /// Field `base_lang_pack_version`.
    pub base_lang_pack_version: i32,
}
impl std::fmt::Debug for ConfigConstructorFlags2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfigConstructorFlags2")
            .field("suggested_lang_code", &format_args!("<redacted>"))
            .field("lang_pack_version", &self.lang_pack_version)
            .field("base_lang_pack_version", &self.base_lang_pack_version)
            .finish()
    }
}
/// `config` combinator.
#[derive(Clone, PartialEq)]
pub struct ConfigConstructor {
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
    /// Shared-bit group for bit 2 of `flags`.
    pub flags_bit2: Option<ConfigConstructorFlags2>,
    /// Field `reactions_default`.
    pub reactions_default: Option<crate::generated::types::Reaction>,
    /// Field `autologin_token`.
    pub autologin_token: Option<crate::ByteString>,
}
impl std::fmt::Debug for ConfigConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfigConstructor")
            .field("default_p2p_contacts", &self.default_p2p_contacts)
            .field("preload_featured_stickers", &self.preload_featured_stickers)
            .field("revoke_pm_inbox", &self.revoke_pm_inbox)
            .field("blocked_mode", &self.blocked_mode)
            .field("force_try_ipv6", &self.force_try_ipv6)
            .field("date", &self.date)
            .field("expires", &self.expires)
            .field("test_mode", &self.test_mode)
            .field("this_dc", &self.this_dc)
            .field("dc_options", &self.dc_options)
            .field("dc_txt_domain_name", &self.dc_txt_domain_name)
            .field("chat_size_max", &self.chat_size_max)
            .field("megagroup_size_max", &self.megagroup_size_max)
            .field("forwarded_count_max", &self.forwarded_count_max)
            .field("online_update_period_ms", &self.online_update_period_ms)
            .field("offline_blur_timeout_ms", &self.offline_blur_timeout_ms)
            .field("offline_idle_timeout_ms", &self.offline_idle_timeout_ms)
            .field("online_cloud_timeout_ms", &self.online_cloud_timeout_ms)
            .field("notify_cloud_delay_ms", &self.notify_cloud_delay_ms)
            .field("notify_default_delay_ms", &self.notify_default_delay_ms)
            .field("push_chat_period_ms", &self.push_chat_period_ms)
            .field("push_chat_limit", &self.push_chat_limit)
            .field("edit_time_limit", &self.edit_time_limit)
            .field("revoke_time_limit", &self.revoke_time_limit)
            .field("revoke_pm_time_limit", &self.revoke_pm_time_limit)
            .field("rating_e_decay", &self.rating_e_decay)
            .field("stickers_recent_limit", &self.stickers_recent_limit)
            .field("channels_read_media_period", &self.channels_read_media_period)
            .field("tmp_sessions", &format_args!("<redacted>"))
            .field("call_receive_timeout_ms", &self.call_receive_timeout_ms)
            .field("call_ring_timeout_ms", &self.call_ring_timeout_ms)
            .field("call_connect_timeout_ms", &self.call_connect_timeout_ms)
            .field("call_packet_timeout_ms", &self.call_packet_timeout_ms)
            .field("me_url_prefix", &self.me_url_prefix)
            .field("autoupdate_url_prefix", &self.autoupdate_url_prefix)
            .field("gif_search_username", &self.gif_search_username)
            .field("venue_search_username", &self.venue_search_username)
            .field("img_search_username", &self.img_search_username)
            .field("static_maps_provider", &self.static_maps_provider)
            .field("caption_length_max", &self.caption_length_max)
            .field("message_length_max", &self.message_length_max)
            .field("webfile_dc_id", &self.webfile_dc_id)
            .field("flags_bit2", &self.flags_bit2)
            .field("reactions_default", &self.reactions_default)
            .field("autologin_token", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.default_p2p_contacts { 1u32 << 3 } else { 0 } | if self.preload_featured_stickers { 1u32 << 4 } else { 0 } | if self.revoke_pm_inbox { 1u32 << 6 } else { 0 } | if self.blocked_mode { 1u32 << 8 } else { 0 } | if self.force_try_ipv6 { 1u32 << 14 } else { 0 } | if self.tmp_sessions.is_some() { 1u32 << 0 } else { 0 } | if self.autoupdate_url_prefix.is_some() { 1u32 << 7 } else { 0 } | if self.gif_search_username.is_some() { 1u32 << 9 } else { 0 } | if self.venue_search_username.is_some() { 1u32 << 10 } else { 0 } | if self.img_search_username.is_some() { 1u32 << 11 } else { 0 } | if self.static_maps_provider.is_some() { 1u32 << 12 } else { 0 } | if self.flags_bit2.is_some() { 1u32 << 2 } else { 0 } | if self.reactions_default.is_some() { 1u32 << 15 } else { 0 } | if self.autologin_token.is_some() { 1u32 << 16 } else { 0 };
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
        if let Some(g) = &self.flags_bit2 {
            g.suggested_lang_code.serialize(out);
        }
        if let Some(g) = &self.flags_bit2 {
            g.lang_pack_version.serialize(out);
        }
        if let Some(g) = &self.flags_bit2 {
            g.base_lang_pack_version.serialize(out);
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
        if flags & !0x0001dfdd != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0001dfdd)); }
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
        Ok(Self { default_p2p_contacts, preload_featured_stickers, revoke_pm_inbox, blocked_mode, force_try_ipv6, date, expires, test_mode, this_dc, dc_options, dc_txt_domain_name, chat_size_max, megagroup_size_max, forwarded_count_max, online_update_period_ms, offline_blur_timeout_ms, offline_idle_timeout_ms, online_cloud_timeout_ms, notify_cloud_delay_ms, notify_default_delay_ms, push_chat_period_ms, push_chat_limit, edit_time_limit, revoke_time_limit, revoke_pm_time_limit, rating_e_decay, stickers_recent_limit, channels_read_media_period, tmp_sessions, call_receive_timeout_ms, call_ring_timeout_ms, call_connect_timeout_ms, call_packet_timeout_ms, me_url_prefix, autoupdate_url_prefix, gif_search_username, venue_search_username, img_search_username, static_maps_provider, caption_length_max, message_length_max, webfile_dc_id, flags_bit2: match (suggested_lang_code, lang_pack_version, base_lang_pack_version) { (Some(suggested_lang_code), Some(lang_pack_version), Some(base_lang_pack_version)) => Some(ConfigConstructorFlags2 { suggested_lang_code, lang_pack_version, base_lang_pack_version }), _ => None }, reactions_default, autologin_token })
    }
}
/// `nearestDc` combinator.
#[derive(Clone, PartialEq)]
pub struct NearestDcConstructor {
    /// Field `country`.
    pub country: crate::ByteString,
    /// Field `this_dc`.
    pub this_dc: i32,
    /// Field `nearest_dc`.
    pub nearest_dc: i32,
}
impl std::fmt::Debug for NearestDcConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NearestDcConstructor")
            .field("country", &self.country)
            .field("this_dc", &self.this_dc)
            .field("nearest_dc", &self.nearest_dc)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct EncryptedChatEmptyConstructor {
    /// Field `id`.
    pub id: i32,
}
impl std::fmt::Debug for EncryptedChatEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncryptedChatEmptyConstructor")
            .field("id", &self.id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for EncryptedChatWaitingConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncryptedChatWaitingConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("date", &self.date)
            .field("admin_id", &self.admin_id)
            .field("participant_id", &self.participant_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct EncryptedChatRequestedConstructor {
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
impl std::fmt::Debug for EncryptedChatRequestedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncryptedChatRequestedConstructor")
            .field("folder_id", &self.folder_id)
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("date", &self.date)
            .field("admin_id", &self.admin_id)
            .field("participant_id", &self.participant_id)
            .field("g_a", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.folder_id.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let folder_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let id = <i32>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let participant_id = <i64>::deserialize_depth(input, depth)?;
        let g_a = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { folder_id, id, access_hash, date, admin_id, participant_id, g_a })
    }
}
/// `encryptedChat` combinator.
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for EncryptedChatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncryptedChatConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("date", &self.date)
            .field("admin_id", &self.admin_id)
            .field("participant_id", &self.participant_id)
            .field("g_a_or_b", &format_args!("<redacted>"))
            .field("key_fingerprint", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct EncryptedChatDiscardedConstructor {
    /// Field `history_deleted`.
    pub history_deleted: bool,
    /// Field `id`.
    pub id: i32,
}
impl std::fmt::Debug for EncryptedChatDiscardedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncryptedChatDiscardedConstructor")
            .field("history_deleted", &self.history_deleted)
            .field("id", &self.id)
            .finish()
    }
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
        let flags_out: u32 = if self.history_deleted { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let history_deleted = flags & (1u32 << 0) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { history_deleted, id })
    }
}
/// `inputEncryptedChat` combinator.
#[derive(Clone, PartialEq)]
pub struct InputEncryptedChatConstructor {
    /// Field `chat_id`.
    pub chat_id: i32,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputEncryptedChatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputEncryptedChatConstructor")
            .field("chat_id", &self.chat_id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct EncryptedFileEmptyConstructor {
}
impl std::fmt::Debug for EncryptedFileEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncryptedFileEmptyConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for EncryptedFileConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncryptedFileConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("size", &self.size)
            .field("dc_id", &self.dc_id)
            .field("key_fingerprint", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputEncryptedFileEmptyConstructor {
}
impl std::fmt::Debug for InputEncryptedFileEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputEncryptedFileEmptyConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for InputEncryptedFileUploadedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputEncryptedFileUploadedConstructor")
            .field("id", &self.id)
            .field("parts", &self.parts)
            .field("md5_checksum", &self.md5_checksum)
            .field("key_fingerprint", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputEncryptedFileConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputEncryptedFileConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputEncryptedFileConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputEncryptedFileBigUploadedConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `parts`.
    pub parts: i32,
    /// Field `key_fingerprint`.
    pub key_fingerprint: i32,
}
impl std::fmt::Debug for InputEncryptedFileBigUploadedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputEncryptedFileBigUploadedConstructor")
            .field("id", &self.id)
            .field("parts", &self.parts)
            .field("key_fingerprint", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for EncryptedMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncryptedMessageConstructor")
            .field("random_id", &self.random_id)
            .field("chat_id", &self.chat_id)
            .field("date", &self.date)
            .field("bytes", &format_args!("<redacted>"))
            .field("file", &self.file)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for EncryptedMessageServiceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncryptedMessageServiceConstructor")
            .field("random_id", &self.random_id)
            .field("chat_id", &self.chat_id)
            .field("date", &self.date)
            .field("bytes", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputDocumentEmptyConstructor {
}
impl std::fmt::Debug for InputDocumentEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputDocumentEmptyConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputDocumentConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `file_reference`.
    pub file_reference: crate::Bytes,
}
impl std::fmt::Debug for InputDocumentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputDocumentConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("file_reference", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct DocumentEmptyConstructor {
    /// Field `id`.
    pub id: i64,
}
impl std::fmt::Debug for DocumentEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentEmptyConstructor")
            .field("id", &self.id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct DocumentConstructor {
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
impl std::fmt::Debug for DocumentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("file_reference", &format_args!("<redacted>"))
            .field("date", &self.date)
            .field("mime_type", &self.mime_type)
            .field("size", &self.size)
            .field("thumbs", &self.thumbs)
            .field("video_thumbs", &self.video_thumbs)
            .field("dc_id", &self.dc_id)
            .field("attributes", &self.attributes)
            .finish()
    }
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
        let flags_out: u32 = if self.thumbs.is_some() { 1u32 << 0 } else { 0 } | if self.video_thumbs.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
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
        Ok(Self { id, access_hash, file_reference, date, mime_type, size, thumbs, video_thumbs, dc_id, attributes })
    }
}
/// `notifyPeer` combinator.
#[derive(Clone, PartialEq)]
pub struct NotifyPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
}
impl std::fmt::Debug for NotifyPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotifyPeerConstructor")
            .field("peer", &self.peer)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct NotifyUsersConstructor {
}
impl std::fmt::Debug for NotifyUsersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotifyUsersConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct NotifyChatsConstructor {
}
impl std::fmt::Debug for NotifyChatsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotifyChatsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct NotifyBroadcastsConstructor {
}
impl std::fmt::Debug for NotifyBroadcastsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotifyBroadcastsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct NotifyForumTopicConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `top_msg_id`.
    pub top_msg_id: i32,
}
impl std::fmt::Debug for NotifyForumTopicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotifyForumTopicConstructor")
            .field("peer", &self.peer)
            .field("top_msg_id", &self.top_msg_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageTypingActionConstructor {
}
impl std::fmt::Debug for SendMessageTypingActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageTypingActionConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageCancelActionConstructor {
}
impl std::fmt::Debug for SendMessageCancelActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageCancelActionConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageRecordVideoActionConstructor {
}
impl std::fmt::Debug for SendMessageRecordVideoActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageRecordVideoActionConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageUploadVideoActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl std::fmt::Debug for SendMessageUploadVideoActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageUploadVideoActionConstructor")
            .field("progress", &self.progress)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageRecordAudioActionConstructor {
}
impl std::fmt::Debug for SendMessageRecordAudioActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageRecordAudioActionConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageUploadAudioActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl std::fmt::Debug for SendMessageUploadAudioActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageUploadAudioActionConstructor")
            .field("progress", &self.progress)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageUploadPhotoActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl std::fmt::Debug for SendMessageUploadPhotoActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageUploadPhotoActionConstructor")
            .field("progress", &self.progress)
            .finish()
    }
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
