/// `replyKeyboardMarkup` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplyKeyboardMarkupConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `resize`.
    pub resize: bool,
    /// Field `single_use`.
    pub single_use: bool,
    /// Field `selective`.
    pub selective: bool,
    /// Field `persistent`.
    pub persistent: bool,
    /// Field `rows`.
    pub rows: Vec<crate::generated::types::KeyboardButtonRow>,
    /// Field `placeholder`.
    pub placeholder: Option<crate::ByteString>,
}
impl ReplyKeyboardMarkupConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x85dd99d1;
}
impl crate::Serialize for ReplyKeyboardMarkupConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000001f) | if self.resize { 1u32 << 0 } else { 0 } | if self.single_use { 1u32 << 1 } else { 0 } | if self.selective { 1u32 << 2 } else { 0 } | if self.persistent { 1u32 << 4 } else { 0 } | if self.placeholder.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.rows.serialize(out);
        if let Some(v) = &self.placeholder {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ReplyKeyboardMarkupConstructor {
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
        let resize = flags & (1u32 << 0) != 0;
        let single_use = flags & (1u32 << 1) != 0;
        let selective = flags & (1u32 << 2) != 0;
        let persistent = flags & (1u32 << 4) != 0;
        let rows = <Vec<crate::generated::types::KeyboardButtonRow>>::deserialize_depth(input, depth)?;
        let placeholder = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, resize, single_use, selective, persistent, rows, placeholder })
    }
}
/// `replyInlineMarkup` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplyInlineMarkupConstructor {
    /// Field `rows`.
    pub rows: Vec<crate::generated::types::KeyboardButtonRow>,
}
impl ReplyInlineMarkupConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x48a30254;
}
impl crate::Serialize for ReplyInlineMarkupConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.rows.serialize(out);
    }
}
impl crate::Deserialize for ReplyInlineMarkupConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let rows = <Vec<crate::generated::types::KeyboardButtonRow>>::deserialize_depth(input, depth)?;
        Ok(Self { rows })
    }
}
/// `messageEntityUnknown` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityUnknownConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityUnknownConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbb92ba95;
}
impl crate::Serialize for MessageEntityUnknownConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityUnknownConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityMention` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityMentionConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityMentionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfa04579d;
}
impl crate::Serialize for MessageEntityMentionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityMentionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityHashtag` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityHashtagConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityHashtagConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6f635b0d;
}
impl crate::Serialize for MessageEntityHashtagConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityHashtagConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityBotCommand` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityBotCommandConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityBotCommandConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6cef8ac7;
}
impl crate::Serialize for MessageEntityBotCommandConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityBotCommandConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityUrl` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityUrlConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityUrlConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6ed02538;
}
impl crate::Serialize for MessageEntityUrlConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityUrlConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityEmail` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityEmailConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityEmailConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x64e475c2;
}
impl crate::Serialize for MessageEntityEmailConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityEmailConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityBold` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityBoldConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityBoldConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbd610bc9;
}
impl crate::Serialize for MessageEntityBoldConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityBoldConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityItalic` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityItalicConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityItalicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x826f8b60;
}
impl crate::Serialize for MessageEntityItalicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityItalicConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityCode` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityCodeConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityCodeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x28a20571;
}
impl crate::Serialize for MessageEntityCodeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityCodeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityPre` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityPreConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `language`.
    pub language: crate::ByteString,
}
impl MessageEntityPreConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x73924be0;
}
impl crate::Serialize for MessageEntityPreConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
        self.language.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityPreConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        let language = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length, language })
    }
}
/// `messageEntityTextUrl` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityTextUrlConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl MessageEntityTextUrlConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x76a6d327;
}
impl crate::Serialize for MessageEntityTextUrlConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
        self.url.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityTextUrlConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length, url })
    }
}
/// `messageEntityMentionName` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityMentionNameConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `user_id`.
    pub user_id: i64,
}
impl MessageEntityMentionNameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdc7b1140;
}
impl crate::Serialize for MessageEntityMentionNameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
        self.user_id.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityMentionNameConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length, user_id })
    }
}
/// `inputMessageEntityMentionName` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputMessageEntityMentionNameConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `user_id`.
    pub user_id: crate::generated::types::InputUser,
}
impl InputMessageEntityMentionNameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x208e68c9;
}
impl crate::Serialize for InputMessageEntityMentionNameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
        self.user_id.serialize(out);
    }
}
impl crate::Deserialize for InputMessageEntityMentionNameConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        let user_id = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length, user_id })
    }
}
/// `messageEntityPhone` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityPhoneConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityPhoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9b69e34b;
}
impl crate::Serialize for MessageEntityPhoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityPhoneConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityCashtag` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityCashtagConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityCashtagConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4c4e743f;
}
impl crate::Serialize for MessageEntityCashtagConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityCashtagConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityUnderline` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityUnderlineConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityUnderlineConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9c4e7e8b;
}
impl crate::Serialize for MessageEntityUnderlineConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityUnderlineConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityStrike` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityStrikeConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityStrikeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbf0693d4;
}
impl crate::Serialize for MessageEntityStrikeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityStrikeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityBankCard` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityBankCardConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityBankCardConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x761e6af4;
}
impl crate::Serialize for MessageEntityBankCardConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityBankCardConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntitySpoiler` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntitySpoilerConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntitySpoilerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x32ca960f;
}
impl crate::Serialize for MessageEntitySpoilerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntitySpoilerConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityCustomEmoji` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityCustomEmojiConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `document_id`.
    pub document_id: i64,
}
impl MessageEntityCustomEmojiConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc8cf05f8;
}
impl crate::Serialize for MessageEntityCustomEmojiConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
        self.document_id.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityCustomEmojiConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        let document_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length, document_id })
    }
}
/// `messageEntityBlockquote` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityBlockquoteConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `collapsed`.
    pub collapsed: bool,
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityBlockquoteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf1ccaaac;
}
impl crate::Serialize for MessageEntityBlockquoteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.collapsed { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityBlockquoteConstructor {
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
        let collapsed = flags & (1u32 << 0) != 0;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, collapsed, offset, length })
    }
}
/// `messageEntityFormattedDate` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityFormattedDateConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `relative`.
    pub relative: bool,
    /// Field `short_time`.
    pub short_time: bool,
    /// Field `long_time`.
    pub long_time: bool,
    /// Field `short_date`.
    pub short_date: bool,
    /// Field `long_date`.
    pub long_date: bool,
    /// Field `day_of_week`.
    pub day_of_week: bool,
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `date`.
    pub date: i32,
}
impl MessageEntityFormattedDateConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x904ac7c7;
}
impl crate::Serialize for MessageEntityFormattedDateConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000003f) | if self.relative { 1u32 << 0 } else { 0 } | if self.short_time { 1u32 << 1 } else { 0 } | if self.long_time { 1u32 << 2 } else { 0 } | if self.short_date { 1u32 << 3 } else { 0 } | if self.long_date { 1u32 << 4 } else { 0 } | if self.day_of_week { 1u32 << 5 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.offset.serialize(out);
        self.length.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityFormattedDateConstructor {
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
        let relative = flags & (1u32 << 0) != 0;
        let short_time = flags & (1u32 << 1) != 0;
        let long_time = flags & (1u32 << 2) != 0;
        let short_date = flags & (1u32 << 3) != 0;
        let long_date = flags & (1u32 << 4) != 0;
        let day_of_week = flags & (1u32 << 5) != 0;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, relative, short_time, long_time, short_date, long_date, day_of_week, offset, length, date })
    }
}
/// `messageEntityDiffInsert` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityDiffInsertConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityDiffInsertConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x71777116;
}
impl crate::Serialize for MessageEntityDiffInsertConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityDiffInsertConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `messageEntityDiffReplace` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityDiffReplaceConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `old_text`.
    pub old_text: crate::ByteString,
}
impl MessageEntityDiffReplaceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc6c1e5a7;
}
impl crate::Serialize for MessageEntityDiffReplaceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
        self.old_text.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityDiffReplaceConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        let old_text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length, old_text })
    }
}
/// `messageEntityDiffDelete` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntityDiffDeleteConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl MessageEntityDiffDeleteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0652c1c5;
}
impl crate::Serialize for MessageEntityDiffDeleteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.length.serialize(out);
    }
}
impl crate::Deserialize for MessageEntityDiffDeleteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { offset, length })
    }
}
/// `inputChannelEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputChannelEmptyConstructor {
}
impl InputChannelEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xee8c1e86;
}
impl crate::Serialize for InputChannelEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputChannelEmptyConstructor {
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
/// `inputChannel` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputChannelConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl InputChannelConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf35aec28;
}
impl crate::Serialize for InputChannelConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel_id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputChannelConstructor {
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
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { channel_id, access_hash })
    }
}
/// `inputChannelFromMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputChannelFromMessageConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `channel_id`.
    pub channel_id: i64,
}
impl InputChannelFromMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5b934f9d;
}
impl crate::Serialize for InputChannelFromMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.msg_id.serialize(out);
        self.channel_id.serialize(out);
    }
}
impl crate::Deserialize for InputChannelFromMessageConstructor {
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
        let channel_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { peer, msg_id, channel_id })
    }
}
/// `messageRange` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageRangeConstructor {
    /// Field `min_id`.
    pub min_id: i32,
    /// Field `max_id`.
    pub max_id: i32,
}
impl MessageRangeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0ae30253;
}
impl crate::Serialize for MessageRangeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.min_id.serialize(out);
        self.max_id.serialize(out);
    }
}
impl crate::Deserialize for MessageRangeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let min_id = <i32>::deserialize_depth(input, depth)?;
        let max_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { min_id, max_id })
    }
}
/// `channelMessagesFilterEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelMessagesFilterEmptyConstructor {
}
impl ChannelMessagesFilterEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x94d42ee7;
}
impl crate::Serialize for ChannelMessagesFilterEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ChannelMessagesFilterEmptyConstructor {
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
/// `channelMessagesFilter` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelMessagesFilterConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `exclude_new_messages`.
    pub exclude_new_messages: bool,
    /// Field `ranges`.
    pub ranges: Vec<crate::generated::types::MessageRange>,
}
impl ChannelMessagesFilterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcd77d957;
}
impl crate::Serialize for ChannelMessagesFilterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000002) | if self.exclude_new_messages { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.ranges.serialize(out);
    }
}
impl crate::Deserialize for ChannelMessagesFilterConstructor {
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
        let exclude_new_messages = flags & (1u32 << 1) != 0;
        let ranges = <Vec<crate::generated::types::MessageRange>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, exclude_new_messages, ranges })
    }
}
/// `channelParticipant` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `subscription_until_date`.
    pub subscription_until_date: Option<i32>,
    /// Field `rank`.
    pub rank: Option<crate::ByteString>,
}
impl ChannelParticipantConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1bd54456;
}
impl crate::Serialize for ChannelParticipantConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000005) | if self.subscription_until_date.is_some() { 1u32 << 0 } else { 0 } | if self.rank.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.subscription_until_date {
            v.serialize(out);
        }
        if let Some(v) = &self.rank {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ChannelParticipantConstructor {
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
        let date = <i32>::deserialize_depth(input, depth)?;
        let subscription_until_date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let rank = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, user_id, date, subscription_until_date, rank })
    }
}
/// `channelParticipantSelf` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantSelfConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `via_request`.
    pub via_request: bool,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `inviter_id`.
    pub inviter_id: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `subscription_until_date`.
    pub subscription_until_date: Option<i32>,
    /// Field `rank`.
    pub rank: Option<crate::ByteString>,
}
impl ChannelParticipantSelfConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa9478a1a;
}
impl crate::Serialize for ChannelParticipantSelfConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000007) | if self.via_request { 1u32 << 0 } else { 0 } | if self.subscription_until_date.is_some() { 1u32 << 1 } else { 0 } | if self.rank.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
        self.inviter_id.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.subscription_until_date {
            v.serialize(out);
        }
        if let Some(v) = &self.rank {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ChannelParticipantSelfConstructor {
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
        let via_request = flags & (1u32 << 0) != 0;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let inviter_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let subscription_until_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let rank = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, via_request, user_id, inviter_id, date, subscription_until_date, rank })
    }
}
/// `channelParticipantCreator` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantCreatorConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `admin_rights`.
    pub admin_rights: crate::generated::types::ChatAdminRights,
    /// Field `rank`.
    pub rank: Option<crate::ByteString>,
}
impl ChannelParticipantCreatorConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2fe601d3;
}
impl crate::Serialize for ChannelParticipantCreatorConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.rank.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
        self.admin_rights.serialize(out);
        if let Some(v) = &self.rank {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ChannelParticipantCreatorConstructor {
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
        let admin_rights = <crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?;
        let rank = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, user_id, admin_rights, rank })
    }
}
/// `channelParticipantAdmin` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantAdminConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `can_edit`.
    pub can_edit: bool,
    /// Field `self`.
    pub self_: bool,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `inviter_id`.
    pub inviter_id: Option<i64>,
    /// Field `promoted_by`.
    pub promoted_by: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `admin_rights`.
    pub admin_rights: crate::generated::types::ChatAdminRights,
    /// Field `rank`.
    pub rank: Option<crate::ByteString>,
}
impl ChannelParticipantAdminConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x34c3bb53;
}
impl crate::Serialize for ChannelParticipantAdminConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000007) | if self.can_edit { 1u32 << 0 } else { 0 } | if self.self_ { 1u32 << 1 } else { 0 } | if self.inviter_id.is_some() { 1u32 << 1 } else { 0 } | if self.rank.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
        if let Some(v) = &self.inviter_id {
            v.serialize(out);
        }
        self.promoted_by.serialize(out);
        self.date.serialize(out);
        self.admin_rights.serialize(out);
        if let Some(v) = &self.rank {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ChannelParticipantAdminConstructor {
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
        let can_edit = flags & (1u32 << 0) != 0;
        let self_ = flags & (1u32 << 1) != 0;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let inviter_id = if flags & (1u32 << 1) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let promoted_by = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_rights = <crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?;
        let rank = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, can_edit, self_, user_id, inviter_id, promoted_by, date, admin_rights, rank })
    }
}
/// `channelParticipantBanned` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantBannedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `left`.
    pub left: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `kicked_by`.
    pub kicked_by: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `banned_rights`.
    pub banned_rights: crate::generated::types::ChatBannedRights,
    /// Field `rank`.
    pub rank: Option<crate::ByteString>,
}
impl ChannelParticipantBannedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd5f0ad91;
}
impl crate::Serialize for ChannelParticipantBannedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000005) | if self.left { 1u32 << 0 } else { 0 } | if self.rank.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.kicked_by.serialize(out);
        self.date.serialize(out);
        self.banned_rights.serialize(out);
        if let Some(v) = &self.rank {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ChannelParticipantBannedConstructor {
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
        let left = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let kicked_by = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let banned_rights = <crate::generated::types::ChatBannedRights>::deserialize_depth(input, depth)?;
        let rank = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, left, peer, kicked_by, date, banned_rights, rank })
    }
}
/// `channelParticipantLeft` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantLeftConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
}
impl ChannelParticipantLeftConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1b03f006;
}
impl crate::Serialize for ChannelParticipantLeftConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
    }
}
impl crate::Deserialize for ChannelParticipantLeftConstructor {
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
/// `channelParticipantsRecent` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantsRecentConstructor {
}
impl ChannelParticipantsRecentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xde3f3c79;
}
impl crate::Serialize for ChannelParticipantsRecentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ChannelParticipantsRecentConstructor {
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
/// `channelParticipantsAdmins` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantsAdminsConstructor {
}
impl ChannelParticipantsAdminsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb4608969;
}
impl crate::Serialize for ChannelParticipantsAdminsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ChannelParticipantsAdminsConstructor {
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
/// `channelParticipantsKicked` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantsKickedConstructor {
    /// Field `q`.
    pub q: crate::ByteString,
}
impl ChannelParticipantsKickedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa3b54985;
}
impl crate::Serialize for ChannelParticipantsKickedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.q.serialize(out);
    }
}
impl crate::Deserialize for ChannelParticipantsKickedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let q = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { q })
    }
}
/// `channelParticipantsBots` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantsBotsConstructor {
}
impl ChannelParticipantsBotsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb0d1865b;
}
impl crate::Serialize for ChannelParticipantsBotsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ChannelParticipantsBotsConstructor {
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
/// `channelParticipantsBanned` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantsBannedConstructor {
    /// Field `q`.
    pub q: crate::ByteString,
}
impl ChannelParticipantsBannedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1427a5e1;
}
impl crate::Serialize for ChannelParticipantsBannedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.q.serialize(out);
    }
}
impl crate::Deserialize for ChannelParticipantsBannedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let q = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { q })
    }
}
/// `channelParticipantsSearch` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantsSearchConstructor {
    /// Field `q`.
    pub q: crate::ByteString,
}
impl ChannelParticipantsSearchConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0656ac4b;
}
impl crate::Serialize for ChannelParticipantsSearchConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.q.serialize(out);
    }
}
impl crate::Deserialize for ChannelParticipantsSearchConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let q = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { q })
    }
}
/// `channelParticipantsContacts` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantsContactsConstructor {
    /// Field `q`.
    pub q: crate::ByteString,
}
impl ChannelParticipantsContactsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbb6ae88d;
}
impl crate::Serialize for ChannelParticipantsContactsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.q.serialize(out);
    }
}
impl crate::Deserialize for ChannelParticipantsContactsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let q = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { q })
    }
}
/// `channelParticipantsMentions` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelParticipantsMentionsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `q`.
    pub q: Option<crate::ByteString>,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
}
impl ChannelParticipantsMentionsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe04b5ceb;
}
impl crate::Serialize for ChannelParticipantsMentionsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.q.is_some() { 1u32 << 0 } else { 0 } | if self.top_msg_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.q {
            v.serialize(out);
        }
        if let Some(v) = &self.top_msg_id {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ChannelParticipantsMentionsConstructor {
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
        let q = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let top_msg_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, q, top_msg_id })
    }
}
/// `inputBotInlineMessageMediaAuto` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineMessageMediaAutoConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `invert_media`.
    pub invert_media: bool,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl InputBotInlineMessageMediaAutoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3380c786;
}
impl crate::Serialize for InputBotInlineMessageMediaAutoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000e) | if self.invert_media { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.message.serialize(out);
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBotInlineMessageMediaAutoConstructor {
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
        let invert_media = flags & (1u32 << 3) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, invert_media, message, entities, reply_markup })
    }
}
/// `inputBotInlineMessageText` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineMessageTextConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `no_webpage`.
    pub no_webpage: bool,
    /// Field `invert_media`.
    pub invert_media: bool,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl InputBotInlineMessageTextConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3dcd7a87;
}
impl crate::Serialize for InputBotInlineMessageTextConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000f) | if self.no_webpage { 1u32 << 0 } else { 0 } | if self.invert_media { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.message.serialize(out);
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBotInlineMessageTextConstructor {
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
        let no_webpage = flags & (1u32 << 0) != 0;
        let invert_media = flags & (1u32 << 3) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, no_webpage, invert_media, message, entities, reply_markup })
    }
}
/// `inputBotInlineMessageMediaGeo` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineMessageMediaGeoConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `geo_point`.
    pub geo_point: crate::generated::types::InputGeoPoint,
    /// Field `heading`.
    pub heading: Option<i32>,
    /// Field `period`.
    pub period: Option<i32>,
    /// Field `proximity_notification_radius`.
    pub proximity_notification_radius: Option<i32>,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl InputBotInlineMessageMediaGeoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x96929a85;
}
impl crate::Serialize for InputBotInlineMessageMediaGeoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000f) | if self.heading.is_some() { 1u32 << 0 } else { 0 } | if self.period.is_some() { 1u32 << 1 } else { 0 } | if self.proximity_notification_radius.is_some() { 1u32 << 3 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.geo_point.serialize(out);
        if let Some(v) = &self.heading {
            v.serialize(out);
        }
        if let Some(v) = &self.period {
            v.serialize(out);
        }
        if let Some(v) = &self.proximity_notification_radius {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBotInlineMessageMediaGeoConstructor {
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
        let geo_point = <crate::generated::types::InputGeoPoint>::deserialize_depth(input, depth)?;
        let heading = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let period = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let proximity_notification_radius = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, geo_point, heading, period, proximity_notification_radius, reply_markup })
    }
}
/// `inputBotInlineMessageMediaVenue` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineMessageMediaVenueConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `geo_point`.
    pub geo_point: crate::generated::types::InputGeoPoint,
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
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl InputBotInlineMessageMediaVenueConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x417bbf11;
}
impl crate::Serialize for InputBotInlineMessageMediaVenueConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000004) | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.geo_point.serialize(out);
        self.title.serialize(out);
        self.address.serialize(out);
        self.provider.serialize(out);
        self.venue_id.serialize(out);
        self.venue_type.serialize(out);
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBotInlineMessageMediaVenueConstructor {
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
        let geo_point = <crate::generated::types::InputGeoPoint>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let address = <crate::ByteString>::deserialize_depth(input, depth)?;
        let provider = <crate::ByteString>::deserialize_depth(input, depth)?;
        let venue_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let venue_type = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, geo_point, title, address, provider, venue_id, venue_type, reply_markup })
    }
}
/// `inputBotInlineMessageMediaContact` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineMessageMediaContactConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `phone_number`.
    pub phone_number: crate::ByteString,
    /// Field `first_name`.
    pub first_name: crate::ByteString,
    /// Field `last_name`.
    pub last_name: crate::ByteString,
    /// Field `vcard`.
    pub vcard: crate::ByteString,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl InputBotInlineMessageMediaContactConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa6edbffd;
}
impl crate::Serialize for InputBotInlineMessageMediaContactConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000004) | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.phone_number.serialize(out);
        self.first_name.serialize(out);
        self.last_name.serialize(out);
        self.vcard.serialize(out);
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBotInlineMessageMediaContactConstructor {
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
        let phone_number = <crate::ByteString>::deserialize_depth(input, depth)?;
        let first_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let last_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let vcard = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, phone_number, first_name, last_name, vcard, reply_markup })
    }
}
/// `inputBotInlineMessageGame` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineMessageGameConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl InputBotInlineMessageGameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4b425864;
}
impl crate::Serialize for InputBotInlineMessageGameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000004) | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBotInlineMessageGameConstructor {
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
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, reply_markup })
    }
}
/// `inputBotInlineMessageMediaInvoice` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineMessageMediaInvoiceConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `description`.
    pub description: crate::ByteString,
    /// Field `photo`.
    pub photo: Option<crate::generated::types::InputWebDocument>,
    /// Field `invoice`.
    pub invoice: crate::generated::types::Invoice,
    /// Field `payload`.
    pub payload: crate::Bytes,
    /// Field `provider`.
    pub provider: crate::ByteString,
    /// Field `provider_data`.
    pub provider_data: crate::generated::types::DataJSON,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl InputBotInlineMessageMediaInvoiceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd7e78225;
}
impl crate::Serialize for InputBotInlineMessageMediaInvoiceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000005) | if self.photo.is_some() { 1u32 << 0 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.title.serialize(out);
        self.description.serialize(out);
        if let Some(v) = &self.photo {
            v.serialize(out);
        }
        self.invoice.serialize(out);
        self.payload.serialize(out);
        self.provider.serialize(out);
        self.provider_data.serialize(out);
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBotInlineMessageMediaInvoiceConstructor {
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
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputWebDocument>::deserialize_depth(input, depth)?) } else { None };
        let invoice = <crate::generated::types::Invoice>::deserialize_depth(input, depth)?;
        let payload = <crate::Bytes>::deserialize_depth(input, depth)?;
        let provider = <crate::ByteString>::deserialize_depth(input, depth)?;
        let provider_data = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, title, description, photo, invoice, payload, provider, provider_data, reply_markup })
    }
}
/// `inputBotInlineMessageMediaWebPage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineMessageMediaWebPageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `invert_media`.
    pub invert_media: bool,
    /// Field `force_large_media`.
    pub force_large_media: bool,
    /// Field `force_small_media`.
    pub force_small_media: bool,
    /// Field `optional`.
    pub optional: bool,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl InputBotInlineMessageMediaWebPageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbddcc510;
}
impl crate::Serialize for InputBotInlineMessageMediaWebPageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000007e) | if self.invert_media { 1u32 << 3 } else { 0 } | if self.force_large_media { 1u32 << 4 } else { 0 } | if self.force_small_media { 1u32 << 5 } else { 0 } | if self.optional { 1u32 << 6 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.message.serialize(out);
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        self.url.serialize(out);
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputBotInlineMessageMediaWebPageConstructor {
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
        let invert_media = flags & (1u32 << 3) != 0;
        let force_large_media = flags & (1u32 << 4) != 0;
        let force_small_media = flags & (1u32 << 5) != 0;
        let optional = flags & (1u32 << 6) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, invert_media, force_large_media, force_small_media, optional, message, entities, url, reply_markup })
    }
}
/// `inputBotInlineResult` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineResultConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `type`.
    pub type_: crate::ByteString,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `description`.
    pub description: Option<crate::ByteString>,
    /// Field `url`.
    pub url: Option<crate::ByteString>,
    /// Field `thumb`.
    pub thumb: Option<crate::generated::types::InputWebDocument>,
    /// Field `content`.
    pub content: Option<crate::generated::types::InputWebDocument>,
    /// Field `send_message`.
    pub send_message: crate::generated::types::InputBotInlineMessage,
}
impl InputBotInlineResultConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x88bf9319;
}
impl crate::Serialize for InputBotInlineResultConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000003e) | if self.title.is_some() { 1u32 << 1 } else { 0 } | if self.description.is_some() { 1u32 << 2 } else { 0 } | if self.url.is_some() { 1u32 << 3 } else { 0 } | if self.thumb.is_some() { 1u32 << 4 } else { 0 } | if self.content.is_some() { 1u32 << 5 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.type_.serialize(out);
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.description {
            v.serialize(out);
        }
        if let Some(v) = &self.url {
            v.serialize(out);
        }
        if let Some(v) = &self.thumb {
            v.serialize(out);
        }
        if let Some(v) = &self.content {
            v.serialize(out);
        }
        self.send_message.serialize(out);
    }
}
impl crate::Deserialize for InputBotInlineResultConstructor {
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
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let url = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let thumb = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::InputWebDocument>::deserialize_depth(input, depth)?) } else { None };
        let content = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::InputWebDocument>::deserialize_depth(input, depth)?) } else { None };
        let send_message = <crate::generated::types::InputBotInlineMessage>::deserialize_depth(input, depth)?;
        Ok(Self { flags, id, type_, title, description, url, thumb, content, send_message })
    }
}
/// `inputBotInlineResultPhoto` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineResultPhotoConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `type`.
    pub type_: crate::ByteString,
    /// Field `photo`.
    pub photo: crate::generated::types::InputPhoto,
    /// Field `send_message`.
    pub send_message: crate::generated::types::InputBotInlineMessage,
}
impl InputBotInlineResultPhotoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa8d864a7;
}
impl crate::Serialize for InputBotInlineResultPhotoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.type_.serialize(out);
        self.photo.serialize(out);
        self.send_message.serialize(out);
    }
}
impl crate::Deserialize for InputBotInlineResultPhotoConstructor {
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
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = <crate::generated::types::InputPhoto>::deserialize_depth(input, depth)?;
        let send_message = <crate::generated::types::InputBotInlineMessage>::deserialize_depth(input, depth)?;
        Ok(Self { id, type_, photo, send_message })
    }
}
/// `inputBotInlineResultDocument` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineResultDocumentConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `type`.
    pub type_: crate::ByteString,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `description`.
    pub description: Option<crate::ByteString>,
    /// Field `document`.
    pub document: crate::generated::types::InputDocument,
    /// Field `send_message`.
    pub send_message: crate::generated::types::InputBotInlineMessage,
}
impl InputBotInlineResultDocumentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfff8fdc4;
}
impl crate::Serialize for InputBotInlineResultDocumentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000006) | if self.title.is_some() { 1u32 << 1 } else { 0 } | if self.description.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.type_.serialize(out);
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.description {
            v.serialize(out);
        }
        self.document.serialize(out);
        self.send_message.serialize(out);
    }
}
impl crate::Deserialize for InputBotInlineResultDocumentConstructor {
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
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let document = <crate::generated::types::InputDocument>::deserialize_depth(input, depth)?;
        let send_message = <crate::generated::types::InputBotInlineMessage>::deserialize_depth(input, depth)?;
        Ok(Self { flags, id, type_, title, description, document, send_message })
    }
}
/// `inputBotInlineResultGame` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineResultGameConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `short_name`.
    pub short_name: crate::ByteString,
    /// Field `send_message`.
    pub send_message: crate::generated::types::InputBotInlineMessage,
}
impl InputBotInlineResultGameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4fa417f2;
}
impl crate::Serialize for InputBotInlineResultGameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.short_name.serialize(out);
        self.send_message.serialize(out);
    }
}
impl crate::Deserialize for InputBotInlineResultGameConstructor {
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
        let short_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let send_message = <crate::generated::types::InputBotInlineMessage>::deserialize_depth(input, depth)?;
        Ok(Self { id, short_name, send_message })
    }
}
/// `botInlineMessageMediaAuto` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotInlineMessageMediaAutoConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `invert_media`.
    pub invert_media: bool,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl BotInlineMessageMediaAutoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x764cf810;
}
impl crate::Serialize for BotInlineMessageMediaAutoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000e) | if self.invert_media { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.message.serialize(out);
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BotInlineMessageMediaAutoConstructor {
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
        let invert_media = flags & (1u32 << 3) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, invert_media, message, entities, reply_markup })
    }
}
/// `botInlineMessageText` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotInlineMessageTextConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `no_webpage`.
    pub no_webpage: bool,
    /// Field `invert_media`.
    pub invert_media: bool,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl BotInlineMessageTextConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8c7f65e2;
}
impl crate::Serialize for BotInlineMessageTextConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000f) | if self.no_webpage { 1u32 << 0 } else { 0 } | if self.invert_media { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.message.serialize(out);
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BotInlineMessageTextConstructor {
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
        let no_webpage = flags & (1u32 << 0) != 0;
        let invert_media = flags & (1u32 << 3) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, no_webpage, invert_media, message, entities, reply_markup })
    }
}
/// `botInlineMessageMediaGeo` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotInlineMessageMediaGeoConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `geo`.
    pub geo: crate::generated::types::GeoPoint,
    /// Field `heading`.
    pub heading: Option<i32>,
    /// Field `period`.
    pub period: Option<i32>,
    /// Field `proximity_notification_radius`.
    pub proximity_notification_radius: Option<i32>,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl BotInlineMessageMediaGeoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x051846fd;
}
impl crate::Serialize for BotInlineMessageMediaGeoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000f) | if self.heading.is_some() { 1u32 << 0 } else { 0 } | if self.period.is_some() { 1u32 << 1 } else { 0 } | if self.proximity_notification_radius.is_some() { 1u32 << 3 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.geo.serialize(out);
        if let Some(v) = &self.heading {
            v.serialize(out);
        }
        if let Some(v) = &self.period {
            v.serialize(out);
        }
        if let Some(v) = &self.proximity_notification_radius {
            v.serialize(out);
        }
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BotInlineMessageMediaGeoConstructor {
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
        let geo = <crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?;
        let heading = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let period = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let proximity_notification_radius = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, geo, heading, period, proximity_notification_radius, reply_markup })
    }
}
/// `botInlineMessageMediaVenue` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotInlineMessageMediaVenueConstructor {
    /// Field `flags`.
    pub flags: u32,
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
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl BotInlineMessageMediaVenueConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8a86659c;
}
impl crate::Serialize for BotInlineMessageMediaVenueConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000004) | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.geo.serialize(out);
        self.title.serialize(out);
        self.address.serialize(out);
        self.provider.serialize(out);
        self.venue_id.serialize(out);
        self.venue_type.serialize(out);
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BotInlineMessageMediaVenueConstructor {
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
        let geo = <crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let address = <crate::ByteString>::deserialize_depth(input, depth)?;
        let provider = <crate::ByteString>::deserialize_depth(input, depth)?;
        let venue_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let venue_type = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, geo, title, address, provider, venue_id, venue_type, reply_markup })
    }
}
/// `botInlineMessageMediaContact` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotInlineMessageMediaContactConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `phone_number`.
    pub phone_number: crate::ByteString,
    /// Field `first_name`.
    pub first_name: crate::ByteString,
    /// Field `last_name`.
    pub last_name: crate::ByteString,
    /// Field `vcard`.
    pub vcard: crate::ByteString,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl BotInlineMessageMediaContactConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x18d1cdc2;
}
impl crate::Serialize for BotInlineMessageMediaContactConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000004) | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.phone_number.serialize(out);
        self.first_name.serialize(out);
        self.last_name.serialize(out);
        self.vcard.serialize(out);
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BotInlineMessageMediaContactConstructor {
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
        let phone_number = <crate::ByteString>::deserialize_depth(input, depth)?;
        let first_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let last_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let vcard = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, phone_number, first_name, last_name, vcard, reply_markup })
    }
}
/// `botInlineMessageMediaInvoice` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotInlineMessageMediaInvoiceConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `shipping_address_requested`.
    pub shipping_address_requested: bool,
    /// Field `test`.
    pub test: bool,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `description`.
    pub description: crate::ByteString,
    /// Field `photo`.
    pub photo: Option<crate::generated::types::WebDocument>,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `total_amount`.
    pub total_amount: i64,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl BotInlineMessageMediaInvoiceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x354a9b09;
}
impl crate::Serialize for BotInlineMessageMediaInvoiceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000f) | if self.shipping_address_requested { 1u32 << 1 } else { 0 } | if self.test { 1u32 << 3 } else { 0 } | if self.photo.is_some() { 1u32 << 0 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.title.serialize(out);
        self.description.serialize(out);
        if let Some(v) = &self.photo {
            v.serialize(out);
        }
        self.currency.serialize(out);
        self.total_amount.serialize(out);
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BotInlineMessageMediaInvoiceConstructor {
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
        let shipping_address_requested = flags & (1u32 << 1) != 0;
        let test = flags & (1u32 << 3) != 0;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::WebDocument>::deserialize_depth(input, depth)?) } else { None };
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let total_amount = <i64>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, shipping_address_requested, test, title, description, photo, currency, total_amount, reply_markup })
    }
}
/// `botInlineMessageMediaWebPage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotInlineMessageMediaWebPageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `invert_media`.
    pub invert_media: bool,
    /// Field `force_large_media`.
    pub force_large_media: bool,
    /// Field `force_small_media`.
    pub force_small_media: bool,
    /// Field `manual`.
    pub manual: bool,
    /// Field `safe`.
    pub safe: bool,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl BotInlineMessageMediaWebPageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x809ad9a6;
}
impl crate::Serialize for BotInlineMessageMediaWebPageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x000001be) | if self.invert_media { 1u32 << 3 } else { 0 } | if self.force_large_media { 1u32 << 4 } else { 0 } | if self.force_small_media { 1u32 << 5 } else { 0 } | if self.manual { 1u32 << 7 } else { 0 } | if self.safe { 1u32 << 8 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.message.serialize(out);
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        self.url.serialize(out);
        if let Some(v) = &self.reply_markup {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BotInlineMessageMediaWebPageConstructor {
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
        let invert_media = flags & (1u32 << 3) != 0;
        let force_large_media = flags & (1u32 << 4) != 0;
        let force_small_media = flags & (1u32 << 5) != 0;
        let manual = flags & (1u32 << 7) != 0;
        let safe = flags & (1u32 << 8) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, invert_media, force_large_media, force_small_media, manual, safe, message, entities, url, reply_markup })
    }
}
/// `botInlineResult` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotInlineResultConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `type`.
    pub type_: crate::ByteString,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `description`.
    pub description: Option<crate::ByteString>,
    /// Field `url`.
    pub url: Option<crate::ByteString>,
    /// Field `thumb`.
    pub thumb: Option<crate::generated::types::WebDocument>,
    /// Field `content`.
    pub content: Option<crate::generated::types::WebDocument>,
    /// Field `send_message`.
    pub send_message: crate::generated::types::BotInlineMessage,
}
impl BotInlineResultConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x11965f3a;
}
impl crate::Serialize for BotInlineResultConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000003e) | if self.title.is_some() { 1u32 << 1 } else { 0 } | if self.description.is_some() { 1u32 << 2 } else { 0 } | if self.url.is_some() { 1u32 << 3 } else { 0 } | if self.thumb.is_some() { 1u32 << 4 } else { 0 } | if self.content.is_some() { 1u32 << 5 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.type_.serialize(out);
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.description {
            v.serialize(out);
        }
        if let Some(v) = &self.url {
            v.serialize(out);
        }
        if let Some(v) = &self.thumb {
            v.serialize(out);
        }
        if let Some(v) = &self.content {
            v.serialize(out);
        }
        self.send_message.serialize(out);
    }
}
impl crate::Deserialize for BotInlineResultConstructor {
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
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let url = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let thumb = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::WebDocument>::deserialize_depth(input, depth)?) } else { None };
        let content = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::WebDocument>::deserialize_depth(input, depth)?) } else { None };
        let send_message = <crate::generated::types::BotInlineMessage>::deserialize_depth(input, depth)?;
        Ok(Self { flags, id, type_, title, description, url, thumb, content, send_message })
    }
}
/// `botInlineMediaResult` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotInlineMediaResultConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `type`.
    pub type_: crate::ByteString,
    /// Field `photo`.
    pub photo: Option<crate::generated::types::Photo>,
    /// Field `document`.
    pub document: Option<crate::generated::types::Document>,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `description`.
    pub description: Option<crate::ByteString>,
    /// Field `send_message`.
    pub send_message: crate::generated::types::BotInlineMessage,
}
impl BotInlineMediaResultConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x17db940b;
}
impl crate::Serialize for BotInlineMediaResultConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000f) | if self.photo.is_some() { 1u32 << 0 } else { 0 } | if self.document.is_some() { 1u32 << 1 } else { 0 } | if self.title.is_some() { 1u32 << 2 } else { 0 } | if self.description.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.type_.serialize(out);
        if let Some(v) = &self.photo {
            v.serialize(out);
        }
        if let Some(v) = &self.document {
            v.serialize(out);
        }
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.description {
            v.serialize(out);
        }
        self.send_message.serialize(out);
    }
}
impl crate::Deserialize for BotInlineMediaResultConstructor {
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
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        let document = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        let title = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let send_message = <crate::generated::types::BotInlineMessage>::deserialize_depth(input, depth)?;
        Ok(Self { flags, id, type_, photo, document, title, description, send_message })
    }
}
/// `exportedMessageLink` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportedMessageLinkConstructor {
    /// Field `link`.
    pub link: crate::ByteString,
    /// Field `html`.
    pub html: crate::ByteString,
}
impl ExportedMessageLinkConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5dab1af4;
}
impl crate::Serialize for ExportedMessageLinkConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.link.serialize(out);
        self.html.serialize(out);
    }
}
impl crate::Deserialize for ExportedMessageLinkConstructor {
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
        let html = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { link, html })
    }
}
/// `messageFwdHeader` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageFwdHeaderConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `imported`.
    pub imported: bool,
    /// Field `saved_out`.
    pub saved_out: bool,
    /// Field `from_id`.
    pub from_id: Option<crate::generated::types::Peer>,
    /// Field `from_name`.
    pub from_name: Option<crate::ByteString>,
    /// Field `date`.
    pub date: i32,
    /// Field `channel_post`.
    pub channel_post: Option<i32>,
    /// Field `post_author`.
    pub post_author: Option<crate::ByteString>,
    /// Field `saved_from_peer`.
    pub saved_from_peer: Option<crate::generated::types::Peer>,
    /// Field `saved_from_msg_id`.
    pub saved_from_msg_id: Option<i32>,
    /// Field `saved_from_id`.
    pub saved_from_id: Option<crate::generated::types::Peer>,
    /// Field `saved_from_name`.
    pub saved_from_name: Option<crate::ByteString>,
    /// Field `saved_date`.
    pub saved_date: Option<i32>,
    /// Field `psa_type`.
    pub psa_type: Option<crate::ByteString>,
}
impl MessageFwdHeaderConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4e4df4bb;
}
impl crate::Serialize for MessageFwdHeaderConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000ffd) | if self.imported { 1u32 << 7 } else { 0 } | if self.saved_out { 1u32 << 11 } else { 0 } | if self.from_id.is_some() { 1u32 << 0 } else { 0 } | if self.from_name.is_some() { 1u32 << 5 } else { 0 } | if self.channel_post.is_some() { 1u32 << 2 } else { 0 } | if self.post_author.is_some() { 1u32 << 3 } else { 0 } | if self.saved_from_peer.is_some() { 1u32 << 4 } else { 0 } | if self.saved_from_msg_id.is_some() { 1u32 << 4 } else { 0 } | if self.saved_from_id.is_some() { 1u32 << 8 } else { 0 } | if self.saved_from_name.is_some() { 1u32 << 9 } else { 0 } | if self.saved_date.is_some() { 1u32 << 10 } else { 0 } | if self.psa_type.is_some() { 1u32 << 6 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.from_id {
            v.serialize(out);
        }
        if let Some(v) = &self.from_name {
            v.serialize(out);
        }
        self.date.serialize(out);
        if let Some(v) = &self.channel_post {
            v.serialize(out);
        }
        if let Some(v) = &self.post_author {
            v.serialize(out);
        }
        if let Some(v) = &self.saved_from_peer {
            v.serialize(out);
        }
        if let Some(v) = &self.saved_from_msg_id {
            v.serialize(out);
        }
        if let Some(v) = &self.saved_from_id {
            v.serialize(out);
        }
        if let Some(v) = &self.saved_from_name {
            v.serialize(out);
        }
        if let Some(v) = &self.saved_date {
            v.serialize(out);
        }
        if let Some(v) = &self.psa_type {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for MessageFwdHeaderConstructor {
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
        let imported = flags & (1u32 << 7) != 0;
        let saved_out = flags & (1u32 << 11) != 0;
        let from_id = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let from_name = if flags & (1u32 << 5) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let date = <i32>::deserialize_depth(input, depth)?;
        let channel_post = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let post_author = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let saved_from_peer = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let saved_from_msg_id = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let saved_from_id = if flags & (1u32 << 8) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let saved_from_name = if flags & (1u32 << 9) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let saved_date = if flags & (1u32 << 10) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let psa_type = if flags & (1u32 << 6) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, imported, saved_out, from_id, from_name, date, channel_post, post_author, saved_from_peer, saved_from_msg_id, saved_from_id, saved_from_name, saved_date, psa_type })
    }
}
/// `inputBotInlineMessageID` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineMessageIDConstructor {
    /// Field `dc_id`.
    pub dc_id: i32,
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl InputBotInlineMessageIDConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x890c3d89;
}
impl crate::Serialize for InputBotInlineMessageIDConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.dc_id.serialize(out);
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputBotInlineMessageIDConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let dc_id = <i32>::deserialize_depth(input, depth)?;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { dc_id, id, access_hash })
    }
}
/// `inputBotInlineMessageID64` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotInlineMessageID64Constructor {
    /// Field `dc_id`.
    pub dc_id: i32,
    /// Field `owner_id`.
    pub owner_id: i64,
    /// Field `id`.
    pub id: i32,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl InputBotInlineMessageID64Constructor {
    /// Combinator number.
    pub const ID: u32 = 0xb6d915d7;
}
impl crate::Serialize for InputBotInlineMessageID64Constructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.dc_id.serialize(out);
        self.owner_id.serialize(out);
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputBotInlineMessageID64Constructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let dc_id = <i32>::deserialize_depth(input, depth)?;
        let owner_id = <i64>::deserialize_depth(input, depth)?;
        let id = <i32>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { dc_id, owner_id, id, access_hash })
    }
}
/// `inlineBotSwitchPM` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InlineBotSwitchPMConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `start_param`.
    pub start_param: crate::ByteString,
}
impl InlineBotSwitchPMConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3c20629f;
}
impl crate::Serialize for InlineBotSwitchPMConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.start_param.serialize(out);
    }
}
impl crate::Deserialize for InlineBotSwitchPMConstructor {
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
        let start_param = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { text, start_param })
    }
}
/// `topPeer` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `rating`.
    pub rating: f64,
}
impl TopPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xedcdc05b;
}
impl crate::Serialize for TopPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.rating.serialize(out);
    }
}
impl crate::Deserialize for TopPeerConstructor {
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
        let rating = <f64>::deserialize_depth(input, depth)?;
        Ok(Self { peer, rating })
    }
}
/// `topPeerCategoryBotsPM` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerCategoryBotsPMConstructor {
}
impl TopPeerCategoryBotsPMConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xab661b5b;
}
impl crate::Serialize for TopPeerCategoryBotsPMConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for TopPeerCategoryBotsPMConstructor {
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
/// `topPeerCategoryBotsInline` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerCategoryBotsInlineConstructor {
}
impl TopPeerCategoryBotsInlineConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x148677e2;
}
impl crate::Serialize for TopPeerCategoryBotsInlineConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for TopPeerCategoryBotsInlineConstructor {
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
/// `topPeerCategoryCorrespondents` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerCategoryCorrespondentsConstructor {
}
impl TopPeerCategoryCorrespondentsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0637b7ed;
}
impl crate::Serialize for TopPeerCategoryCorrespondentsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for TopPeerCategoryCorrespondentsConstructor {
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
/// `topPeerCategoryGroups` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerCategoryGroupsConstructor {
}
impl TopPeerCategoryGroupsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbd17a14a;
}
impl crate::Serialize for TopPeerCategoryGroupsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for TopPeerCategoryGroupsConstructor {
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
/// `topPeerCategoryChannels` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerCategoryChannelsConstructor {
}
impl TopPeerCategoryChannelsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x161d9628;
}
impl crate::Serialize for TopPeerCategoryChannelsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for TopPeerCategoryChannelsConstructor {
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
/// `topPeerCategoryPhoneCalls` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerCategoryPhoneCallsConstructor {
}
impl TopPeerCategoryPhoneCallsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1e76a78c;
}
impl crate::Serialize for TopPeerCategoryPhoneCallsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for TopPeerCategoryPhoneCallsConstructor {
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
/// `topPeerCategoryForwardUsers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerCategoryForwardUsersConstructor {
}
impl TopPeerCategoryForwardUsersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa8406ca9;
}
impl crate::Serialize for TopPeerCategoryForwardUsersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for TopPeerCategoryForwardUsersConstructor {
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
/// `topPeerCategoryForwardChats` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerCategoryForwardChatsConstructor {
}
impl TopPeerCategoryForwardChatsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfbeec0f0;
}
impl crate::Serialize for TopPeerCategoryForwardChatsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for TopPeerCategoryForwardChatsConstructor {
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
/// `topPeerCategoryBotsApp` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerCategoryBotsAppConstructor {
}
impl TopPeerCategoryBotsAppConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfd9e7bec;
}
impl crate::Serialize for TopPeerCategoryBotsAppConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for TopPeerCategoryBotsAppConstructor {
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
/// `topPeerCategoryBotsGuestChat` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerCategoryBotsGuestChatConstructor {
}
impl TopPeerCategoryBotsGuestChatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6c24f3dd;
}
impl crate::Serialize for TopPeerCategoryBotsGuestChatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for TopPeerCategoryBotsGuestChatConstructor {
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
/// `topPeerCategoryPeers` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TopPeerCategoryPeersConstructor {
    /// Field `category`.
    pub category: crate::generated::types::TopPeerCategory,
    /// Field `count`.
    pub count: i32,
    /// Field `peers`.
    pub peers: Vec<crate::generated::types::TopPeer>,
}
impl TopPeerCategoryPeersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfb834291;
}
impl crate::Serialize for TopPeerCategoryPeersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.category.serialize(out);
        self.count.serialize(out);
        self.peers.serialize(out);
    }
}
impl crate::Deserialize for TopPeerCategoryPeersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let category = <crate::generated::types::TopPeerCategory>::deserialize_depth(input, depth)?;
        let count = <i32>::deserialize_depth(input, depth)?;
        let peers = <Vec<crate::generated::types::TopPeer>>::deserialize_depth(input, depth)?;
        Ok(Self { category, count, peers })
    }
}
/// `draftMessageEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DraftMessageEmptyConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `date`.
    pub date: Option<i32>,
}
impl DraftMessageEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1b0c841a;
}
impl crate::Serialize for DraftMessageEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.date.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.date {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for DraftMessageEmptyConstructor {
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
        let date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, date })
    }
}
/// `draftMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DraftMessageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `no_webpage`.
    pub no_webpage: bool,
    /// Field `invert_media`.
    pub invert_media: bool,
    /// Field `reply_to`.
    pub reply_to: Option<crate::generated::types::InputReplyTo>,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `media`.
    pub media: Option<crate::generated::types::InputMedia>,
    /// Field `date`.
    pub date: i32,
    /// Field `effect`.
    pub effect: Option<i64>,
    /// Field `suggested_post`.
    pub suggested_post: Option<crate::generated::types::SuggestedPost>,
}
impl DraftMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x96eaa5eb;
}
impl crate::Serialize for DraftMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x000001fa) | if self.no_webpage { 1u32 << 1 } else { 0 } | if self.invert_media { 1u32 << 6 } else { 0 } | if self.reply_to.is_some() { 1u32 << 4 } else { 0 } | if self.entities.is_some() { 1u32 << 3 } else { 0 } | if self.media.is_some() { 1u32 << 5 } else { 0 } | if self.effect.is_some() { 1u32 << 7 } else { 0 } | if self.suggested_post.is_some() { 1u32 << 8 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.reply_to {
            v.serialize(out);
        }
        self.message.serialize(out);
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
        if let Some(v) = &self.media {
            v.serialize(out);
        }
        self.date.serialize(out);
        if let Some(v) = &self.effect {
            v.serialize(out);
        }
        if let Some(v) = &self.suggested_post {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for DraftMessageConstructor {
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
        let no_webpage = flags & (1u32 << 1) != 0;
        let invert_media = flags & (1u32 << 6) != 0;
        let reply_to = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::InputReplyTo>::deserialize_depth(input, depth)?) } else { None };
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let media = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::InputMedia>::deserialize_depth(input, depth)?) } else { None };
        let date = <i32>::deserialize_depth(input, depth)?;
        let effect = if flags & (1u32 << 7) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let suggested_post = if flags & (1u32 << 8) != 0 { Some(<crate::generated::types::SuggestedPost>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, no_webpage, invert_media, reply_to, message, entities, media, date, effect, suggested_post })
    }
}
/// `stickerSetCovered` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StickerSetCoveredConstructor {
    /// Field `set`.
    pub set: crate::generated::types::StickerSet,
    /// Field `cover`.
    pub cover: crate::generated::types::Document,
}
impl StickerSetCoveredConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6410a5d2;
}
impl crate::Serialize for StickerSetCoveredConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.set.serialize(out);
        self.cover.serialize(out);
    }
}
impl crate::Deserialize for StickerSetCoveredConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let set = <crate::generated::types::StickerSet>::deserialize_depth(input, depth)?;
        let cover = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        Ok(Self { set, cover })
    }
}
/// `stickerSetMultiCovered` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StickerSetMultiCoveredConstructor {
    /// Field `set`.
    pub set: crate::generated::types::StickerSet,
    /// Field `covers`.
    pub covers: Vec<crate::generated::types::Document>,
}
impl StickerSetMultiCoveredConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3407e51b;
}
impl crate::Serialize for StickerSetMultiCoveredConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.set.serialize(out);
        self.covers.serialize(out);
    }
}
impl crate::Deserialize for StickerSetMultiCoveredConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let set = <crate::generated::types::StickerSet>::deserialize_depth(input, depth)?;
        let covers = <Vec<crate::generated::types::Document>>::deserialize_depth(input, depth)?;
        Ok(Self { set, covers })
    }
}
/// `stickerSetFullCovered` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StickerSetFullCoveredConstructor {
    /// Field `set`.
    pub set: crate::generated::types::StickerSet,
    /// Field `packs`.
    pub packs: Vec<crate::generated::types::StickerPack>,
    /// Field `keywords`.
    pub keywords: Vec<crate::generated::types::StickerKeyword>,
    /// Field `documents`.
    pub documents: Vec<crate::generated::types::Document>,
}
impl StickerSetFullCoveredConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x40d13c0e;
}
impl crate::Serialize for StickerSetFullCoveredConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.set.serialize(out);
        self.packs.serialize(out);
        self.keywords.serialize(out);
        self.documents.serialize(out);
    }
}
impl crate::Deserialize for StickerSetFullCoveredConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let set = <crate::generated::types::StickerSet>::deserialize_depth(input, depth)?;
        let packs = <Vec<crate::generated::types::StickerPack>>::deserialize_depth(input, depth)?;
        let keywords = <Vec<crate::generated::types::StickerKeyword>>::deserialize_depth(input, depth)?;
        let documents = <Vec<crate::generated::types::Document>>::deserialize_depth(input, depth)?;
        Ok(Self { set, packs, keywords, documents })
    }
}
/// `stickerSetNoCovered` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StickerSetNoCoveredConstructor {
    /// Field `set`.
    pub set: crate::generated::types::StickerSet,
}
impl StickerSetNoCoveredConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x77b15d1c;
}
impl crate::Serialize for StickerSetNoCoveredConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.set.serialize(out);
    }
}
impl crate::Deserialize for StickerSetNoCoveredConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let set = <crate::generated::types::StickerSet>::deserialize_depth(input, depth)?;
        Ok(Self { set })
    }
}
/// `maskCoords` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MaskCoordsConstructor {
    /// Field `n`.
    pub n: i32,
    /// Field `x`.
    pub x: f64,
    /// Field `y`.
    pub y: f64,
    /// Field `zoom`.
    pub zoom: f64,
}
impl MaskCoordsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xaed6dbb2;
}
impl crate::Serialize for MaskCoordsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.n.serialize(out);
        self.x.serialize(out);
        self.y.serialize(out);
        self.zoom.serialize(out);
    }
}
impl crate::Deserialize for MaskCoordsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let n = <i32>::deserialize_depth(input, depth)?;
        let x = <f64>::deserialize_depth(input, depth)?;
        let y = <f64>::deserialize_depth(input, depth)?;
        let zoom = <f64>::deserialize_depth(input, depth)?;
        Ok(Self { n, x, y, zoom })
    }
}
/// `inputStickeredMediaPhoto` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickeredMediaPhotoConstructor {
    /// Field `id`.
    pub id: crate::generated::types::InputPhoto,
}
impl InputStickeredMediaPhotoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4a992157;
}
impl crate::Serialize for InputStickeredMediaPhotoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
    }
}
impl crate::Deserialize for InputStickeredMediaPhotoConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <crate::generated::types::InputPhoto>::deserialize_depth(input, depth)?;
        Ok(Self { id })
    }
}
/// `inputStickeredMediaDocument` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickeredMediaDocumentConstructor {
    /// Field `id`.
    pub id: crate::generated::types::InputDocument,
}
impl InputStickeredMediaDocumentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0438865b;
}
impl crate::Serialize for InputStickeredMediaDocumentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
    }
}
impl crate::Deserialize for InputStickeredMediaDocumentConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let id = <crate::generated::types::InputDocument>::deserialize_depth(input, depth)?;
        Ok(Self { id })
    }
}
/// `game` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct GameConstructor {
    /// Field `flags`.
    pub flags: u32,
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
}
impl GameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbdf9653b;
}
impl crate::Serialize for GameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.document.is_some() { 1u32 << 0 } else { 0 };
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
    }
}
impl crate::Deserialize for GameConstructor {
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
        let short_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = <crate::generated::types::Photo>::deserialize_depth(input, depth)?;
        let document = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, id, access_hash, short_name, title, description, photo, document })
    }
}
/// `inputGameID` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputGameIDConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl InputGameIDConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x032c3e77;
}
impl crate::Serialize for InputGameIDConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputGameIDConstructor {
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
/// `inputGameShortName` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputGameShortNameConstructor {
    /// Field `bot_id`.
    pub bot_id: crate::generated::types::InputUser,
    /// Field `short_name`.
    pub short_name: crate::ByteString,
}
impl InputGameShortNameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc331e80a;
}
impl crate::Serialize for InputGameShortNameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.bot_id.serialize(out);
        self.short_name.serialize(out);
    }
}
impl crate::Deserialize for InputGameShortNameConstructor {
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
/// `highScore` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct HighScoreConstructor {
    /// Field `pos`.
    pub pos: i32,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `score`.
    pub score: i32,
}
impl HighScoreConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x73a379eb;
}
impl crate::Serialize for HighScoreConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.pos.serialize(out);
        self.user_id.serialize(out);
        self.score.serialize(out);
    }
}
impl crate::Deserialize for HighScoreConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let pos = <i32>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let score = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { pos, user_id, score })
    }
}
/// `textEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextEmptyConstructor {
}
impl TextEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdc3d824f;
}
impl crate::Serialize for TextEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for TextEmptyConstructor {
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
/// `textPlain` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextPlainConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
}
impl TextPlainConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x744694e0;
}
impl crate::Serialize for TextPlainConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for TextPlainConstructor {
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
        Ok(Self { text })
    }
}
/// `textBold` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextBoldConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl TextBoldConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6724abc4;
}
impl crate::Serialize for TextBoldConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for TextBoldConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `textItalic` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextItalicConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl TextItalicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd912a59c;
}
impl crate::Serialize for TextItalicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for TextItalicConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `textUnderline` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextUnderlineConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl TextUnderlineConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc12622c4;
}
impl crate::Serialize for TextUnderlineConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for TextUnderlineConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `textStrike` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextStrikeConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl TextStrikeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9bf8bb95;
}
impl crate::Serialize for TextStrikeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for TextStrikeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `textFixed` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextFixedConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl TextFixedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6c3f19b9;
}
impl crate::Serialize for TextFixedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for TextFixedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `textUrl` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextUrlConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `webpage_id`.
    pub webpage_id: i64,
}
impl TextUrlConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3c2884c1;
}
impl crate::Serialize for TextUrlConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.url.serialize(out);
        self.webpage_id.serialize(out);
    }
}
impl crate::Deserialize for TextUrlConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let webpage_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { text, url, webpage_id })
    }
}
/// `textEmail` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextEmailConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `email`.
    pub email: crate::ByteString,
}
impl TextEmailConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xde5a0dd6;
}
impl crate::Serialize for TextEmailConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.email.serialize(out);
    }
}
impl crate::Deserialize for TextEmailConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        let email = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { text, email })
    }
}
/// `textConcat` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextConcatConstructor {
    /// Field `texts`.
    pub texts: Vec<crate::generated::types::RichText>,
}
impl TextConcatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7e6260d7;
}
impl crate::Serialize for TextConcatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.texts.serialize(out);
    }
}
impl crate::Deserialize for TextConcatConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let texts = <Vec<crate::generated::types::RichText>>::deserialize_depth(input, depth)?;
        Ok(Self { texts })
    }
}
/// `textSubscript` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextSubscriptConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl TextSubscriptConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xed6a8504;
}
impl crate::Serialize for TextSubscriptConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for TextSubscriptConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `textSuperscript` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextSuperscriptConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl TextSuperscriptConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc7fb5e01;
}
impl crate::Serialize for TextSuperscriptConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for TextSuperscriptConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `textMarked` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextMarkedConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl TextMarkedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x034b8621;
}
impl crate::Serialize for TextMarkedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for TextMarkedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `textPhone` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextPhoneConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `phone`.
    pub phone: crate::ByteString,
}
impl TextPhoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1ccb966a;
}
impl crate::Serialize for TextPhoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.phone.serialize(out);
    }
}
impl crate::Deserialize for TextPhoneConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        let phone = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { text, phone })
    }
}
/// `textImage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextImageConstructor {
    /// Field `document_id`.
    pub document_id: i64,
    /// Field `w`.
    pub w: i32,
    /// Field `h`.
    pub h: i32,
}
impl TextImageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x081ccf4f;
}
impl crate::Serialize for TextImageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.document_id.serialize(out);
        self.w.serialize(out);
        self.h.serialize(out);
    }
}
impl crate::Deserialize for TextImageConstructor {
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
        let w = <i32>::deserialize_depth(input, depth)?;
        let h = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { document_id, w, h })
    }
}
/// `textAnchor` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TextAnchorConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `name`.
    pub name: crate::ByteString,
}
impl TextAnchorConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x35553762;
}
impl crate::Serialize for TextAnchorConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.name.serialize(out);
    }
}
impl crate::Deserialize for TextAnchorConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        let name = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { text, name })
    }
}
/// `pageBlockUnsupported` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockUnsupportedConstructor {
}
impl PageBlockUnsupportedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x13567e8a;
}
impl crate::Serialize for PageBlockUnsupportedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PageBlockUnsupportedConstructor {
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
/// `pageBlockTitle` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockTitleConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl PageBlockTitleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x70abc3fd;
}
impl crate::Serialize for PageBlockTitleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for PageBlockTitleConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `pageBlockSubtitle` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockSubtitleConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl PageBlockSubtitleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8ffa9a1f;
}
impl crate::Serialize for PageBlockSubtitleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for PageBlockSubtitleConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `pageBlockAuthorDate` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockAuthorDateConstructor {
    /// Field `author`.
    pub author: crate::generated::types::RichText,
    /// Field `published_date`.
    pub published_date: i32,
}
impl PageBlockAuthorDateConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbaafe5e0;
}
impl crate::Serialize for PageBlockAuthorDateConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.author.serialize(out);
        self.published_date.serialize(out);
    }
}
impl crate::Deserialize for PageBlockAuthorDateConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let author = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        let published_date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { author, published_date })
    }
}
/// `pageBlockHeader` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockHeaderConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl PageBlockHeaderConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbfd064ec;
}
impl crate::Serialize for PageBlockHeaderConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for PageBlockHeaderConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `pageBlockSubheader` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockSubheaderConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl PageBlockSubheaderConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf12bb6e1;
}
impl crate::Serialize for PageBlockSubheaderConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for PageBlockSubheaderConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `pageBlockParagraph` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockParagraphConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl PageBlockParagraphConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x467a0766;
}
impl crate::Serialize for PageBlockParagraphConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for PageBlockParagraphConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `pageBlockPreformatted` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockPreformattedConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `language`.
    pub language: crate::ByteString,
}
impl PageBlockPreformattedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc070d93e;
}
impl crate::Serialize for PageBlockPreformattedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.language.serialize(out);
    }
}
impl crate::Deserialize for PageBlockPreformattedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        let language = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { text, language })
    }
}
/// `pageBlockFooter` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockFooterConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl PageBlockFooterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x48870999;
}
impl crate::Serialize for PageBlockFooterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for PageBlockFooterConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `pageBlockDivider` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockDividerConstructor {
}
impl PageBlockDividerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdb20b188;
}
impl crate::Serialize for PageBlockDividerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PageBlockDividerConstructor {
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
/// `pageBlockAnchor` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockAnchorConstructor {
    /// Field `name`.
    pub name: crate::ByteString,
}
impl PageBlockAnchorConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xce0d37b0;
}
impl crate::Serialize for PageBlockAnchorConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.name.serialize(out);
    }
}
impl crate::Deserialize for PageBlockAnchorConstructor {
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
        Ok(Self { name })
    }
}
/// `pageBlockList` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockListConstructor {
    /// Field `items`.
    pub items: Vec<crate::generated::types::PageListItem>,
}
impl PageBlockListConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe4e88011;
}
impl crate::Serialize for PageBlockListConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.items.serialize(out);
    }
}
impl crate::Deserialize for PageBlockListConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let items = <Vec<crate::generated::types::PageListItem>>::deserialize_depth(input, depth)?;
        Ok(Self { items })
    }
}
/// `pageBlockBlockquote` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockBlockquoteConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `caption`.
    pub caption: crate::generated::types::RichText,
}
impl PageBlockBlockquoteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x263d7c26;
}
impl crate::Serialize for PageBlockBlockquoteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.caption.serialize(out);
    }
}
impl crate::Deserialize for PageBlockBlockquoteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        let caption = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text, caption })
    }
}
/// `pageBlockPullquote` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockPullquoteConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `caption`.
    pub caption: crate::generated::types::RichText,
}
impl PageBlockPullquoteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4f4456d3;
}
impl crate::Serialize for PageBlockPullquoteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.caption.serialize(out);
    }
}
impl crate::Deserialize for PageBlockPullquoteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        let caption = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text, caption })
    }
}
/// `pageBlockPhoto` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockPhotoConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `photo_id`.
    pub photo_id: i64,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
    /// Field `url`.
    pub url: Option<crate::ByteString>,
    /// Field `webpage_id`.
    pub webpage_id: Option<i64>,
}
impl PageBlockPhotoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1759c560;
}
impl crate::Serialize for PageBlockPhotoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.url.is_some() { 1u32 << 0 } else { 0 } | if self.webpage_id.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.photo_id.serialize(out);
        self.caption.serialize(out);
        if let Some(v) = &self.url {
            v.serialize(out);
        }
        if let Some(v) = &self.webpage_id {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PageBlockPhotoConstructor {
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
        let photo_id = <i64>::deserialize_depth(input, depth)?;
        let caption = <crate::generated::types::PageCaption>::deserialize_depth(input, depth)?;
        let url = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let webpage_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, photo_id, caption, url, webpage_id })
    }
}
/// `pageBlockVideo` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockVideoConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `autoplay`.
    pub autoplay: bool,
    /// Field `loop`.
    pub loop_: bool,
    /// Field `video_id`.
    pub video_id: i64,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl PageBlockVideoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7c8fe7b6;
}
impl crate::Serialize for PageBlockVideoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.autoplay { 1u32 << 0 } else { 0 } | if self.loop_ { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.video_id.serialize(out);
        self.caption.serialize(out);
    }
}
impl crate::Deserialize for PageBlockVideoConstructor {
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
        let autoplay = flags & (1u32 << 0) != 0;
        let loop_ = flags & (1u32 << 1) != 0;
        let video_id = <i64>::deserialize_depth(input, depth)?;
        let caption = <crate::generated::types::PageCaption>::deserialize_depth(input, depth)?;
        Ok(Self { flags, autoplay, loop_, video_id, caption })
    }
}
/// `pageBlockCover` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockCoverConstructor {
    /// Field `cover`.
    pub cover: crate::generated::types::PageBlock,
}
impl PageBlockCoverConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x39f23300;
}
impl crate::Serialize for PageBlockCoverConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.cover.serialize(out);
    }
}
impl crate::Deserialize for PageBlockCoverConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let cover = <crate::generated::types::PageBlock>::deserialize_depth(input, depth)?;
        Ok(Self { cover })
    }
}
/// `pageBlockEmbed` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockEmbedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `full_width`.
    pub full_width: bool,
    /// Field `allow_scrolling`.
    pub allow_scrolling: bool,
    /// Field `url`.
    pub url: Option<crate::ByteString>,
    /// Field `html`.
    pub html: Option<crate::ByteString>,
    /// Field `poster_photo_id`.
    pub poster_photo_id: Option<i64>,
    /// Field `w`.
    pub w: Option<i32>,
    /// Field `h`.
    pub h: Option<i32>,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl PageBlockEmbedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa8718dc5;
}
impl crate::Serialize for PageBlockEmbedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000003f) | if self.full_width { 1u32 << 0 } else { 0 } | if self.allow_scrolling { 1u32 << 3 } else { 0 } | if self.url.is_some() { 1u32 << 1 } else { 0 } | if self.html.is_some() { 1u32 << 2 } else { 0 } | if self.poster_photo_id.is_some() { 1u32 << 4 } else { 0 } | if self.w.is_some() { 1u32 << 5 } else { 0 } | if self.h.is_some() { 1u32 << 5 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.url {
            v.serialize(out);
        }
        if let Some(v) = &self.html {
            v.serialize(out);
        }
        if let Some(v) = &self.poster_photo_id {
            v.serialize(out);
        }
        if let Some(v) = &self.w {
            v.serialize(out);
        }
        if let Some(v) = &self.h {
            v.serialize(out);
        }
        self.caption.serialize(out);
    }
}
impl crate::Deserialize for PageBlockEmbedConstructor {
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
        let full_width = flags & (1u32 << 0) != 0;
        let allow_scrolling = flags & (1u32 << 3) != 0;
        let url = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let html = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let poster_photo_id = if flags & (1u32 << 4) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let w = if flags & (1u32 << 5) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let h = if flags & (1u32 << 5) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let caption = <crate::generated::types::PageCaption>::deserialize_depth(input, depth)?;
        Ok(Self { flags, full_width, allow_scrolling, url, html, poster_photo_id, w, h, caption })
    }
}
/// `pageBlockEmbedPost` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockEmbedPostConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `webpage_id`.
    pub webpage_id: i64,
    /// Field `author_photo_id`.
    pub author_photo_id: i64,
    /// Field `author`.
    pub author: crate::ByteString,
    /// Field `date`.
    pub date: i32,
    /// Field `blocks`.
    pub blocks: Vec<crate::generated::types::PageBlock>,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl PageBlockEmbedPostConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf259a80b;
}
impl crate::Serialize for PageBlockEmbedPostConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.webpage_id.serialize(out);
        self.author_photo_id.serialize(out);
        self.author.serialize(out);
        self.date.serialize(out);
        self.blocks.serialize(out);
        self.caption.serialize(out);
    }
}
impl crate::Deserialize for PageBlockEmbedPostConstructor {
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
        let webpage_id = <i64>::deserialize_depth(input, depth)?;
        let author_photo_id = <i64>::deserialize_depth(input, depth)?;
        let author = <crate::ByteString>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let blocks = <Vec<crate::generated::types::PageBlock>>::deserialize_depth(input, depth)?;
        let caption = <crate::generated::types::PageCaption>::deserialize_depth(input, depth)?;
        Ok(Self { url, webpage_id, author_photo_id, author, date, blocks, caption })
    }
}
/// `pageBlockCollage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockCollageConstructor {
    /// Field `items`.
    pub items: Vec<crate::generated::types::PageBlock>,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl PageBlockCollageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x65a0fa4d;
}
impl crate::Serialize for PageBlockCollageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.items.serialize(out);
        self.caption.serialize(out);
    }
}
impl crate::Deserialize for PageBlockCollageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let items = <Vec<crate::generated::types::PageBlock>>::deserialize_depth(input, depth)?;
        let caption = <crate::generated::types::PageCaption>::deserialize_depth(input, depth)?;
        Ok(Self { items, caption })
    }
}
/// `pageBlockSlideshow` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockSlideshowConstructor {
    /// Field `items`.
    pub items: Vec<crate::generated::types::PageBlock>,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl PageBlockSlideshowConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x031f9590;
}
impl crate::Serialize for PageBlockSlideshowConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.items.serialize(out);
        self.caption.serialize(out);
    }
}
impl crate::Deserialize for PageBlockSlideshowConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let items = <Vec<crate::generated::types::PageBlock>>::deserialize_depth(input, depth)?;
        let caption = <crate::generated::types::PageCaption>::deserialize_depth(input, depth)?;
        Ok(Self { items, caption })
    }
}
/// `pageBlockChannel` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockChannelConstructor {
    /// Field `channel`.
    pub channel: crate::generated::types::Chat,
}
impl PageBlockChannelConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xef1751b5;
}
impl crate::Serialize for PageBlockChannelConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.channel.serialize(out);
    }
}
impl crate::Deserialize for PageBlockChannelConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let channel = <crate::generated::types::Chat>::deserialize_depth(input, depth)?;
        Ok(Self { channel })
    }
}
/// `pageBlockAudio` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockAudioConstructor {
    /// Field `audio_id`.
    pub audio_id: i64,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl PageBlockAudioConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x804361ea;
}
impl crate::Serialize for PageBlockAudioConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.audio_id.serialize(out);
        self.caption.serialize(out);
    }
}
impl crate::Deserialize for PageBlockAudioConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let audio_id = <i64>::deserialize_depth(input, depth)?;
        let caption = <crate::generated::types::PageCaption>::deserialize_depth(input, depth)?;
        Ok(Self { audio_id, caption })
    }
}
/// `pageBlockKicker` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockKickerConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl PageBlockKickerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1e148390;
}
impl crate::Serialize for PageBlockKickerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for PageBlockKickerConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text })
    }
}
/// `pageBlockTable` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockTableConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `bordered`.
    pub bordered: bool,
    /// Field `striped`.
    pub striped: bool,
    /// Field `title`.
    pub title: crate::generated::types::RichText,
    /// Field `rows`.
    pub rows: Vec<crate::generated::types::PageTableRow>,
}
impl PageBlockTableConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbf4dea82;
}
impl crate::Serialize for PageBlockTableConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.bordered { 1u32 << 0 } else { 0 } | if self.striped { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.title.serialize(out);
        self.rows.serialize(out);
    }
}
impl crate::Deserialize for PageBlockTableConstructor {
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
        let bordered = flags & (1u32 << 0) != 0;
        let striped = flags & (1u32 << 1) != 0;
        let title = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        let rows = <Vec<crate::generated::types::PageTableRow>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, bordered, striped, title, rows })
    }
}
/// `pageBlockOrderedList` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockOrderedListConstructor {
    /// Field `items`.
    pub items: Vec<crate::generated::types::PageListOrderedItem>,
}
impl PageBlockOrderedListConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9a8ae1e1;
}
impl crate::Serialize for PageBlockOrderedListConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.items.serialize(out);
    }
}
impl crate::Deserialize for PageBlockOrderedListConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let items = <Vec<crate::generated::types::PageListOrderedItem>>::deserialize_depth(input, depth)?;
        Ok(Self { items })
    }
}
/// `pageBlockDetails` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockDetailsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `open`.
    pub open: bool,
    /// Field `blocks`.
    pub blocks: Vec<crate::generated::types::PageBlock>,
    /// Field `title`.
    pub title: crate::generated::types::RichText,
}
impl PageBlockDetailsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x76768bed;
}
impl crate::Serialize for PageBlockDetailsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.open { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.blocks.serialize(out);
        self.title.serialize(out);
    }
}
impl crate::Deserialize for PageBlockDetailsConstructor {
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
        let open = flags & (1u32 << 0) != 0;
        let blocks = <Vec<crate::generated::types::PageBlock>>::deserialize_depth(input, depth)?;
        let title = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { flags, open, blocks, title })
    }
}
/// `pageBlockRelatedArticles` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockRelatedArticlesConstructor {
    /// Field `title`.
    pub title: crate::generated::types::RichText,
    /// Field `articles`.
    pub articles: Vec<crate::generated::types::PageRelatedArticle>,
}
impl PageBlockRelatedArticlesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x16115a96;
}
impl crate::Serialize for PageBlockRelatedArticlesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.title.serialize(out);
        self.articles.serialize(out);
    }
}
impl crate::Deserialize for PageBlockRelatedArticlesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let title = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        let articles = <Vec<crate::generated::types::PageRelatedArticle>>::deserialize_depth(input, depth)?;
        Ok(Self { title, articles })
    }
}
/// `pageBlockMap` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageBlockMapConstructor {
    /// Field `geo`.
    pub geo: crate::generated::types::GeoPoint,
    /// Field `zoom`.
    pub zoom: i32,
    /// Field `w`.
    pub w: i32,
    /// Field `h`.
    pub h: i32,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl PageBlockMapConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa44f3ef6;
}
impl crate::Serialize for PageBlockMapConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.geo.serialize(out);
        self.zoom.serialize(out);
        self.w.serialize(out);
        self.h.serialize(out);
        self.caption.serialize(out);
    }
}
impl crate::Deserialize for PageBlockMapConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let geo = <crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?;
        let zoom = <i32>::deserialize_depth(input, depth)?;
        let w = <i32>::deserialize_depth(input, depth)?;
        let h = <i32>::deserialize_depth(input, depth)?;
        let caption = <crate::generated::types::PageCaption>::deserialize_depth(input, depth)?;
        Ok(Self { geo, zoom, w, h, caption })
    }
}
/// `phoneCallDiscardReasonMissed` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallDiscardReasonMissedConstructor {
}
impl PhoneCallDiscardReasonMissedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x85e42301;
}
impl crate::Serialize for PhoneCallDiscardReasonMissedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PhoneCallDiscardReasonMissedConstructor {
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
/// `phoneCallDiscardReasonDisconnect` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallDiscardReasonDisconnectConstructor {
}
impl PhoneCallDiscardReasonDisconnectConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe095c1a0;
}
impl crate::Serialize for PhoneCallDiscardReasonDisconnectConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PhoneCallDiscardReasonDisconnectConstructor {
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
/// `phoneCallDiscardReasonHangup` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallDiscardReasonHangupConstructor {
}
impl PhoneCallDiscardReasonHangupConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x57adc690;
}
impl crate::Serialize for PhoneCallDiscardReasonHangupConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PhoneCallDiscardReasonHangupConstructor {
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
/// `phoneCallDiscardReasonBusy` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallDiscardReasonBusyConstructor {
}
impl PhoneCallDiscardReasonBusyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfaf7e8c9;
}
impl crate::Serialize for PhoneCallDiscardReasonBusyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PhoneCallDiscardReasonBusyConstructor {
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
/// `phoneCallDiscardReasonMigrateConferenceCall` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallDiscardReasonMigrateConferenceCallConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
}
impl PhoneCallDiscardReasonMigrateConferenceCallConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9fbbf1f7;
}
impl crate::Serialize for PhoneCallDiscardReasonMigrateConferenceCallConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.slug.serialize(out);
    }
}
impl crate::Deserialize for PhoneCallDiscardReasonMigrateConferenceCallConstructor {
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
/// `dataJSON` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DataJSONConstructor {
    /// Field `data`.
    pub data: crate::ByteString,
}
impl DataJSONConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7d748d04;
}
impl crate::Serialize for DataJSONConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.data.serialize(out);
    }
}
impl crate::Deserialize for DataJSONConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let data = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { data })
    }
}
/// `labeledPrice` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct LabeledPriceConstructor {
    /// Field `label`.
    pub label: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
}
impl LabeledPriceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcb296bf8;
}
impl crate::Serialize for LabeledPriceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.label.serialize(out);
        self.amount.serialize(out);
    }
}
impl crate::Deserialize for LabeledPriceConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let label = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { label, amount })
    }
}
/// `invoice` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InvoiceConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `test`.
    pub test: bool,
    /// Field `name_requested`.
    pub name_requested: bool,
    /// Field `phone_requested`.
    pub phone_requested: bool,
    /// Field `email_requested`.
    pub email_requested: bool,
    /// Field `shipping_address_requested`.
    pub shipping_address_requested: bool,
    /// Field `flexible`.
    pub flexible: bool,
    /// Field `phone_to_provider`.
    pub phone_to_provider: bool,
    /// Field `email_to_provider`.
    pub email_to_provider: bool,
    /// Field `recurring`.
    pub recurring: bool,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `prices`.
    pub prices: Vec<crate::generated::types::LabeledPrice>,
    /// Field `max_tip_amount`.
    pub max_tip_amount: Option<i64>,
    /// Field `suggested_tip_amounts`.
    pub suggested_tip_amounts: Option<Vec<i64>>,
    /// Field `terms_url`.
    pub terms_url: Option<crate::ByteString>,
    /// Field `subscription_period`.
    pub subscription_period: Option<i32>,
}
impl InvoiceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x049ee584;
}
impl crate::Serialize for InvoiceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000fff) | if self.test { 1u32 << 0 } else { 0 } | if self.name_requested { 1u32 << 1 } else { 0 } | if self.phone_requested { 1u32 << 2 } else { 0 } | if self.email_requested { 1u32 << 3 } else { 0 } | if self.shipping_address_requested { 1u32 << 4 } else { 0 } | if self.flexible { 1u32 << 5 } else { 0 } | if self.phone_to_provider { 1u32 << 6 } else { 0 } | if self.email_to_provider { 1u32 << 7 } else { 0 } | if self.recurring { 1u32 << 9 } else { 0 } | if self.max_tip_amount.is_some() { 1u32 << 8 } else { 0 } | if self.suggested_tip_amounts.is_some() { 1u32 << 8 } else { 0 } | if self.terms_url.is_some() { 1u32 << 10 } else { 0 } | if self.subscription_period.is_some() { 1u32 << 11 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.currency.serialize(out);
        self.prices.serialize(out);
        if let Some(v) = &self.max_tip_amount {
            v.serialize(out);
        }
        if let Some(v) = &self.suggested_tip_amounts {
            v.serialize(out);
        }
        if let Some(v) = &self.terms_url {
            v.serialize(out);
        }
        if let Some(v) = &self.subscription_period {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InvoiceConstructor {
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
        let test = flags & (1u32 << 0) != 0;
        let name_requested = flags & (1u32 << 1) != 0;
        let phone_requested = flags & (1u32 << 2) != 0;
        let email_requested = flags & (1u32 << 3) != 0;
        let shipping_address_requested = flags & (1u32 << 4) != 0;
        let flexible = flags & (1u32 << 5) != 0;
        let phone_to_provider = flags & (1u32 << 6) != 0;
        let email_to_provider = flags & (1u32 << 7) != 0;
        let recurring = flags & (1u32 << 9) != 0;
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let prices = <Vec<crate::generated::types::LabeledPrice>>::deserialize_depth(input, depth)?;
        let max_tip_amount = if flags & (1u32 << 8) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let suggested_tip_amounts = if flags & (1u32 << 8) != 0 { Some(<Vec<i64>>::deserialize_depth(input, depth)?) } else { None };
        let terms_url = if flags & (1u32 << 10) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let subscription_period = if flags & (1u32 << 11) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, test, name_requested, phone_requested, email_requested, shipping_address_requested, flexible, phone_to_provider, email_to_provider, recurring, currency, prices, max_tip_amount, suggested_tip_amounts, terms_url, subscription_period })
    }
}
/// `paymentCharge` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PaymentChargeConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `provider_charge_id`.
    pub provider_charge_id: crate::ByteString,
}
impl PaymentChargeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xea02c27e;
}
impl crate::Serialize for PaymentChargeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.provider_charge_id.serialize(out);
    }
}
impl crate::Deserialize for PaymentChargeConstructor {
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
        let provider_charge_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { id, provider_charge_id })
    }
}
/// `postAddress` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PostAddressConstructor {
    /// Field `street_line1`.
    pub street_line1: crate::ByteString,
    /// Field `street_line2`.
    pub street_line2: crate::ByteString,
    /// Field `city`.
    pub city: crate::ByteString,
    /// Field `state`.
    pub state: crate::ByteString,
    /// Field `country_iso2`.
    pub country_iso2: crate::ByteString,
    /// Field `post_code`.
    pub post_code: crate::ByteString,
}
impl PostAddressConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1e8caaeb;
}
impl crate::Serialize for PostAddressConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.street_line1.serialize(out);
        self.street_line2.serialize(out);
        self.city.serialize(out);
        self.state.serialize(out);
        self.country_iso2.serialize(out);
        self.post_code.serialize(out);
    }
}
impl crate::Deserialize for PostAddressConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let street_line1 = <crate::ByteString>::deserialize_depth(input, depth)?;
        let street_line2 = <crate::ByteString>::deserialize_depth(input, depth)?;
        let city = <crate::ByteString>::deserialize_depth(input, depth)?;
        let state = <crate::ByteString>::deserialize_depth(input, depth)?;
        let country_iso2 = <crate::ByteString>::deserialize_depth(input, depth)?;
        let post_code = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { street_line1, street_line2, city, state, country_iso2, post_code })
    }
}
/// `paymentRequestedInfo` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PaymentRequestedInfoConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `name`.
    pub name: Option<crate::ByteString>,
    /// Field `phone`.
    pub phone: Option<crate::ByteString>,
    /// Field `email`.
    pub email: Option<crate::ByteString>,
    /// Field `shipping_address`.
    pub shipping_address: Option<crate::generated::types::PostAddress>,
}
impl PaymentRequestedInfoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x909c3f94;
}
impl crate::Serialize for PaymentRequestedInfoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000f) | if self.name.is_some() { 1u32 << 0 } else { 0 } | if self.phone.is_some() { 1u32 << 1 } else { 0 } | if self.email.is_some() { 1u32 << 2 } else { 0 } | if self.shipping_address.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.name {
            v.serialize(out);
        }
        if let Some(v) = &self.phone {
            v.serialize(out);
        }
        if let Some(v) = &self.email {
            v.serialize(out);
        }
        if let Some(v) = &self.shipping_address {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PaymentRequestedInfoConstructor {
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
        let name = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let phone = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let email = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let shipping_address = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::PostAddress>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, name, phone, email, shipping_address })
    }
}
/// `paymentSavedCredentialsCard` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PaymentSavedCredentialsCardConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `title`.
    pub title: crate::ByteString,
}
impl PaymentSavedCredentialsCardConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcdc27a1f;
}
impl crate::Serialize for PaymentSavedCredentialsCardConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.title.serialize(out);
    }
}
impl crate::Deserialize for PaymentSavedCredentialsCardConstructor {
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
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { id, title })
    }
}
/// `webDocument` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebDocumentConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `size`.
    pub size: i32,
    /// Field `mime_type`.
    pub mime_type: crate::ByteString,
    /// Field `attributes`.
    pub attributes: Vec<crate::generated::types::DocumentAttribute>,
}
impl WebDocumentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1c570ed1;
}
impl crate::Serialize for WebDocumentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.access_hash.serialize(out);
        self.size.serialize(out);
        self.mime_type.serialize(out);
        self.attributes.serialize(out);
    }
}
impl crate::Deserialize for WebDocumentConstructor {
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
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let size = <i32>::deserialize_depth(input, depth)?;
        let mime_type = <crate::ByteString>::deserialize_depth(input, depth)?;
        let attributes = <Vec<crate::generated::types::DocumentAttribute>>::deserialize_depth(input, depth)?;
        Ok(Self { url, access_hash, size, mime_type, attributes })
    }
}
/// `webDocumentNoProxy` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebDocumentNoProxyConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `size`.
    pub size: i32,
    /// Field `mime_type`.
    pub mime_type: crate::ByteString,
    /// Field `attributes`.
    pub attributes: Vec<crate::generated::types::DocumentAttribute>,
}
impl WebDocumentNoProxyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf9c8bcc6;
}
impl crate::Serialize for WebDocumentNoProxyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.size.serialize(out);
        self.mime_type.serialize(out);
        self.attributes.serialize(out);
    }
}
impl crate::Deserialize for WebDocumentNoProxyConstructor {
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
        let size = <i32>::deserialize_depth(input, depth)?;
        let mime_type = <crate::ByteString>::deserialize_depth(input, depth)?;
        let attributes = <Vec<crate::generated::types::DocumentAttribute>>::deserialize_depth(input, depth)?;
        Ok(Self { url, size, mime_type, attributes })
    }
}
/// `inputWebDocument` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputWebDocumentConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `size`.
    pub size: i32,
    /// Field `mime_type`.
    pub mime_type: crate::ByteString,
    /// Field `attributes`.
    pub attributes: Vec<crate::generated::types::DocumentAttribute>,
}
impl InputWebDocumentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9bed434d;
}
impl crate::Serialize for InputWebDocumentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.size.serialize(out);
        self.mime_type.serialize(out);
        self.attributes.serialize(out);
    }
}
impl crate::Deserialize for InputWebDocumentConstructor {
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
        let size = <i32>::deserialize_depth(input, depth)?;
        let mime_type = <crate::ByteString>::deserialize_depth(input, depth)?;
        let attributes = <Vec<crate::generated::types::DocumentAttribute>>::deserialize_depth(input, depth)?;
        Ok(Self { url, size, mime_type, attributes })
    }
}
/// `inputWebFileLocation` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputWebFileLocationConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl InputWebFileLocationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc239d686;
}
impl crate::Serialize for InputWebFileLocationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputWebFileLocationConstructor {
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
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { url, access_hash })
    }
}
/// `inputWebFileGeoPointLocation` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputWebFileGeoPointLocationConstructor {
    /// Field `geo_point`.
    pub geo_point: crate::generated::types::InputGeoPoint,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `w`.
    pub w: i32,
    /// Field `h`.
    pub h: i32,
    /// Field `zoom`.
    pub zoom: i32,
    /// Field `scale`.
    pub scale: i32,
}
impl InputWebFileGeoPointLocationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9f2221c9;
}
impl crate::Serialize for InputWebFileGeoPointLocationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.geo_point.serialize(out);
        self.access_hash.serialize(out);
        self.w.serialize(out);
        self.h.serialize(out);
        self.zoom.serialize(out);
        self.scale.serialize(out);
    }
}
impl crate::Deserialize for InputWebFileGeoPointLocationConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let geo_point = <crate::generated::types::InputGeoPoint>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let w = <i32>::deserialize_depth(input, depth)?;
        let h = <i32>::deserialize_depth(input, depth)?;
        let zoom = <i32>::deserialize_depth(input, depth)?;
        let scale = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { geo_point, access_hash, w, h, zoom, scale })
    }
}
/// `inputWebFileAudioAlbumThumbLocation` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputWebFileAudioAlbumThumbLocationConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `small`.
    pub small: bool,
    /// Field `document`.
    pub document: Option<crate::generated::types::InputDocument>,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `performer`.
    pub performer: Option<crate::ByteString>,
}
impl InputWebFileAudioAlbumThumbLocationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf46fe924;
}
impl crate::Serialize for InputWebFileAudioAlbumThumbLocationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000007) | if self.small { 1u32 << 2 } else { 0 } | if self.document.is_some() { 1u32 << 0 } else { 0 } | if self.title.is_some() { 1u32 << 1 } else { 0 } | if self.performer.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.document {
            v.serialize(out);
        }
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.performer {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputWebFileAudioAlbumThumbLocationConstructor {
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
        let small = flags & (1u32 << 2) != 0;
        let document = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputDocument>::deserialize_depth(input, depth)?) } else { None };
        let title = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let performer = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, small, document, title, performer })
    }
}
/// `inputPaymentCredentialsSaved` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPaymentCredentialsSavedConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `tmp_password`.
    pub tmp_password: crate::Bytes,
}
impl InputPaymentCredentialsSavedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc10eb2cf;
}
impl crate::Serialize for InputPaymentCredentialsSavedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.tmp_password.serialize(out);
    }
}
impl crate::Deserialize for InputPaymentCredentialsSavedConstructor {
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
        let tmp_password = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { id, tmp_password })
    }
}
/// `inputPaymentCredentials` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPaymentCredentialsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `save`.
    pub save: bool,
    /// Field `data`.
    pub data: crate::generated::types::DataJSON,
}
impl InputPaymentCredentialsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3417d728;
}
impl crate::Serialize for InputPaymentCredentialsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.save { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.data.serialize(out);
    }
}
impl crate::Deserialize for InputPaymentCredentialsConstructor {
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
        let save = flags & (1u32 << 0) != 0;
        let data = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        Ok(Self { flags, save, data })
    }
}
/// `inputPaymentCredentialsApplePay` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPaymentCredentialsApplePayConstructor {
    /// Field `payment_data`.
    pub payment_data: crate::generated::types::DataJSON,
}
impl InputPaymentCredentialsApplePayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0aa1c39f;
}
impl crate::Serialize for InputPaymentCredentialsApplePayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.payment_data.serialize(out);
    }
}
impl crate::Deserialize for InputPaymentCredentialsApplePayConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let payment_data = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        Ok(Self { payment_data })
    }
}
/// `inputPaymentCredentialsGooglePay` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPaymentCredentialsGooglePayConstructor {
    /// Field `payment_token`.
    pub payment_token: crate::generated::types::DataJSON,
}
impl InputPaymentCredentialsGooglePayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8ac32801;
}
impl crate::Serialize for InputPaymentCredentialsGooglePayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.payment_token.serialize(out);
    }
}
impl crate::Deserialize for InputPaymentCredentialsGooglePayConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let payment_token = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        Ok(Self { payment_token })
    }
}
/// `shippingOption` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ShippingOptionConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `prices`.
    pub prices: Vec<crate::generated::types::LabeledPrice>,
}
impl ShippingOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb6213cdf;
}
impl crate::Serialize for ShippingOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.title.serialize(out);
        self.prices.serialize(out);
    }
}
impl crate::Deserialize for ShippingOptionConstructor {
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
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let prices = <Vec<crate::generated::types::LabeledPrice>>::deserialize_depth(input, depth)?;
        Ok(Self { id, title, prices })
    }
}
/// `inputStickerSetItem` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStickerSetItemConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `document`.
    pub document: crate::generated::types::InputDocument,
    /// Field `emoji`.
    pub emoji: crate::ByteString,
    /// Field `mask_coords`.
    pub mask_coords: Option<crate::generated::types::MaskCoords>,
    /// Field `keywords`.
    pub keywords: Option<crate::ByteString>,
}
impl InputStickerSetItemConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x32da9e9c;
}
impl crate::Serialize for InputStickerSetItemConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.mask_coords.is_some() { 1u32 << 0 } else { 0 } | if self.keywords.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.document.serialize(out);
        self.emoji.serialize(out);
        if let Some(v) = &self.mask_coords {
            v.serialize(out);
        }
        if let Some(v) = &self.keywords {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputStickerSetItemConstructor {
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
        let document = <crate::generated::types::InputDocument>::deserialize_depth(input, depth)?;
        let emoji = <crate::ByteString>::deserialize_depth(input, depth)?;
        let mask_coords = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::MaskCoords>::deserialize_depth(input, depth)?) } else { None };
        let keywords = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, document, emoji, mask_coords, keywords })
    }
}
/// `inputPhoneCall` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPhoneCallConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl InputPhoneCallConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1e36fded;
}
impl crate::Serialize for InputPhoneCallConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputPhoneCallConstructor {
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
/// `phoneCallEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallEmptyConstructor {
    /// Field `id`.
    pub id: i64,
}
impl PhoneCallEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5366c915;
}
impl crate::Serialize for PhoneCallEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
    }
}
impl crate::Deserialize for PhoneCallEmptyConstructor {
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
/// `phoneCallWaiting` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallWaitingConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `video`.
    pub video: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `admin_id`.
    pub admin_id: i64,
    /// Field `participant_id`.
    pub participant_id: i64,
    /// Field `protocol`.
    pub protocol: crate::generated::types::PhoneCallProtocol,
    /// Field `receive_date`.
    pub receive_date: Option<i32>,
}
impl PhoneCallWaitingConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc5226f17;
}
impl crate::Serialize for PhoneCallWaitingConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000041) | if self.video { 1u32 << 6 } else { 0 } | if self.receive_date.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.date.serialize(out);
        self.admin_id.serialize(out);
        self.participant_id.serialize(out);
        self.protocol.serialize(out);
        if let Some(v) = &self.receive_date {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PhoneCallWaitingConstructor {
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
        let video = flags & (1u32 << 6) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let participant_id = <i64>::deserialize_depth(input, depth)?;
        let protocol = <crate::generated::types::PhoneCallProtocol>::deserialize_depth(input, depth)?;
        let receive_date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, video, id, access_hash, date, admin_id, participant_id, protocol, receive_date })
    }
}
/// `phoneCallRequested` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallRequestedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `video`.
    pub video: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `admin_id`.
    pub admin_id: i64,
    /// Field `participant_id`.
    pub participant_id: i64,
    /// Field `g_a_hash`.
    pub g_a_hash: crate::Bytes,
    /// Field `protocol`.
    pub protocol: crate::generated::types::PhoneCallProtocol,
}
impl PhoneCallRequestedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x14b0ed0c;
}
impl crate::Serialize for PhoneCallRequestedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000040) | if self.video { 1u32 << 6 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.date.serialize(out);
        self.admin_id.serialize(out);
        self.participant_id.serialize(out);
        self.g_a_hash.serialize(out);
        self.protocol.serialize(out);
    }
}
impl crate::Deserialize for PhoneCallRequestedConstructor {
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
        let video = flags & (1u32 << 6) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let participant_id = <i64>::deserialize_depth(input, depth)?;
        let g_a_hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let protocol = <crate::generated::types::PhoneCallProtocol>::deserialize_depth(input, depth)?;
        Ok(Self { flags, video, id, access_hash, date, admin_id, participant_id, g_a_hash, protocol })
    }
}
/// `phoneCallAccepted` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallAcceptedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `video`.
    pub video: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `admin_id`.
    pub admin_id: i64,
    /// Field `participant_id`.
    pub participant_id: i64,
    /// Field `g_b`.
    pub g_b: crate::Bytes,
    /// Field `protocol`.
    pub protocol: crate::generated::types::PhoneCallProtocol,
}
impl PhoneCallAcceptedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3660c311;
}
impl crate::Serialize for PhoneCallAcceptedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000040) | if self.video { 1u32 << 6 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.date.serialize(out);
        self.admin_id.serialize(out);
        self.participant_id.serialize(out);
        self.g_b.serialize(out);
        self.protocol.serialize(out);
    }
}
impl crate::Deserialize for PhoneCallAcceptedConstructor {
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
        let video = flags & (1u32 << 6) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let participant_id = <i64>::deserialize_depth(input, depth)?;
        let g_b = <crate::Bytes>::deserialize_depth(input, depth)?;
        let protocol = <crate::generated::types::PhoneCallProtocol>::deserialize_depth(input, depth)?;
        Ok(Self { flags, video, id, access_hash, date, admin_id, participant_id, g_b, protocol })
    }
}
/// `phoneCall` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `p2p_allowed`.
    pub p2p_allowed: bool,
    /// Field `video`.
    pub video: bool,
    /// Field `conference_supported`.
    pub conference_supported: bool,
    /// Field `id`.
    pub id: i64,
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
    /// Field `protocol`.
    pub protocol: crate::generated::types::PhoneCallProtocol,
    /// Field `connections`.
    pub connections: Vec<crate::generated::types::PhoneConnection>,
    /// Field `start_date`.
    pub start_date: i32,
    /// Field `custom_parameters`.
    pub custom_parameters: Option<crate::generated::types::DataJSON>,
}
impl PhoneCallConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x30535af5;
}
impl crate::Serialize for PhoneCallConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x000001e0) | if self.p2p_allowed { 1u32 << 5 } else { 0 } | if self.video { 1u32 << 6 } else { 0 } | if self.conference_supported { 1u32 << 8 } else { 0 } | if self.custom_parameters.is_some() { 1u32 << 7 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.date.serialize(out);
        self.admin_id.serialize(out);
        self.participant_id.serialize(out);
        self.g_a_or_b.serialize(out);
        self.key_fingerprint.serialize(out);
        self.protocol.serialize(out);
        self.connections.serialize(out);
        self.start_date.serialize(out);
        if let Some(v) = &self.custom_parameters {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PhoneCallConstructor {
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
        let p2p_allowed = flags & (1u32 << 5) != 0;
        let video = flags & (1u32 << 6) != 0;
        let conference_supported = flags & (1u32 << 8) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let participant_id = <i64>::deserialize_depth(input, depth)?;
        let g_a_or_b = <crate::Bytes>::deserialize_depth(input, depth)?;
        let key_fingerprint = <i64>::deserialize_depth(input, depth)?;
        let protocol = <crate::generated::types::PhoneCallProtocol>::deserialize_depth(input, depth)?;
        let connections = <Vec<crate::generated::types::PhoneConnection>>::deserialize_depth(input, depth)?;
        let start_date = <i32>::deserialize_depth(input, depth)?;
        let custom_parameters = if flags & (1u32 << 7) != 0 { Some(<crate::generated::types::DataJSON>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, p2p_allowed, video, conference_supported, id, access_hash, date, admin_id, participant_id, g_a_or_b, key_fingerprint, protocol, connections, start_date, custom_parameters })
    }
}
/// `phoneCallDiscarded` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallDiscardedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `need_rating`.
    pub need_rating: bool,
    /// Field `need_debug`.
    pub need_debug: bool,
    /// Field `video`.
    pub video: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `reason`.
    pub reason: Option<crate::generated::types::PhoneCallDiscardReason>,
    /// Field `duration`.
    pub duration: Option<i32>,
}
impl PhoneCallDiscardedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x50ca4de1;
}
impl crate::Serialize for PhoneCallDiscardedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000004f) | if self.need_rating { 1u32 << 2 } else { 0 } | if self.need_debug { 1u32 << 3 } else { 0 } | if self.video { 1u32 << 6 } else { 0 } | if self.reason.is_some() { 1u32 << 0 } else { 0 } | if self.duration.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        if let Some(v) = &self.reason {
            v.serialize(out);
        }
        if let Some(v) = &self.duration {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PhoneCallDiscardedConstructor {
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
        let need_rating = flags & (1u32 << 2) != 0;
        let need_debug = flags & (1u32 << 3) != 0;
        let video = flags & (1u32 << 6) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let reason = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::PhoneCallDiscardReason>::deserialize_depth(input, depth)?) } else { None };
        let duration = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, need_rating, need_debug, video, id, reason, duration })
    }
}
/// `phoneConnection` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneConnectionConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `tcp`.
    pub tcp: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `ip`.
    pub ip: crate::ByteString,
    /// Field `ipv6`.
    pub ipv6: crate::ByteString,
    /// Field `port`.
    pub port: i32,
    /// Field `peer_tag`.
    pub peer_tag: crate::Bytes,
}
impl PhoneConnectionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9cc123c7;
}
impl crate::Serialize for PhoneConnectionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.tcp { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.ip.serialize(out);
        self.ipv6.serialize(out);
        self.port.serialize(out);
        self.peer_tag.serialize(out);
    }
}
impl crate::Deserialize for PhoneConnectionConstructor {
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
        let tcp = flags & (1u32 << 0) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let ip = <crate::ByteString>::deserialize_depth(input, depth)?;
        let ipv6 = <crate::ByteString>::deserialize_depth(input, depth)?;
        let port = <i32>::deserialize_depth(input, depth)?;
        let peer_tag = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { flags, tcp, id, ip, ipv6, port, peer_tag })
    }
}
/// `phoneConnectionWebrtc` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneConnectionWebrtcConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `turn`.
    pub turn: bool,
    /// Field `stun`.
    pub stun: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `ip`.
    pub ip: crate::ByteString,
    /// Field `ipv6`.
    pub ipv6: crate::ByteString,
    /// Field `port`.
    pub port: i32,
    /// Field `username`.
    pub username: crate::ByteString,
    /// Field `password`.
    pub password: crate::ByteString,
}
impl PhoneConnectionWebrtcConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x635fe375;
}
impl crate::Serialize for PhoneConnectionWebrtcConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.turn { 1u32 << 0 } else { 0 } | if self.stun { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.ip.serialize(out);
        self.ipv6.serialize(out);
        self.port.serialize(out);
        self.username.serialize(out);
        self.password.serialize(out);
    }
}
impl crate::Deserialize for PhoneConnectionWebrtcConstructor {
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
        let turn = flags & (1u32 << 0) != 0;
        let stun = flags & (1u32 << 1) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let ip = <crate::ByteString>::deserialize_depth(input, depth)?;
        let ipv6 = <crate::ByteString>::deserialize_depth(input, depth)?;
        let port = <i32>::deserialize_depth(input, depth)?;
        let username = <crate::ByteString>::deserialize_depth(input, depth)?;
        let password = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, turn, stun, id, ip, ipv6, port, username, password })
    }
}
/// `phoneCallProtocol` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneCallProtocolConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `udp_p2p`.
    pub udp_p2p: bool,
    /// Field `udp_reflector`.
    pub udp_reflector: bool,
    /// Field `min_layer`.
    pub min_layer: i32,
    /// Field `max_layer`.
    pub max_layer: i32,
    /// Field `library_versions`.
    pub library_versions: Vec<crate::ByteString>,
}
impl PhoneCallProtocolConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfc878fc8;
}
impl crate::Serialize for PhoneCallProtocolConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.udp_p2p { 1u32 << 0 } else { 0 } | if self.udp_reflector { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.min_layer.serialize(out);
        self.max_layer.serialize(out);
        self.library_versions.serialize(out);
    }
}
impl crate::Deserialize for PhoneCallProtocolConstructor {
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
        let udp_p2p = flags & (1u32 << 0) != 0;
        let udp_reflector = flags & (1u32 << 1) != 0;
        let min_layer = <i32>::deserialize_depth(input, depth)?;
        let max_layer = <i32>::deserialize_depth(input, depth)?;
        let library_versions = <Vec<crate::ByteString>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, udp_p2p, udp_reflector, min_layer, max_layer, library_versions })
    }
}
/// `cdnPublicKey` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct CdnPublicKeyConstructor {
    /// Field `dc_id`.
    pub dc_id: i32,
    /// Field `public_key`.
    pub public_key: crate::ByteString,
}
impl CdnPublicKeyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc982eaba;
}
impl crate::Serialize for CdnPublicKeyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.dc_id.serialize(out);
        self.public_key.serialize(out);
    }
}
impl crate::Deserialize for CdnPublicKeyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let dc_id = <i32>::deserialize_depth(input, depth)?;
        let public_key = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { dc_id, public_key })
    }
}
/// `cdnConfig` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct CdnConfigConstructor {
    /// Field `public_keys`.
    pub public_keys: Vec<crate::generated::types::CdnPublicKey>,
}
impl CdnConfigConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5725e40a;
}
impl crate::Serialize for CdnConfigConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.public_keys.serialize(out);
    }
}
impl crate::Deserialize for CdnConfigConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let public_keys = <Vec<crate::generated::types::CdnPublicKey>>::deserialize_depth(input, depth)?;
        Ok(Self { public_keys })
    }
}
/// `langPackString` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct LangPackStringConstructor {
    /// Field `key`.
    pub key: crate::ByteString,
    /// Field `value`.
    pub value: crate::ByteString,
}
impl LangPackStringConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcad181f6;
}
impl crate::Serialize for LangPackStringConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.key.serialize(out);
        self.value.serialize(out);
    }
}
impl crate::Deserialize for LangPackStringConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let key = <crate::ByteString>::deserialize_depth(input, depth)?;
        let value = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { key, value })
    }
}
/// `langPackStringPluralized` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct LangPackStringPluralizedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `key`.
    pub key: crate::ByteString,
    /// Field `zero_value`.
    pub zero_value: Option<crate::ByteString>,
    /// Field `one_value`.
    pub one_value: Option<crate::ByteString>,
    /// Field `two_value`.
    pub two_value: Option<crate::ByteString>,
    /// Field `few_value`.
    pub few_value: Option<crate::ByteString>,
    /// Field `many_value`.
    pub many_value: Option<crate::ByteString>,
    /// Field `other_value`.
    pub other_value: crate::ByteString,
}
impl LangPackStringPluralizedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6c47ac9f;
}
impl crate::Serialize for LangPackStringPluralizedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000001f) | if self.zero_value.is_some() { 1u32 << 0 } else { 0 } | if self.one_value.is_some() { 1u32 << 1 } else { 0 } | if self.two_value.is_some() { 1u32 << 2 } else { 0 } | if self.few_value.is_some() { 1u32 << 3 } else { 0 } | if self.many_value.is_some() { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.key.serialize(out);
        if let Some(v) = &self.zero_value {
            v.serialize(out);
        }
        if let Some(v) = &self.one_value {
            v.serialize(out);
        }
        if let Some(v) = &self.two_value {
            v.serialize(out);
        }
        if let Some(v) = &self.few_value {
            v.serialize(out);
        }
        if let Some(v) = &self.many_value {
            v.serialize(out);
        }
        self.other_value.serialize(out);
    }
}
impl crate::Deserialize for LangPackStringPluralizedConstructor {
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
        let key = <crate::ByteString>::deserialize_depth(input, depth)?;
        let zero_value = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let one_value = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let two_value = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let few_value = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let many_value = if flags & (1u32 << 4) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let other_value = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, key, zero_value, one_value, two_value, few_value, many_value, other_value })
    }
}
/// `langPackStringDeleted` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct LangPackStringDeletedConstructor {
    /// Field `key`.
    pub key: crate::ByteString,
}
impl LangPackStringDeletedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2979eeb2;
}
impl crate::Serialize for LangPackStringDeletedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.key.serialize(out);
    }
}
impl crate::Deserialize for LangPackStringDeletedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let key = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { key })
    }
}
/// `langPackDifference` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct LangPackDifferenceConstructor {
    /// Field `lang_code`.
    pub lang_code: crate::ByteString,
    /// Field `from_version`.
    pub from_version: i32,
    /// Field `version`.
    pub version: i32,
    /// Field `strings`.
    pub strings: Vec<crate::generated::types::LangPackString>,
}
impl LangPackDifferenceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf385c1f6;
}
impl crate::Serialize for LangPackDifferenceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.lang_code.serialize(out);
        self.from_version.serialize(out);
        self.version.serialize(out);
        self.strings.serialize(out);
    }
}
impl crate::Deserialize for LangPackDifferenceConstructor {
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
        let from_version = <i32>::deserialize_depth(input, depth)?;
        let version = <i32>::deserialize_depth(input, depth)?;
        let strings = <Vec<crate::generated::types::LangPackString>>::deserialize_depth(input, depth)?;
        Ok(Self { lang_code, from_version, version, strings })
    }
}
/// `langPackLanguage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct LangPackLanguageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `official`.
    pub official: bool,
    /// Field `rtl`.
    pub rtl: bool,
    /// Field `beta`.
    pub beta: bool,
    /// Field `name`.
    pub name: crate::ByteString,
    /// Field `native_name`.
    pub native_name: crate::ByteString,
    /// Field `lang_code`.
    pub lang_code: crate::ByteString,
    /// Field `base_lang_code`.
    pub base_lang_code: Option<crate::ByteString>,
    /// Field `plural_code`.
    pub plural_code: crate::ByteString,
    /// Field `strings_count`.
    pub strings_count: i32,
    /// Field `translated_count`.
    pub translated_count: i32,
    /// Field `translations_url`.
    pub translations_url: crate::ByteString,
}
impl LangPackLanguageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xeeca5ce3;
}
impl crate::Serialize for LangPackLanguageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000000f) | if self.official { 1u32 << 0 } else { 0 } | if self.rtl { 1u32 << 2 } else { 0 } | if self.beta { 1u32 << 3 } else { 0 } | if self.base_lang_code.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.name.serialize(out);
        self.native_name.serialize(out);
        self.lang_code.serialize(out);
        if let Some(v) = &self.base_lang_code {
            v.serialize(out);
        }
        self.plural_code.serialize(out);
        self.strings_count.serialize(out);
        self.translated_count.serialize(out);
        self.translations_url.serialize(out);
    }
}
impl crate::Deserialize for LangPackLanguageConstructor {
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
        let official = flags & (1u32 << 0) != 0;
        let rtl = flags & (1u32 << 2) != 0;
        let beta = flags & (1u32 << 3) != 0;
        let name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let native_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let lang_code = <crate::ByteString>::deserialize_depth(input, depth)?;
        let base_lang_code = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let plural_code = <crate::ByteString>::deserialize_depth(input, depth)?;
        let strings_count = <i32>::deserialize_depth(input, depth)?;
        let translated_count = <i32>::deserialize_depth(input, depth)?;
        let translations_url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, official, rtl, beta, name, native_name, lang_code, base_lang_code, plural_code, strings_count, translated_count, translations_url })
    }
}
/// `channelAdminLogEventActionChangeTitle` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeTitleConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::ByteString,
    /// Field `new_value`.
    pub new_value: crate::ByteString,
}
impl ChannelAdminLogEventActionChangeTitleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe6dfb825;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeTitleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeTitleConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <crate::ByteString>::deserialize_depth(input, depth)?;
        let new_value = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionChangeAbout` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeAboutConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::ByteString,
    /// Field `new_value`.
    pub new_value: crate::ByteString,
}
impl ChannelAdminLogEventActionChangeAboutConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x55188a2e;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeAboutConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeAboutConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <crate::ByteString>::deserialize_depth(input, depth)?;
        let new_value = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionChangeUsername` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeUsernameConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::ByteString,
    /// Field `new_value`.
    pub new_value: crate::ByteString,
}
impl ChannelAdminLogEventActionChangeUsernameConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6a4afc38;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeUsernameConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeUsernameConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <crate::ByteString>::deserialize_depth(input, depth)?;
        let new_value = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionChangePhoto` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangePhotoConstructor {
    /// Field `prev_photo`.
    pub prev_photo: crate::generated::types::Photo,
    /// Field `new_photo`.
    pub new_photo: crate::generated::types::Photo,
}
impl ChannelAdminLogEventActionChangePhotoConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x434bd2af;
}
impl crate::Serialize for ChannelAdminLogEventActionChangePhotoConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_photo.serialize(out);
        self.new_photo.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangePhotoConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_photo = <crate::generated::types::Photo>::deserialize_depth(input, depth)?;
        let new_photo = <crate::generated::types::Photo>::deserialize_depth(input, depth)?;
        Ok(Self { prev_photo, new_photo })
    }
}
/// `channelAdminLogEventActionToggleInvites` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleInvitesConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl ChannelAdminLogEventActionToggleInvitesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1b7907ae;
}
impl crate::Serialize for ChannelAdminLogEventActionToggleInvitesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionToggleInvitesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let new_value = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { new_value })
    }
}
/// `channelAdminLogEventActionToggleSignatures` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleSignaturesConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl ChannelAdminLogEventActionToggleSignaturesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x26ae0971;
}
impl crate::Serialize for ChannelAdminLogEventActionToggleSignaturesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionToggleSignaturesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let new_value = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { new_value })
    }
}
/// `channelAdminLogEventActionUpdatePinned` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionUpdatePinnedConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl ChannelAdminLogEventActionUpdatePinnedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe9e82c18;
}
impl crate::Serialize for ChannelAdminLogEventActionUpdatePinnedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionUpdatePinnedConstructor {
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
/// `channelAdminLogEventActionEditMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionEditMessageConstructor {
    /// Field `prev_message`.
    pub prev_message: crate::generated::types::Message,
    /// Field `new_message`.
    pub new_message: crate::generated::types::Message,
}
impl ChannelAdminLogEventActionEditMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x709b2405;
}
impl crate::Serialize for ChannelAdminLogEventActionEditMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_message.serialize(out);
        self.new_message.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionEditMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        let new_message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        Ok(Self { prev_message, new_message })
    }
}
/// `channelAdminLogEventActionDeleteMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionDeleteMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl ChannelAdminLogEventActionDeleteMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x42e047bb;
}
impl crate::Serialize for ChannelAdminLogEventActionDeleteMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionDeleteMessageConstructor {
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
/// `channelAdminLogEventActionParticipantJoin` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantJoinConstructor {
}
impl ChannelAdminLogEventActionParticipantJoinConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x183040d3;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantJoinConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantJoinConstructor {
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
/// `channelAdminLogEventActionParticipantLeave` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantLeaveConstructor {
}
impl ChannelAdminLogEventActionParticipantLeaveConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf89777f2;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantLeaveConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantLeaveConstructor {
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
/// `channelAdminLogEventActionParticipantInvite` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantInviteConstructor {
    /// Field `participant`.
    pub participant: crate::generated::types::ChannelParticipant,
}
impl ChannelAdminLogEventActionParticipantInviteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe31c34d8;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantInviteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.participant.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantInviteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let participant = <crate::generated::types::ChannelParticipant>::deserialize_depth(input, depth)?;
        Ok(Self { participant })
    }
}
/// `channelAdminLogEventActionParticipantToggleBan` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantToggleBanConstructor {
    /// Field `prev_participant`.
    pub prev_participant: crate::generated::types::ChannelParticipant,
    /// Field `new_participant`.
    pub new_participant: crate::generated::types::ChannelParticipant,
}
impl ChannelAdminLogEventActionParticipantToggleBanConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe6d83d7e;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantToggleBanConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_participant.serialize(out);
        self.new_participant.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantToggleBanConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_participant = <crate::generated::types::ChannelParticipant>::deserialize_depth(input, depth)?;
        let new_participant = <crate::generated::types::ChannelParticipant>::deserialize_depth(input, depth)?;
        Ok(Self { prev_participant, new_participant })
    }
}
/// `channelAdminLogEventActionParticipantToggleAdmin` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantToggleAdminConstructor {
    /// Field `prev_participant`.
    pub prev_participant: crate::generated::types::ChannelParticipant,
    /// Field `new_participant`.
    pub new_participant: crate::generated::types::ChannelParticipant,
}
impl ChannelAdminLogEventActionParticipantToggleAdminConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd5676710;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantToggleAdminConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_participant.serialize(out);
        self.new_participant.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantToggleAdminConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_participant = <crate::generated::types::ChannelParticipant>::deserialize_depth(input, depth)?;
        let new_participant = <crate::generated::types::ChannelParticipant>::deserialize_depth(input, depth)?;
        Ok(Self { prev_participant, new_participant })
    }
}
/// `channelAdminLogEventActionChangeStickerSet` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeStickerSetConstructor {
    /// Field `prev_stickerset`.
    pub prev_stickerset: crate::generated::types::InputStickerSet,
    /// Field `new_stickerset`.
    pub new_stickerset: crate::generated::types::InputStickerSet,
}
impl ChannelAdminLogEventActionChangeStickerSetConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb1c3caa7;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeStickerSetConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_stickerset.serialize(out);
        self.new_stickerset.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeStickerSetConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_stickerset = <crate::generated::types::InputStickerSet>::deserialize_depth(input, depth)?;
        let new_stickerset = <crate::generated::types::InputStickerSet>::deserialize_depth(input, depth)?;
        Ok(Self { prev_stickerset, new_stickerset })
    }
}
/// `channelAdminLogEventActionTogglePreHistoryHidden` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionTogglePreHistoryHiddenConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl ChannelAdminLogEventActionTogglePreHistoryHiddenConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5f5c95f1;
}
impl crate::Serialize for ChannelAdminLogEventActionTogglePreHistoryHiddenConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionTogglePreHistoryHiddenConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let new_value = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { new_value })
    }
}
/// `channelAdminLogEventActionDefaultBannedRights` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionDefaultBannedRightsConstructor {
    /// Field `prev_banned_rights`.
    pub prev_banned_rights: crate::generated::types::ChatBannedRights,
    /// Field `new_banned_rights`.
    pub new_banned_rights: crate::generated::types::ChatBannedRights,
}
impl ChannelAdminLogEventActionDefaultBannedRightsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2df5fc0a;
}
impl crate::Serialize for ChannelAdminLogEventActionDefaultBannedRightsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_banned_rights.serialize(out);
        self.new_banned_rights.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionDefaultBannedRightsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_banned_rights = <crate::generated::types::ChatBannedRights>::deserialize_depth(input, depth)?;
        let new_banned_rights = <crate::generated::types::ChatBannedRights>::deserialize_depth(input, depth)?;
        Ok(Self { prev_banned_rights, new_banned_rights })
    }
}
/// `channelAdminLogEventActionStopPoll` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionStopPollConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl ChannelAdminLogEventActionStopPollConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8f079643;
}
impl crate::Serialize for ChannelAdminLogEventActionStopPollConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionStopPollConstructor {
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
/// `channelAdminLogEventActionChangeLinkedChat` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeLinkedChatConstructor {
    /// Field `prev_value`.
    pub prev_value: i64,
    /// Field `new_value`.
    pub new_value: i64,
}
impl ChannelAdminLogEventActionChangeLinkedChatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x050c7ac8;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeLinkedChatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeLinkedChatConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <i64>::deserialize_depth(input, depth)?;
        let new_value = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionChangeLocation` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeLocationConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::ChannelLocation,
    /// Field `new_value`.
    pub new_value: crate::generated::types::ChannelLocation,
}
impl ChannelAdminLogEventActionChangeLocationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0e6b76ae;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeLocationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeLocationConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <crate::generated::types::ChannelLocation>::deserialize_depth(input, depth)?;
        let new_value = <crate::generated::types::ChannelLocation>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionToggleSlowMode` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleSlowModeConstructor {
    /// Field `prev_value`.
    pub prev_value: i32,
    /// Field `new_value`.
    pub new_value: i32,
}
impl ChannelAdminLogEventActionToggleSlowModeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x53909779;
}
impl crate::Serialize for ChannelAdminLogEventActionToggleSlowModeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionToggleSlowModeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <i32>::deserialize_depth(input, depth)?;
        let new_value = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionStartGroupCall` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionStartGroupCallConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
}
impl ChannelAdminLogEventActionStartGroupCallConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x23209745;
}
impl crate::Serialize for ChannelAdminLogEventActionStartGroupCallConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.call.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionStartGroupCallConstructor {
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
        Ok(Self { call })
    }
}
/// `channelAdminLogEventActionDiscardGroupCall` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionDiscardGroupCallConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
}
impl ChannelAdminLogEventActionDiscardGroupCallConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdb9f9140;
}
impl crate::Serialize for ChannelAdminLogEventActionDiscardGroupCallConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.call.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionDiscardGroupCallConstructor {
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
        Ok(Self { call })
    }
}
/// `channelAdminLogEventActionParticipantMute` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantMuteConstructor {
    /// Field `participant`.
    pub participant: crate::generated::types::GroupCallParticipant,
}
impl ChannelAdminLogEventActionParticipantMuteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf92424d2;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantMuteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.participant.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantMuteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let participant = <crate::generated::types::GroupCallParticipant>::deserialize_depth(input, depth)?;
        Ok(Self { participant })
    }
}
/// `channelAdminLogEventActionParticipantUnmute` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantUnmuteConstructor {
    /// Field `participant`.
    pub participant: crate::generated::types::GroupCallParticipant,
}
impl ChannelAdminLogEventActionParticipantUnmuteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe64429c0;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantUnmuteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.participant.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantUnmuteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let participant = <crate::generated::types::GroupCallParticipant>::deserialize_depth(input, depth)?;
        Ok(Self { participant })
    }
}
/// `channelAdminLogEventActionToggleGroupCallSetting` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleGroupCallSettingConstructor {
    /// Field `join_muted`.
    pub join_muted: crate::generated::types::Bool,
}
impl ChannelAdminLogEventActionToggleGroupCallSettingConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x56d6a247;
}
impl crate::Serialize for ChannelAdminLogEventActionToggleGroupCallSettingConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.join_muted.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionToggleGroupCallSettingConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let join_muted = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { join_muted })
    }
}
/// `channelAdminLogEventActionParticipantJoinByInvite` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantJoinByInviteConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `via_chatlist`.
    pub via_chatlist: bool,
    /// Field `invite`.
    pub invite: crate::generated::types::ExportedChatInvite,
}
impl ChannelAdminLogEventActionParticipantJoinByInviteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfe9fc158;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantJoinByInviteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.via_chatlist { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.invite.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantJoinByInviteConstructor {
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
        let via_chatlist = flags & (1u32 << 0) != 0;
        let invite = <crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?;
        Ok(Self { flags, via_chatlist, invite })
    }
}
/// `channelAdminLogEventActionExportedInviteDelete` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionExportedInviteDeleteConstructor {
    /// Field `invite`.
    pub invite: crate::generated::types::ExportedChatInvite,
}
impl ChannelAdminLogEventActionExportedInviteDeleteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5a50fca4;
}
impl crate::Serialize for ChannelAdminLogEventActionExportedInviteDeleteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.invite.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionExportedInviteDeleteConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let invite = <crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?;
        Ok(Self { invite })
    }
}
/// `channelAdminLogEventActionExportedInviteRevoke` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionExportedInviteRevokeConstructor {
    /// Field `invite`.
    pub invite: crate::generated::types::ExportedChatInvite,
}
impl ChannelAdminLogEventActionExportedInviteRevokeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x410a134e;
}
impl crate::Serialize for ChannelAdminLogEventActionExportedInviteRevokeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.invite.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionExportedInviteRevokeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let invite = <crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?;
        Ok(Self { invite })
    }
}
/// `channelAdminLogEventActionExportedInviteEdit` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionExportedInviteEditConstructor {
    /// Field `prev_invite`.
    pub prev_invite: crate::generated::types::ExportedChatInvite,
    /// Field `new_invite`.
    pub new_invite: crate::generated::types::ExportedChatInvite,
}
impl ChannelAdminLogEventActionExportedInviteEditConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe90ebb59;
}
impl crate::Serialize for ChannelAdminLogEventActionExportedInviteEditConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_invite.serialize(out);
        self.new_invite.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionExportedInviteEditConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_invite = <crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?;
        let new_invite = <crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?;
        Ok(Self { prev_invite, new_invite })
    }
}
/// `channelAdminLogEventActionParticipantVolume` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantVolumeConstructor {
    /// Field `participant`.
    pub participant: crate::generated::types::GroupCallParticipant,
}
impl ChannelAdminLogEventActionParticipantVolumeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3e7f6847;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantVolumeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.participant.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantVolumeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let participant = <crate::generated::types::GroupCallParticipant>::deserialize_depth(input, depth)?;
        Ok(Self { participant })
    }
}
/// `channelAdminLogEventActionChangeHistoryTTL` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeHistoryTTLConstructor {
    /// Field `prev_value`.
    pub prev_value: i32,
    /// Field `new_value`.
    pub new_value: i32,
}
impl ChannelAdminLogEventActionChangeHistoryTTLConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6e941a38;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeHistoryTTLConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeHistoryTTLConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <i32>::deserialize_depth(input, depth)?;
        let new_value = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionParticipantJoinByRequest` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantJoinByRequestConstructor {
    /// Field `invite`.
    pub invite: crate::generated::types::ExportedChatInvite,
    /// Field `approved_by`.
    pub approved_by: i64,
}
impl ChannelAdminLogEventActionParticipantJoinByRequestConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xafb6144a;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantJoinByRequestConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.invite.serialize(out);
        self.approved_by.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantJoinByRequestConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let invite = <crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?;
        let approved_by = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { invite, approved_by })
    }
}
/// `channelAdminLogEventActionToggleNoForwards` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleNoForwardsConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl ChannelAdminLogEventActionToggleNoForwardsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcb2ac766;
}
impl crate::Serialize for ChannelAdminLogEventActionToggleNoForwardsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionToggleNoForwardsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let new_value = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { new_value })
    }
}
/// `channelAdminLogEventActionSendMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionSendMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl ChannelAdminLogEventActionSendMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x278f2868;
}
impl crate::Serialize for ChannelAdminLogEventActionSendMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.message.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionSendMessageConstructor {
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
/// `channelAdminLogEventActionChangeAvailableReactions` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeAvailableReactionsConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::ChatReactions,
    /// Field `new_value`.
    pub new_value: crate::generated::types::ChatReactions,
}
impl ChannelAdminLogEventActionChangeAvailableReactionsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbe4e0ef8;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeAvailableReactionsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeAvailableReactionsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <crate::generated::types::ChatReactions>::deserialize_depth(input, depth)?;
        let new_value = <crate::generated::types::ChatReactions>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionChangeUsernames` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeUsernamesConstructor {
    /// Field `prev_value`.
    pub prev_value: Vec<crate::ByteString>,
    /// Field `new_value`.
    pub new_value: Vec<crate::ByteString>,
}
impl ChannelAdminLogEventActionChangeUsernamesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf04fb3a9;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeUsernamesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeUsernamesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <Vec<crate::ByteString>>::deserialize_depth(input, depth)?;
        let new_value = <Vec<crate::ByteString>>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionToggleForum` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleForumConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl ChannelAdminLogEventActionToggleForumConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x02cc6383;
}
impl crate::Serialize for ChannelAdminLogEventActionToggleForumConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionToggleForumConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let new_value = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { new_value })
    }
}
/// `channelAdminLogEventActionCreateTopic` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionCreateTopicConstructor {
    /// Field `topic`.
    pub topic: crate::generated::types::ForumTopic,
}
impl ChannelAdminLogEventActionCreateTopicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x58707d28;
}
impl crate::Serialize for ChannelAdminLogEventActionCreateTopicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.topic.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionCreateTopicConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let topic = <crate::generated::types::ForumTopic>::deserialize_depth(input, depth)?;
        Ok(Self { topic })
    }
}
/// `channelAdminLogEventActionEditTopic` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionEditTopicConstructor {
    /// Field `prev_topic`.
    pub prev_topic: crate::generated::types::ForumTopic,
    /// Field `new_topic`.
    pub new_topic: crate::generated::types::ForumTopic,
}
impl ChannelAdminLogEventActionEditTopicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf06fe208;
}
impl crate::Serialize for ChannelAdminLogEventActionEditTopicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_topic.serialize(out);
        self.new_topic.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionEditTopicConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_topic = <crate::generated::types::ForumTopic>::deserialize_depth(input, depth)?;
        let new_topic = <crate::generated::types::ForumTopic>::deserialize_depth(input, depth)?;
        Ok(Self { prev_topic, new_topic })
    }
}
/// `channelAdminLogEventActionDeleteTopic` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionDeleteTopicConstructor {
    /// Field `topic`.
    pub topic: crate::generated::types::ForumTopic,
}
impl ChannelAdminLogEventActionDeleteTopicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xae168909;
}
impl crate::Serialize for ChannelAdminLogEventActionDeleteTopicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.topic.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionDeleteTopicConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let topic = <crate::generated::types::ForumTopic>::deserialize_depth(input, depth)?;
        Ok(Self { topic })
    }
}
/// `channelAdminLogEventActionPinTopic` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionPinTopicConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `prev_topic`.
    pub prev_topic: Option<crate::generated::types::ForumTopic>,
    /// Field `new_topic`.
    pub new_topic: Option<crate::generated::types::ForumTopic>,
}
impl ChannelAdminLogEventActionPinTopicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5d8d353b;
}
impl crate::Serialize for ChannelAdminLogEventActionPinTopicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000003) | if self.prev_topic.is_some() { 1u32 << 0 } else { 0 } | if self.new_topic.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.prev_topic {
            v.serialize(out);
        }
        if let Some(v) = &self.new_topic {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionPinTopicConstructor {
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
        let prev_topic = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::ForumTopic>::deserialize_depth(input, depth)?) } else { None };
        let new_topic = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ForumTopic>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, prev_topic, new_topic })
    }
}
/// `channelAdminLogEventActionToggleAntiSpam` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleAntiSpamConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl ChannelAdminLogEventActionToggleAntiSpamConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x64f36dfc;
}
impl crate::Serialize for ChannelAdminLogEventActionToggleAntiSpamConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionToggleAntiSpamConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let new_value = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { new_value })
    }
}
/// `channelAdminLogEventActionChangePeerColor` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangePeerColorConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::PeerColor,
    /// Field `new_value`.
    pub new_value: crate::generated::types::PeerColor,
}
impl ChannelAdminLogEventActionChangePeerColorConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5796e780;
}
impl crate::Serialize for ChannelAdminLogEventActionChangePeerColorConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangePeerColorConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <crate::generated::types::PeerColor>::deserialize_depth(input, depth)?;
        let new_value = <crate::generated::types::PeerColor>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionChangeProfilePeerColor` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeProfilePeerColorConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::PeerColor,
    /// Field `new_value`.
    pub new_value: crate::generated::types::PeerColor,
}
impl ChannelAdminLogEventActionChangeProfilePeerColorConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5e477b25;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeProfilePeerColorConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeProfilePeerColorConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <crate::generated::types::PeerColor>::deserialize_depth(input, depth)?;
        let new_value = <crate::generated::types::PeerColor>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionChangeWallpaper` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeWallpaperConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::WallPaper,
    /// Field `new_value`.
    pub new_value: crate::generated::types::WallPaper,
}
impl ChannelAdminLogEventActionChangeWallpaperConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x31bb5d52;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeWallpaperConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeWallpaperConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <crate::generated::types::WallPaper>::deserialize_depth(input, depth)?;
        let new_value = <crate::generated::types::WallPaper>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionChangeEmojiStatus` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeEmojiStatusConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::EmojiStatus,
    /// Field `new_value`.
    pub new_value: crate::generated::types::EmojiStatus,
}
impl ChannelAdminLogEventActionChangeEmojiStatusConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3ea9feb1;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeEmojiStatusConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_value.serialize(out);
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeEmojiStatusConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_value = <crate::generated::types::EmojiStatus>::deserialize_depth(input, depth)?;
        let new_value = <crate::generated::types::EmojiStatus>::deserialize_depth(input, depth)?;
        Ok(Self { prev_value, new_value })
    }
}
/// `channelAdminLogEventActionChangeEmojiStickerSet` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeEmojiStickerSetConstructor {
    /// Field `prev_stickerset`.
    pub prev_stickerset: crate::generated::types::InputStickerSet,
    /// Field `new_stickerset`.
    pub new_stickerset: crate::generated::types::InputStickerSet,
}
impl ChannelAdminLogEventActionChangeEmojiStickerSetConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x46d840ab;
}
impl crate::Serialize for ChannelAdminLogEventActionChangeEmojiStickerSetConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_stickerset.serialize(out);
        self.new_stickerset.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionChangeEmojiStickerSetConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_stickerset = <crate::generated::types::InputStickerSet>::deserialize_depth(input, depth)?;
        let new_stickerset = <crate::generated::types::InputStickerSet>::deserialize_depth(input, depth)?;
        Ok(Self { prev_stickerset, new_stickerset })
    }
}
/// `channelAdminLogEventActionToggleSignatureProfiles` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleSignatureProfilesConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl ChannelAdminLogEventActionToggleSignatureProfilesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x60a79c79;
}
impl crate::Serialize for ChannelAdminLogEventActionToggleSignatureProfilesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionToggleSignatureProfilesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let new_value = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { new_value })
    }
}
/// `channelAdminLogEventActionParticipantSubExtend` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantSubExtendConstructor {
    /// Field `prev_participant`.
    pub prev_participant: crate::generated::types::ChannelParticipant,
    /// Field `new_participant`.
    pub new_participant: crate::generated::types::ChannelParticipant,
}
impl ChannelAdminLogEventActionParticipantSubExtendConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x64642db3;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantSubExtendConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.prev_participant.serialize(out);
        self.new_participant.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantSubExtendConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let prev_participant = <crate::generated::types::ChannelParticipant>::deserialize_depth(input, depth)?;
        let new_participant = <crate::generated::types::ChannelParticipant>::deserialize_depth(input, depth)?;
        Ok(Self { prev_participant, new_participant })
    }
}
/// `channelAdminLogEventActionToggleAutotranslation` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleAutotranslationConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl ChannelAdminLogEventActionToggleAutotranslationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc517f77e;
}
impl crate::Serialize for ChannelAdminLogEventActionToggleAutotranslationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.new_value.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionToggleAutotranslationConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let new_value = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { new_value })
    }
}
/// `channelAdminLogEventActionParticipantEditRank` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantEditRankConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `prev_rank`.
    pub prev_rank: crate::ByteString,
    /// Field `new_rank`.
    pub new_rank: crate::ByteString,
}
impl ChannelAdminLogEventActionParticipantEditRankConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5806b4ec;
}
impl crate::Serialize for ChannelAdminLogEventActionParticipantEditRankConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.user_id.serialize(out);
        self.prev_rank.serialize(out);
        self.new_rank.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventActionParticipantEditRankConstructor {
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
        let prev_rank = <crate::ByteString>::deserialize_depth(input, depth)?;
        let new_rank = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { user_id, prev_rank, new_rank })
    }
}
/// `channelAdminLogEvent` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `action`.
    pub action: crate::generated::types::ChannelAdminLogEventAction,
}
impl ChannelAdminLogEventConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1fad68cd;
}
impl crate::Serialize for ChannelAdminLogEventConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.date.serialize(out);
        self.user_id.serialize(out);
        self.action.serialize(out);
    }
}
impl crate::Deserialize for ChannelAdminLogEventConstructor {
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
        let date = <i32>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let action = <crate::generated::types::ChannelAdminLogEventAction>::deserialize_depth(input, depth)?;
        Ok(Self { id, date, user_id, action })
    }
}
/// `channelAdminLogEventsFilter` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelAdminLogEventsFilterConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `join`.
    pub join: bool,
    /// Field `leave`.
    pub leave: bool,
    /// Field `invite`.
    pub invite: bool,
    /// Field `ban`.
    pub ban: bool,
    /// Field `unban`.
    pub unban: bool,
    /// Field `kick`.
    pub kick: bool,
    /// Field `unkick`.
    pub unkick: bool,
    /// Field `promote`.
    pub promote: bool,
    /// Field `demote`.
    pub demote: bool,
    /// Field `info`.
    pub info: bool,
    /// Field `settings`.
    pub settings: bool,
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `edit`.
    pub edit: bool,
    /// Field `delete`.
    pub delete: bool,
    /// Field `group_call`.
    pub group_call: bool,
    /// Field `invites`.
    pub invites: bool,
    /// Field `send`.
    pub send: bool,
    /// Field `forums`.
    pub forums: bool,
    /// Field `sub_extend`.
    pub sub_extend: bool,
    /// Field `edit_rank`.
    pub edit_rank: bool,
}
impl ChannelAdminLogEventsFilterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xea107ae4;
}
impl crate::Serialize for ChannelAdminLogEventsFilterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x000fffff) | if self.join { 1u32 << 0 } else { 0 } | if self.leave { 1u32 << 1 } else { 0 } | if self.invite { 1u32 << 2 } else { 0 } | if self.ban { 1u32 << 3 } else { 0 } | if self.unban { 1u32 << 4 } else { 0 } | if self.kick { 1u32 << 5 } else { 0 } | if self.unkick { 1u32 << 6 } else { 0 } | if self.promote { 1u32 << 7 } else { 0 } | if self.demote { 1u32 << 8 } else { 0 } | if self.info { 1u32 << 9 } else { 0 } | if self.settings { 1u32 << 10 } else { 0 } | if self.pinned { 1u32 << 11 } else { 0 } | if self.edit { 1u32 << 12 } else { 0 } | if self.delete { 1u32 << 13 } else { 0 } | if self.group_call { 1u32 << 14 } else { 0 } | if self.invites { 1u32 << 15 } else { 0 } | if self.send { 1u32 << 16 } else { 0 } | if self.forums { 1u32 << 17 } else { 0 } | if self.sub_extend { 1u32 << 18 } else { 0 } | if self.edit_rank { 1u32 << 19 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
    }
}
impl crate::Deserialize for ChannelAdminLogEventsFilterConstructor {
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
        let join = flags & (1u32 << 0) != 0;
        let leave = flags & (1u32 << 1) != 0;
        let invite = flags & (1u32 << 2) != 0;
        let ban = flags & (1u32 << 3) != 0;
        let unban = flags & (1u32 << 4) != 0;
        let kick = flags & (1u32 << 5) != 0;
        let unkick = flags & (1u32 << 6) != 0;
        let promote = flags & (1u32 << 7) != 0;
        let demote = flags & (1u32 << 8) != 0;
        let info = flags & (1u32 << 9) != 0;
        let settings = flags & (1u32 << 10) != 0;
        let pinned = flags & (1u32 << 11) != 0;
        let edit = flags & (1u32 << 12) != 0;
        let delete = flags & (1u32 << 13) != 0;
        let group_call = flags & (1u32 << 14) != 0;
        let invites = flags & (1u32 << 15) != 0;
        let send = flags & (1u32 << 16) != 0;
        let forums = flags & (1u32 << 17) != 0;
        let sub_extend = flags & (1u32 << 18) != 0;
        let edit_rank = flags & (1u32 << 19) != 0;
        Ok(Self { flags, join, leave, invite, ban, unban, kick, unkick, promote, demote, info, settings, pinned, edit, delete, group_call, invites, send, forums, sub_extend, edit_rank })
    }
}
/// `popularContact` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PopularContactConstructor {
    /// Field `client_id`.
    pub client_id: i64,
    /// Field `importers`.
    pub importers: i32,
}
impl PopularContactConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5ce14175;
}
impl crate::Serialize for PopularContactConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.client_id.serialize(out);
        self.importers.serialize(out);
    }
}
impl crate::Deserialize for PopularContactConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let client_id = <i64>::deserialize_depth(input, depth)?;
        let importers = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { client_id, importers })
    }
}
/// `recentMeUrlUnknown` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct RecentMeUrlUnknownConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
}
impl RecentMeUrlUnknownConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x46e1d13d;
}
impl crate::Serialize for RecentMeUrlUnknownConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
    }
}
impl crate::Deserialize for RecentMeUrlUnknownConstructor {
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
        Ok(Self { url })
    }
}
/// `recentMeUrlUser` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct RecentMeUrlUserConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `user_id`.
    pub user_id: i64,
}
impl RecentMeUrlUserConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb92c09e2;
}
impl crate::Serialize for RecentMeUrlUserConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.user_id.serialize(out);
    }
}
impl crate::Deserialize for RecentMeUrlUserConstructor {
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
        let user_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { url, user_id })
    }
}
/// `recentMeUrlChat` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct RecentMeUrlChatConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `chat_id`.
    pub chat_id: i64,
}
impl RecentMeUrlChatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb2da71d2;
}
impl crate::Serialize for RecentMeUrlChatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.chat_id.serialize(out);
    }
}
impl crate::Deserialize for RecentMeUrlChatConstructor {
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
        let chat_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { url, chat_id })
    }
}
/// `recentMeUrlChatInvite` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct RecentMeUrlChatInviteConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `chat_invite`.
    pub chat_invite: crate::generated::types::ChatInvite,
}
impl RecentMeUrlChatInviteConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xeb49081d;
}
impl crate::Serialize for RecentMeUrlChatInviteConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.chat_invite.serialize(out);
    }
}
impl crate::Deserialize for RecentMeUrlChatInviteConstructor {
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
        let chat_invite = <crate::generated::types::ChatInvite>::deserialize_depth(input, depth)?;
        Ok(Self { url, chat_invite })
    }
}
/// `recentMeUrlStickerSet` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct RecentMeUrlStickerSetConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `set`.
    pub set: crate::generated::types::StickerSetCovered,
}
impl RecentMeUrlStickerSetConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbc0a57dc;
}
impl crate::Serialize for RecentMeUrlStickerSetConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.set.serialize(out);
    }
}
impl crate::Deserialize for RecentMeUrlStickerSetConstructor {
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
        let set = <crate::generated::types::StickerSetCovered>::deserialize_depth(input, depth)?;
        Ok(Self { url, set })
    }
}
/// `inputSingleMedia` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputSingleMediaConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `media`.
    pub media: crate::generated::types::InputMedia,
    /// Field `random_id`.
    pub random_id: i64,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
}
impl InputSingleMediaConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1cc6e91f;
}
impl crate::Serialize for InputSingleMediaConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000001) | if self.entities.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.media.serialize(out);
        self.random_id.serialize(out);
        self.message.serialize(out);
        if let Some(v) = &self.entities {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputSingleMediaConstructor {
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
        let media = <crate::generated::types::InputMedia>::deserialize_depth(input, depth)?;
        let random_id = <i64>::deserialize_depth(input, depth)?;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, media, random_id, message, entities })
    }
}
/// `webAuthorization` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebAuthorizationConstructor {
    /// Field `hash`.
    pub hash: i64,
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `domain`.
    pub domain: crate::ByteString,
    /// Field `browser`.
    pub browser: crate::ByteString,
    /// Field `platform`.
    pub platform: crate::ByteString,
    /// Field `date_created`.
    pub date_created: i32,
    /// Field `date_active`.
    pub date_active: i32,
    /// Field `ip`.
    pub ip: crate::ByteString,
    /// Field `region`.
    pub region: crate::ByteString,
}
impl WebAuthorizationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa6f8f452;
}
impl crate::Serialize for WebAuthorizationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.hash.serialize(out);
        self.bot_id.serialize(out);
        self.domain.serialize(out);
        self.browser.serialize(out);
        self.platform.serialize(out);
        self.date_created.serialize(out);
        self.date_active.serialize(out);
        self.ip.serialize(out);
        self.region.serialize(out);
    }
}
impl crate::Deserialize for WebAuthorizationConstructor {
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
        let bot_id = <i64>::deserialize_depth(input, depth)?;
        let domain = <crate::ByteString>::deserialize_depth(input, depth)?;
        let browser = <crate::ByteString>::deserialize_depth(input, depth)?;
        let platform = <crate::ByteString>::deserialize_depth(input, depth)?;
        let date_created = <i32>::deserialize_depth(input, depth)?;
        let date_active = <i32>::deserialize_depth(input, depth)?;
        let ip = <crate::ByteString>::deserialize_depth(input, depth)?;
        let region = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { hash, bot_id, domain, browser, platform, date_created, date_active, ip, region })
    }
}
/// `inputMessageID` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputMessageIDConstructor {
    /// Field `id`.
    pub id: i32,
}
impl InputMessageIDConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa676a322;
}
impl crate::Serialize for InputMessageIDConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
    }
}
impl crate::Deserialize for InputMessageIDConstructor {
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
/// `inputMessageReplyTo` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputMessageReplyToConstructor {
    /// Field `id`.
    pub id: i32,
}
impl InputMessageReplyToConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbad88395;
}
impl crate::Serialize for InputMessageReplyToConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
    }
}
impl crate::Deserialize for InputMessageReplyToConstructor {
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
/// `inputMessagePinned` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputMessagePinnedConstructor {
}
impl InputMessagePinnedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x86872538;
}
impl crate::Serialize for InputMessagePinnedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputMessagePinnedConstructor {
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
/// `inputMessageCallbackQuery` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputMessageCallbackQueryConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `query_id`.
    pub query_id: i64,
}
impl InputMessageCallbackQueryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xacfa1a7e;
}
impl crate::Serialize for InputMessageCallbackQueryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.query_id.serialize(out);
    }
}
impl crate::Deserialize for InputMessageCallbackQueryConstructor {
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
        let query_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { id, query_id })
    }
}
/// `inputDialogPeer` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputDialogPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
}
impl InputDialogPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfcaafeb7;
}
impl crate::Serialize for InputDialogPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
    }
}
impl crate::Deserialize for InputDialogPeerConstructor {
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
/// `inputDialogPeerFolder` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputDialogPeerFolderConstructor {
    /// Field `folder_id`.
    pub folder_id: i32,
}
impl InputDialogPeerFolderConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x64600527;
}
impl crate::Serialize for InputDialogPeerFolderConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.folder_id.serialize(out);
    }
}
impl crate::Deserialize for InputDialogPeerFolderConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let folder_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { folder_id })
    }
}
/// `dialogPeer` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
}
impl DialogPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe56dbf05;
}
impl crate::Serialize for DialogPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
    }
}
impl crate::Deserialize for DialogPeerConstructor {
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
/// `dialogPeerFolder` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogPeerFolderConstructor {
    /// Field `folder_id`.
    pub folder_id: i32,
}
impl DialogPeerFolderConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x514519e2;
}
impl crate::Serialize for DialogPeerFolderConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.folder_id.serialize(out);
    }
}
impl crate::Deserialize for DialogPeerFolderConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let folder_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { folder_id })
    }
}
/// `fileHash` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct FileHashConstructor {
    /// Field `offset`.
    pub offset: i64,
    /// Field `limit`.
    pub limit: i32,
    /// Field `hash`.
    pub hash: crate::Bytes,
}
impl FileHashConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf39b035c;
}
impl crate::Serialize for FileHashConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.offset.serialize(out);
        self.limit.serialize(out);
        self.hash.serialize(out);
    }
}
impl crate::Deserialize for FileHashConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let offset = <i64>::deserialize_depth(input, depth)?;
        let limit = <i32>::deserialize_depth(input, depth)?;
        let hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { offset, limit, hash })
    }
}
/// `inputClientProxy` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputClientProxyConstructor {
    /// Field `address`.
    pub address: crate::ByteString,
    /// Field `port`.
    pub port: i32,
}
impl InputClientProxyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x75588b3f;
}
impl crate::Serialize for InputClientProxyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.address.serialize(out);
        self.port.serialize(out);
    }
}
impl crate::Deserialize for InputClientProxyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let address = <crate::ByteString>::deserialize_depth(input, depth)?;
        let port = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { address, port })
    }
}
/// `inputSecureFileUploaded` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputSecureFileUploadedConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `parts`.
    pub parts: i32,
    /// Field `md5_checksum`.
    pub md5_checksum: crate::ByteString,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `secret`.
    pub secret: crate::Bytes,
}
impl InputSecureFileUploadedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3334b0f0;
}
impl crate::Serialize for InputSecureFileUploadedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.parts.serialize(out);
        self.md5_checksum.serialize(out);
        self.file_hash.serialize(out);
        self.secret.serialize(out);
    }
}
impl crate::Deserialize for InputSecureFileUploadedConstructor {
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
        let file_hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let secret = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { id, parts, md5_checksum, file_hash, secret })
    }
}
/// `inputSecureFile` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputSecureFileConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl InputSecureFileConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5367e5be;
}
impl crate::Serialize for InputSecureFileConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputSecureFileConstructor {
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
/// `secureFileEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureFileEmptyConstructor {
}
impl SecureFileEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x64199744;
}
impl crate::Serialize for SecureFileEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureFileEmptyConstructor {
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
/// `secureFile` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureFileConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `size`.
    pub size: i64,
    /// Field `dc_id`.
    pub dc_id: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `secret`.
    pub secret: crate::Bytes,
}
impl SecureFileConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7d09c27e;
}
impl crate::Serialize for SecureFileConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.size.serialize(out);
        self.dc_id.serialize(out);
        self.date.serialize(out);
        self.file_hash.serialize(out);
        self.secret.serialize(out);
    }
}
impl crate::Deserialize for SecureFileConstructor {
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
        let date = <i32>::deserialize_depth(input, depth)?;
        let file_hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let secret = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { id, access_hash, size, dc_id, date, file_hash, secret })
    }
}
/// `secureData` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureDataConstructor {
    /// Field `data`.
    pub data: crate::Bytes,
    /// Field `data_hash`.
    pub data_hash: crate::Bytes,
    /// Field `secret`.
    pub secret: crate::Bytes,
}
impl SecureDataConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8aeabec3;
}
impl crate::Serialize for SecureDataConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.data.serialize(out);
        self.data_hash.serialize(out);
        self.secret.serialize(out);
    }
}
impl crate::Deserialize for SecureDataConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let data = <crate::Bytes>::deserialize_depth(input, depth)?;
        let data_hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let secret = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { data, data_hash, secret })
    }
}
/// `securePlainPhone` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecurePlainPhoneConstructor {
    /// Field `phone`.
    pub phone: crate::ByteString,
}
impl SecurePlainPhoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7d6099dd;
}
impl crate::Serialize for SecurePlainPhoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.phone.serialize(out);
    }
}
impl crate::Deserialize for SecurePlainPhoneConstructor {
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
/// `securePlainEmail` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecurePlainEmailConstructor {
    /// Field `email`.
    pub email: crate::ByteString,
}
impl SecurePlainEmailConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x21ec5a5f;
}
impl crate::Serialize for SecurePlainEmailConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.email.serialize(out);
    }
}
impl crate::Deserialize for SecurePlainEmailConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let email = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { email })
    }
}
/// `secureValueTypePersonalDetails` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypePersonalDetailsConstructor {
}
impl SecureValueTypePersonalDetailsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9d2a81e3;
}
impl crate::Serialize for SecureValueTypePersonalDetailsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypePersonalDetailsConstructor {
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
/// `secureValueTypePassport` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypePassportConstructor {
}
impl SecureValueTypePassportConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3dac6a00;
}
impl crate::Serialize for SecureValueTypePassportConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypePassportConstructor {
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
/// `secureValueTypeDriverLicense` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypeDriverLicenseConstructor {
}
impl SecureValueTypeDriverLicenseConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x06e425c4;
}
impl crate::Serialize for SecureValueTypeDriverLicenseConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypeDriverLicenseConstructor {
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
/// `secureValueTypeIdentityCard` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypeIdentityCardConstructor {
}
impl SecureValueTypeIdentityCardConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa0d0744b;
}
impl crate::Serialize for SecureValueTypeIdentityCardConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypeIdentityCardConstructor {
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
/// `secureValueTypeInternalPassport` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypeInternalPassportConstructor {
}
impl SecureValueTypeInternalPassportConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x99a48f23;
}
impl crate::Serialize for SecureValueTypeInternalPassportConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypeInternalPassportConstructor {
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
/// `secureValueTypeAddress` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypeAddressConstructor {
}
impl SecureValueTypeAddressConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcbe31e26;
}
impl crate::Serialize for SecureValueTypeAddressConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypeAddressConstructor {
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
/// `secureValueTypeUtilityBill` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypeUtilityBillConstructor {
}
impl SecureValueTypeUtilityBillConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfc36954e;
}
impl crate::Serialize for SecureValueTypeUtilityBillConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypeUtilityBillConstructor {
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
/// `secureValueTypeBankStatement` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypeBankStatementConstructor {
}
impl SecureValueTypeBankStatementConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x89137c0d;
}
impl crate::Serialize for SecureValueTypeBankStatementConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypeBankStatementConstructor {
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
/// `secureValueTypeRentalAgreement` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypeRentalAgreementConstructor {
}
impl SecureValueTypeRentalAgreementConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8b883488;
}
impl crate::Serialize for SecureValueTypeRentalAgreementConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypeRentalAgreementConstructor {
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
/// `secureValueTypePassportRegistration` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypePassportRegistrationConstructor {
}
impl SecureValueTypePassportRegistrationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x99e3806a;
}
impl crate::Serialize for SecureValueTypePassportRegistrationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypePassportRegistrationConstructor {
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
/// `secureValueTypeTemporaryRegistration` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypeTemporaryRegistrationConstructor {
}
impl SecureValueTypeTemporaryRegistrationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xea02ec33;
}
impl crate::Serialize for SecureValueTypeTemporaryRegistrationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypeTemporaryRegistrationConstructor {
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
/// `secureValueTypePhone` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypePhoneConstructor {
}
impl SecureValueTypePhoneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb320aadb;
}
impl crate::Serialize for SecureValueTypePhoneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypePhoneConstructor {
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
/// `secureValueTypeEmail` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueTypeEmailConstructor {
}
impl SecureValueTypeEmailConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8e3ca7ee;
}
impl crate::Serialize for SecureValueTypeEmailConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecureValueTypeEmailConstructor {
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
/// `secureValue` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `data`.
    pub data: Option<crate::generated::types::SecureData>,
    /// Field `front_side`.
    pub front_side: Option<crate::generated::types::SecureFile>,
    /// Field `reverse_side`.
    pub reverse_side: Option<crate::generated::types::SecureFile>,
    /// Field `selfie`.
    pub selfie: Option<crate::generated::types::SecureFile>,
    /// Field `translation`.
    pub translation: Option<Vec<crate::generated::types::SecureFile>>,
    /// Field `files`.
    pub files: Option<Vec<crate::generated::types::SecureFile>>,
    /// Field `plain_data`.
    pub plain_data: Option<crate::generated::types::SecurePlainData>,
    /// Field `hash`.
    pub hash: crate::Bytes,
}
impl SecureValueConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x187fa0ca;
}
impl crate::Serialize for SecureValueConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000007f) | if self.data.is_some() { 1u32 << 0 } else { 0 } | if self.front_side.is_some() { 1u32 << 1 } else { 0 } | if self.reverse_side.is_some() { 1u32 << 2 } else { 0 } | if self.selfie.is_some() { 1u32 << 3 } else { 0 } | if self.translation.is_some() { 1u32 << 6 } else { 0 } | if self.files.is_some() { 1u32 << 4 } else { 0 } | if self.plain_data.is_some() { 1u32 << 5 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.type_.serialize(out);
        if let Some(v) = &self.data {
            v.serialize(out);
        }
        if let Some(v) = &self.front_side {
            v.serialize(out);
        }
        if let Some(v) = &self.reverse_side {
            v.serialize(out);
        }
        if let Some(v) = &self.selfie {
            v.serialize(out);
        }
        if let Some(v) = &self.translation {
            v.serialize(out);
        }
        if let Some(v) = &self.files {
            v.serialize(out);
        }
        if let Some(v) = &self.plain_data {
            v.serialize(out);
        }
        self.hash.serialize(out);
    }
}
impl crate::Deserialize for SecureValueConstructor {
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
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let data = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::SecureData>::deserialize_depth(input, depth)?) } else { None };
        let front_side = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::SecureFile>::deserialize_depth(input, depth)?) } else { None };
        let reverse_side = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::SecureFile>::deserialize_depth(input, depth)?) } else { None };
        let selfie = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::SecureFile>::deserialize_depth(input, depth)?) } else { None };
        let translation = if flags & (1u32 << 6) != 0 { Some(<Vec<crate::generated::types::SecureFile>>::deserialize_depth(input, depth)?) } else { None };
        let files = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::SecureFile>>::deserialize_depth(input, depth)?) } else { None };
        let plain_data = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::SecurePlainData>::deserialize_depth(input, depth)?) } else { None };
        let hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { flags, type_, data, front_side, reverse_side, selfie, translation, files, plain_data, hash })
    }
}
/// `inputSecureValue` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputSecureValueConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `data`.
    pub data: Option<crate::generated::types::SecureData>,
    /// Field `front_side`.
    pub front_side: Option<crate::generated::types::InputSecureFile>,
    /// Field `reverse_side`.
    pub reverse_side: Option<crate::generated::types::InputSecureFile>,
    /// Field `selfie`.
    pub selfie: Option<crate::generated::types::InputSecureFile>,
    /// Field `translation`.
    pub translation: Option<Vec<crate::generated::types::InputSecureFile>>,
    /// Field `files`.
    pub files: Option<Vec<crate::generated::types::InputSecureFile>>,
    /// Field `plain_data`.
    pub plain_data: Option<crate::generated::types::SecurePlainData>,
}
impl InputSecureValueConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdb21d0a7;
}
impl crate::Serialize for InputSecureValueConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x0000007f) | if self.data.is_some() { 1u32 << 0 } else { 0 } | if self.front_side.is_some() { 1u32 << 1 } else { 0 } | if self.reverse_side.is_some() { 1u32 << 2 } else { 0 } | if self.selfie.is_some() { 1u32 << 3 } else { 0 } | if self.translation.is_some() { 1u32 << 6 } else { 0 } | if self.files.is_some() { 1u32 << 4 } else { 0 } | if self.plain_data.is_some() { 1u32 << 5 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.type_.serialize(out);
        if let Some(v) = &self.data {
            v.serialize(out);
        }
        if let Some(v) = &self.front_side {
            v.serialize(out);
        }
        if let Some(v) = &self.reverse_side {
            v.serialize(out);
        }
        if let Some(v) = &self.selfie {
            v.serialize(out);
        }
        if let Some(v) = &self.translation {
            v.serialize(out);
        }
        if let Some(v) = &self.files {
            v.serialize(out);
        }
        if let Some(v) = &self.plain_data {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputSecureValueConstructor {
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
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let data = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::SecureData>::deserialize_depth(input, depth)?) } else { None };
        let front_side = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::InputSecureFile>::deserialize_depth(input, depth)?) } else { None };
        let reverse_side = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::InputSecureFile>::deserialize_depth(input, depth)?) } else { None };
        let selfie = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::InputSecureFile>::deserialize_depth(input, depth)?) } else { None };
        let translation = if flags & (1u32 << 6) != 0 { Some(<Vec<crate::generated::types::InputSecureFile>>::deserialize_depth(input, depth)?) } else { None };
        let files = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::InputSecureFile>>::deserialize_depth(input, depth)?) } else { None };
        let plain_data = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::SecurePlainData>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, type_, data, front_side, reverse_side, selfie, translation, files, plain_data })
    }
}
/// `secureValueHash` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueHashConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `hash`.
    pub hash: crate::Bytes,
}
impl SecureValueHashConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xed1ecdb0;
}
impl crate::Serialize for SecureValueHashConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.type_.serialize(out);
        self.hash.serialize(out);
    }
}
impl crate::Deserialize for SecureValueHashConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { type_, hash })
    }
}
/// `secureValueErrorData` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueErrorDataConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `data_hash`.
    pub data_hash: crate::Bytes,
    /// Field `field`.
    pub field: crate::ByteString,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl SecureValueErrorDataConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe8a40bd9;
}
impl crate::Serialize for SecureValueErrorDataConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.type_.serialize(out);
        self.data_hash.serialize(out);
        self.field.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for SecureValueErrorDataConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let data_hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let field = <crate::ByteString>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { type_, data_hash, field, text })
    }
}
/// `secureValueErrorFrontSide` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueErrorFrontSideConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl SecureValueErrorFrontSideConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x00be3dfa;
}
impl crate::Serialize for SecureValueErrorFrontSideConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.type_.serialize(out);
        self.file_hash.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for SecureValueErrorFrontSideConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let file_hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { type_, file_hash, text })
    }
}
/// `secureValueErrorReverseSide` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueErrorReverseSideConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl SecureValueErrorReverseSideConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x868a2aa5;
}
impl crate::Serialize for SecureValueErrorReverseSideConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.type_.serialize(out);
        self.file_hash.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for SecureValueErrorReverseSideConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let file_hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { type_, file_hash, text })
    }
}
/// `secureValueErrorSelfie` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueErrorSelfieConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl SecureValueErrorSelfieConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe537ced6;
}
impl crate::Serialize for SecureValueErrorSelfieConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.type_.serialize(out);
        self.file_hash.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for SecureValueErrorSelfieConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let file_hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { type_, file_hash, text })
    }
}
/// `secureValueErrorFile` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueErrorFileConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl SecureValueErrorFileConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7a700873;
}
impl crate::Serialize for SecureValueErrorFileConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.type_.serialize(out);
        self.file_hash.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for SecureValueErrorFileConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let file_hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { type_, file_hash, text })
    }
}
/// `secureValueErrorFiles` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueErrorFilesConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: Vec<crate::Bytes>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl SecureValueErrorFilesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x666220e9;
}
impl crate::Serialize for SecureValueErrorFilesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.type_.serialize(out);
        self.file_hash.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for SecureValueErrorFilesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let file_hash = <Vec<crate::Bytes>>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { type_, file_hash, text })
    }
}
/// `secureValueError` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueErrorConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `hash`.
    pub hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl SecureValueErrorConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x869d758f;
}
impl crate::Serialize for SecureValueErrorConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.type_.serialize(out);
        self.hash.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for SecureValueErrorConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { type_, hash, text })
    }
}
/// `secureValueErrorTranslationFile` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueErrorTranslationFileConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl SecureValueErrorTranslationFileConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa1144770;
}
impl crate::Serialize for SecureValueErrorTranslationFileConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.type_.serialize(out);
        self.file_hash.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for SecureValueErrorTranslationFileConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let file_hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { type_, file_hash, text })
    }
}
/// `secureValueErrorTranslationFiles` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureValueErrorTranslationFilesConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: Vec<crate::Bytes>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl SecureValueErrorTranslationFilesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x34636dd8;
}
impl crate::Serialize for SecureValueErrorTranslationFilesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.type_.serialize(out);
        self.file_hash.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for SecureValueErrorTranslationFilesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let file_hash = <Vec<crate::Bytes>>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { type_, file_hash, text })
    }
}
/// `secureCredentialsEncrypted` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureCredentialsEncryptedConstructor {
    /// Field `data`.
    pub data: crate::Bytes,
    /// Field `hash`.
    pub hash: crate::Bytes,
    /// Field `secret`.
    pub secret: crate::Bytes,
}
impl SecureCredentialsEncryptedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x33f0ea47;
}
impl crate::Serialize for SecureCredentialsEncryptedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.data.serialize(out);
        self.hash.serialize(out);
        self.secret.serialize(out);
    }
}
impl crate::Deserialize for SecureCredentialsEncryptedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let data = <crate::Bytes>::deserialize_depth(input, depth)?;
        let hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let secret = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { data, hash, secret })
    }
}
/// `savedPhoneContact` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedPhoneContactConstructor {
    /// Field `phone`.
    pub phone: crate::ByteString,
    /// Field `first_name`.
    pub first_name: crate::ByteString,
    /// Field `last_name`.
    pub last_name: crate::ByteString,
    /// Field `date`.
    pub date: i32,
}
impl SavedPhoneContactConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1142bd56;
}
impl crate::Serialize for SavedPhoneContactConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.phone.serialize(out);
        self.first_name.serialize(out);
        self.last_name.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for SavedPhoneContactConstructor {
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
        let first_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let last_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { phone, first_name, last_name, date })
    }
}
/// `passwordKdfAlgoUnknown` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PasswordKdfAlgoUnknownConstructor {
}
impl PasswordKdfAlgoUnknownConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd45ab096;
}
impl crate::Serialize for PasswordKdfAlgoUnknownConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PasswordKdfAlgoUnknownConstructor {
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
/// `passwordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPowConstructor {
    /// Field `salt1`.
    pub salt1: crate::Bytes,
    /// Field `salt2`.
    pub salt2: crate::Bytes,
    /// Field `g`.
    pub g: i32,
    /// Field `p`.
    pub p: crate::Bytes,
}
impl PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPowConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3a912d4a;
}
impl crate::Serialize for PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPowConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.salt1.serialize(out);
        self.salt2.serialize(out);
        self.g.serialize(out);
        self.p.serialize(out);
    }
}
impl crate::Deserialize for PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPowConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let salt1 = <crate::Bytes>::deserialize_depth(input, depth)?;
        let salt2 = <crate::Bytes>::deserialize_depth(input, depth)?;
        let g = <i32>::deserialize_depth(input, depth)?;
        let p = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { salt1, salt2, g, p })
    }
}
/// `securePasswordKdfAlgoUnknown` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecurePasswordKdfAlgoUnknownConstructor {
}
impl SecurePasswordKdfAlgoUnknownConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x004a8537;
}
impl crate::Serialize for SecurePasswordKdfAlgoUnknownConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for SecurePasswordKdfAlgoUnknownConstructor {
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
/// `securePasswordKdfAlgoPBKDF2HMACSHA512iter100000` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000Constructor {
    /// Field `salt`.
    pub salt: crate::Bytes,
}
impl SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000Constructor {
    /// Combinator number.
    pub const ID: u32 = 0xbbf2dda0;
}
impl crate::Serialize for SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000Constructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.salt.serialize(out);
    }
}
impl crate::Deserialize for SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000Constructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let salt = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { salt })
    }
}
/// `securePasswordKdfAlgoSHA512` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecurePasswordKdfAlgoSHA512Constructor {
    /// Field `salt`.
    pub salt: crate::Bytes,
}
impl SecurePasswordKdfAlgoSHA512Constructor {
    /// Combinator number.
    pub const ID: u32 = 0x86471d92;
}
impl crate::Serialize for SecurePasswordKdfAlgoSHA512Constructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.salt.serialize(out);
    }
}
impl crate::Deserialize for SecurePasswordKdfAlgoSHA512Constructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let salt = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { salt })
    }
}
/// `secureSecretSettings` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureSecretSettingsConstructor {
    /// Field `secure_algo`.
    pub secure_algo: crate::generated::types::SecurePasswordKdfAlgo,
    /// Field `secure_secret`.
    pub secure_secret: crate::Bytes,
    /// Field `secure_secret_id`.
    pub secure_secret_id: i64,
}
impl SecureSecretSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1527bcac;
}
impl crate::Serialize for SecureSecretSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.secure_algo.serialize(out);
        self.secure_secret.serialize(out);
        self.secure_secret_id.serialize(out);
    }
}
impl crate::Deserialize for SecureSecretSettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let secure_algo = <crate::generated::types::SecurePasswordKdfAlgo>::deserialize_depth(input, depth)?;
        let secure_secret = <crate::Bytes>::deserialize_depth(input, depth)?;
        let secure_secret_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { secure_algo, secure_secret, secure_secret_id })
    }
}
/// `inputCheckPasswordEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputCheckPasswordEmptyConstructor {
}
impl InputCheckPasswordEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9880f658;
}
impl crate::Serialize for InputCheckPasswordEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputCheckPasswordEmptyConstructor {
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
/// `inputCheckPasswordSRP` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputCheckPasswordSRPConstructor {
    /// Field `srp_id`.
    pub srp_id: i64,
    /// Field `A`.
    pub a: crate::Bytes,
    /// Field `M1`.
    pub m1: crate::Bytes,
}
impl InputCheckPasswordSRPConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd27ff082;
}
impl crate::Serialize for InputCheckPasswordSRPConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.srp_id.serialize(out);
        self.a.serialize(out);
        self.m1.serialize(out);
    }
}
impl crate::Deserialize for InputCheckPasswordSRPConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let srp_id = <i64>::deserialize_depth(input, depth)?;
        let a = <crate::Bytes>::deserialize_depth(input, depth)?;
        let m1 = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { srp_id, a, m1 })
    }
}
/// `secureRequiredType` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureRequiredTypeConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `native_names`.
    pub native_names: bool,
    /// Field `selfie_required`.
    pub selfie_required: bool,
    /// Field `translation_required`.
    pub translation_required: bool,
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
}
impl SecureRequiredTypeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x829d99da;
}
impl crate::Serialize for SecureRequiredTypeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out = (self.flags & !0x00000007) | if self.native_names { 1u32 << 0 } else { 0 } | if self.selfie_required { 1u32 << 1 } else { 0 } | if self.translation_required { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.type_.serialize(out);
    }
}
impl crate::Deserialize for SecureRequiredTypeConstructor {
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
        let native_names = flags & (1u32 << 0) != 0;
        let selfie_required = flags & (1u32 << 1) != 0;
        let translation_required = flags & (1u32 << 2) != 0;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        Ok(Self { flags, native_names, selfie_required, translation_required, type_ })
    }
}
/// `secureRequiredTypeOneOf` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SecureRequiredTypeOneOfConstructor {
    /// Field `types`.
    pub types: Vec<crate::generated::types::SecureRequiredType>,
}
impl SecureRequiredTypeOneOfConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x027477b4;
}
impl crate::Serialize for SecureRequiredTypeOneOfConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.types.serialize(out);
    }
}
impl crate::Deserialize for SecureRequiredTypeOneOfConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let types = <Vec<crate::generated::types::SecureRequiredType>>::deserialize_depth(input, depth)?;
        Ok(Self { types })
    }
}
/// `inputAppEvent` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputAppEventConstructor {
    /// Field `time`.
    pub time: f64,
    /// Field `type`.
    pub type_: crate::ByteString,
    /// Field `peer`.
    pub peer: i64,
    /// Field `data`.
    pub data: crate::generated::types::JSONValue,
}
impl InputAppEventConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1d1b1245;
}
impl crate::Serialize for InputAppEventConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.time.serialize(out);
        self.type_.serialize(out);
        self.peer.serialize(out);
        self.data.serialize(out);
    }
}
impl crate::Deserialize for InputAppEventConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let time = <f64>::deserialize_depth(input, depth)?;
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let peer = <i64>::deserialize_depth(input, depth)?;
        let data = <crate::generated::types::JSONValue>::deserialize_depth(input, depth)?;
        Ok(Self { time, type_, peer, data })
    }
}
/// `jsonObjectValue` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonObjectValueConstructor {
    /// Field `key`.
    pub key: crate::ByteString,
    /// Field `value`.
    pub value: crate::generated::types::JSONValue,
}
impl JsonObjectValueConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc0de1bd9;
}
impl crate::Serialize for JsonObjectValueConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.key.serialize(out);
        self.value.serialize(out);
    }
}
impl crate::Deserialize for JsonObjectValueConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let key = <crate::ByteString>::deserialize_depth(input, depth)?;
        let value = <crate::generated::types::JSONValue>::deserialize_depth(input, depth)?;
        Ok(Self { key, value })
    }
}
/// `jsonNull` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonNullConstructor {
}
impl JsonNullConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3f6d7b68;
}
impl crate::Serialize for JsonNullConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for JsonNullConstructor {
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
/// `jsonBool` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonBoolConstructor {
    /// Field `value`.
    pub value: crate::generated::types::Bool,
}
impl JsonBoolConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc7345e6a;
}
impl crate::Serialize for JsonBoolConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.value.serialize(out);
    }
}
impl crate::Deserialize for JsonBoolConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let value = <crate::generated::types::Bool>::deserialize_depth(input, depth)?;
        Ok(Self { value })
    }
}
/// `jsonNumber` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonNumberConstructor {
    /// Field `value`.
    pub value: f64,
}
impl JsonNumberConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2be0dfa4;
}
impl crate::Serialize for JsonNumberConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.value.serialize(out);
    }
}
impl crate::Deserialize for JsonNumberConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let value = <f64>::deserialize_depth(input, depth)?;
        Ok(Self { value })
    }
}
/// `jsonString` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonStringConstructor {
    /// Field `value`.
    pub value: crate::ByteString,
}
impl JsonStringConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb71e767a;
}
impl crate::Serialize for JsonStringConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.value.serialize(out);
    }
}
impl crate::Deserialize for JsonStringConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let value = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { value })
    }
}
/// `jsonArray` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonArrayConstructor {
    /// Field `value`.
    pub value: Vec<crate::generated::types::JSONValue>,
}
impl JsonArrayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf7444763;
}
impl crate::Serialize for JsonArrayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.value.serialize(out);
    }
}
impl crate::Deserialize for JsonArrayConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let value = <Vec<crate::generated::types::JSONValue>>::deserialize_depth(input, depth)?;
        Ok(Self { value })
    }
}
/// `jsonObject` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonObjectConstructor {
    /// Field `value`.
    pub value: Vec<crate::generated::types::JSONObjectValue>,
}
impl JsonObjectConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x99c1d49d;
}
impl crate::Serialize for JsonObjectConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.value.serialize(out);
    }
}
impl crate::Deserialize for JsonObjectConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let value = <Vec<crate::generated::types::JSONObjectValue>>::deserialize_depth(input, depth)?;
        Ok(Self { value })
    }
}
