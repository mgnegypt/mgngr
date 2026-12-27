/// `pageBlockSlideshow` combinator.
#[derive(Clone, PartialEq)]
pub struct PageBlockSlideshowConstructor {
    /// Field `items`.
    pub items: Vec<crate::generated::types::PageBlock>,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl std::fmt::Debug for PageBlockSlideshowConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockSlideshowConstructor")
            .field("items", &self.items)
            .field("caption", &self.caption)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockChannelConstructor {
    /// Field `channel`.
    pub channel: crate::generated::types::Chat,
}
impl std::fmt::Debug for PageBlockChannelConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockChannelConstructor")
            .field("channel", &self.channel)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockAudioConstructor {
    /// Field `audio_id`.
    pub audio_id: i64,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl std::fmt::Debug for PageBlockAudioConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockAudioConstructor")
            .field("audio_id", &self.audio_id)
            .field("caption", &self.caption)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockKickerConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageBlockKickerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockKickerConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockTableConstructor {
    /// Field `bordered`.
    pub bordered: bool,
    /// Field `striped`.
    pub striped: bool,
    /// Field `title`.
    pub title: crate::generated::types::RichText,
    /// Field `rows`.
    pub rows: Vec<crate::generated::types::PageTableRow>,
}
impl std::fmt::Debug for PageBlockTableConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockTableConstructor")
            .field("bordered", &self.bordered)
            .field("striped", &self.striped)
            .field("title", &self.title)
            .field("rows", &self.rows)
            .finish()
    }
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
        let flags_out: u32 = if self.bordered { 1u32 << 0 } else { 0 } | if self.striped { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let bordered = flags & (1u32 << 0) != 0;
        let striped = flags & (1u32 << 1) != 0;
        let title = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        let rows = <Vec<crate::generated::types::PageTableRow>>::deserialize_depth(input, depth)?;
        Ok(Self { bordered, striped, title, rows })
    }
}
/// `pageBlockOrderedList` combinator.
#[derive(Clone, PartialEq)]
pub struct PageBlockOrderedListConstructor {
    /// Field `items`.
    pub items: Vec<crate::generated::types::PageListOrderedItem>,
}
impl std::fmt::Debug for PageBlockOrderedListConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockOrderedListConstructor")
            .field("items", &self.items)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockDetailsConstructor {
    /// Field `open`.
    pub open: bool,
    /// Field `blocks`.
    pub blocks: Vec<crate::generated::types::PageBlock>,
    /// Field `title`.
    pub title: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageBlockDetailsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockDetailsConstructor")
            .field("open", &self.open)
            .field("blocks", &self.blocks)
            .field("title", &self.title)
            .finish()
    }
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
        let flags_out: u32 = if self.open { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let open = flags & (1u32 << 0) != 0;
        let blocks = <Vec<crate::generated::types::PageBlock>>::deserialize_depth(input, depth)?;
        let title = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { open, blocks, title })
    }
}
/// `pageBlockRelatedArticles` combinator.
#[derive(Clone, PartialEq)]
pub struct PageBlockRelatedArticlesConstructor {
    /// Field `title`.
    pub title: crate::generated::types::RichText,
    /// Field `articles`.
    pub articles: Vec<crate::generated::types::PageRelatedArticle>,
}
impl std::fmt::Debug for PageBlockRelatedArticlesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockRelatedArticlesConstructor")
            .field("title", &self.title)
            .field("articles", &self.articles)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for PageBlockMapConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockMapConstructor")
            .field("geo", &self.geo)
            .field("zoom", &self.zoom)
            .field("w", &self.w)
            .field("h", &self.h)
            .field("caption", &self.caption)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PhoneCallDiscardReasonMissedConstructor {
}
impl std::fmt::Debug for PhoneCallDiscardReasonMissedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallDiscardReasonMissedConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PhoneCallDiscardReasonDisconnectConstructor {
}
impl std::fmt::Debug for PhoneCallDiscardReasonDisconnectConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallDiscardReasonDisconnectConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PhoneCallDiscardReasonHangupConstructor {
}
impl std::fmt::Debug for PhoneCallDiscardReasonHangupConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallDiscardReasonHangupConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PhoneCallDiscardReasonBusyConstructor {
}
impl std::fmt::Debug for PhoneCallDiscardReasonBusyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallDiscardReasonBusyConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PhoneCallDiscardReasonMigrateConferenceCallConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
}
impl std::fmt::Debug for PhoneCallDiscardReasonMigrateConferenceCallConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallDiscardReasonMigrateConferenceCallConstructor")
            .field("slug", &self.slug)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct DataJSONConstructor {
    /// Field `data`.
    pub data: crate::ByteString,
}
impl std::fmt::Debug for DataJSONConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataJSONConstructor")
            .field("data", &self.data)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct LabeledPriceConstructor {
    /// Field `label`.
    pub label: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
}
impl std::fmt::Debug for LabeledPriceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LabeledPriceConstructor")
            .field("label", &self.label)
            .field("amount", &self.amount)
            .finish()
    }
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
/// Fields sharing bit 8 of `flags` in `invoice`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct InvoiceConstructorFlags8 {
    /// Field `max_tip_amount`.
    pub max_tip_amount: i64,
    /// Field `suggested_tip_amounts`.
    pub suggested_tip_amounts: Vec<i64>,
}
impl std::fmt::Debug for InvoiceConstructorFlags8 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InvoiceConstructorFlags8")
            .field("max_tip_amount", &self.max_tip_amount)
            .field("suggested_tip_amounts", &self.suggested_tip_amounts)
            .finish()
    }
}
/// `invoice` combinator.
#[derive(Clone, PartialEq)]
pub struct InvoiceConstructor {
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
    /// Shared-bit group for bit 8 of `flags`.
    pub flags_bit8: Option<InvoiceConstructorFlags8>,
    /// Field `terms_url`.
    pub terms_url: Option<crate::ByteString>,
    /// Field `subscription_period`.
    pub subscription_period: Option<i32>,
}
impl std::fmt::Debug for InvoiceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InvoiceConstructor")
            .field("test", &self.test)
            .field("name_requested", &self.name_requested)
            .field("phone_requested", &self.phone_requested)
            .field("email_requested", &self.email_requested)
            .field("shipping_address_requested", &self.shipping_address_requested)
            .field("flexible", &self.flexible)
            .field("phone_to_provider", &self.phone_to_provider)
            .field("email_to_provider", &self.email_to_provider)
            .field("recurring", &self.recurring)
            .field("currency", &self.currency)
            .field("prices", &self.prices)
            .field("flags_bit8", &self.flags_bit8)
            .field("terms_url", &self.terms_url)
            .field("subscription_period", &self.subscription_period)
            .finish()
    }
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
        let flags_out: u32 = if self.test { 1u32 << 0 } else { 0 } | if self.name_requested { 1u32 << 1 } else { 0 } | if self.phone_requested { 1u32 << 2 } else { 0 } | if self.email_requested { 1u32 << 3 } else { 0 } | if self.shipping_address_requested { 1u32 << 4 } else { 0 } | if self.flexible { 1u32 << 5 } else { 0 } | if self.phone_to_provider { 1u32 << 6 } else { 0 } | if self.email_to_provider { 1u32 << 7 } else { 0 } | if self.recurring { 1u32 << 9 } else { 0 } | if self.flags_bit8.is_some() { 1u32 << 8 } else { 0 } | if self.terms_url.is_some() { 1u32 << 10 } else { 0 } | if self.subscription_period.is_some() { 1u32 << 11 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.currency.serialize(out);
        self.prices.serialize(out);
        if let Some(g) = &self.flags_bit8 {
            g.max_tip_amount.serialize(out);
        }
        if let Some(g) = &self.flags_bit8 {
            g.suggested_tip_amounts.serialize(out);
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
        if flags & !0x00000fff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000fff)); }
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
        Ok(Self { test, name_requested, phone_requested, email_requested, shipping_address_requested, flexible, phone_to_provider, email_to_provider, recurring, currency, prices, flags_bit8: match (max_tip_amount, suggested_tip_amounts) { (Some(max_tip_amount), Some(suggested_tip_amounts)) => Some(InvoiceConstructorFlags8 { max_tip_amount, suggested_tip_amounts }), _ => None }, terms_url, subscription_period })
    }
}
/// `paymentCharge` combinator.
#[derive(Clone, PartialEq)]
pub struct PaymentChargeConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `provider_charge_id`.
    pub provider_charge_id: crate::ByteString,
}
impl std::fmt::Debug for PaymentChargeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PaymentChargeConstructor")
            .field("id", &self.id)
            .field("provider_charge_id", &self.provider_charge_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for PostAddressConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PostAddressConstructor")
            .field("street_line1", &self.street_line1)
            .field("street_line2", &self.street_line2)
            .field("city", &self.city)
            .field("state", &self.state)
            .field("country_iso2", &self.country_iso2)
            .field("post_code", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PaymentRequestedInfoConstructor {
    /// Field `name`.
    pub name: Option<crate::ByteString>,
    /// Field `phone`.
    pub phone: Option<crate::ByteString>,
    /// Field `email`.
    pub email: Option<crate::ByteString>,
    /// Field `shipping_address`.
    pub shipping_address: Option<crate::generated::types::PostAddress>,
}
impl std::fmt::Debug for PaymentRequestedInfoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PaymentRequestedInfoConstructor")
            .field("name", &self.name)
            .field("phone", &self.phone)
            .field("email", &self.email)
            .field("shipping_address", &self.shipping_address)
            .finish()
    }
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
        let flags_out: u32 = if self.name.is_some() { 1u32 << 0 } else { 0 } | if self.phone.is_some() { 1u32 << 1 } else { 0 } | if self.email.is_some() { 1u32 << 2 } else { 0 } | if self.shipping_address.is_some() { 1u32 << 3 } else { 0 };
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let name = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let phone = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let email = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let shipping_address = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::PostAddress>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { name, phone, email, shipping_address })
    }
}
/// `paymentSavedCredentialsCard` combinator.
#[derive(Clone, PartialEq)]
pub struct PaymentSavedCredentialsCardConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `title`.
    pub title: crate::ByteString,
}
impl std::fmt::Debug for PaymentSavedCredentialsCardConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PaymentSavedCredentialsCardConstructor")
            .field("id", &self.id)
            .field("title", &self.title)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for WebDocumentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebDocumentConstructor")
            .field("url", &self.url)
            .field("access_hash", &format_args!("<redacted>"))
            .field("size", &self.size)
            .field("mime_type", &self.mime_type)
            .field("attributes", &self.attributes)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for WebDocumentNoProxyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebDocumentNoProxyConstructor")
            .field("url", &self.url)
            .field("size", &self.size)
            .field("mime_type", &self.mime_type)
            .field("attributes", &self.attributes)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for InputWebDocumentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputWebDocumentConstructor")
            .field("url", &self.url)
            .field("size", &self.size)
            .field("mime_type", &self.mime_type)
            .field("attributes", &self.attributes)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputWebFileLocationConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputWebFileLocationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputWebFileLocationConstructor")
            .field("url", &self.url)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for InputWebFileGeoPointLocationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputWebFileGeoPointLocationConstructor")
            .field("geo_point", &self.geo_point)
            .field("access_hash", &format_args!("<redacted>"))
            .field("w", &self.w)
            .field("h", &self.h)
            .field("zoom", &self.zoom)
            .field("scale", &self.scale)
            .finish()
    }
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
/// Fields sharing bit 1 of `flags` in `inputWebFileAudioAlbumThumbLocation`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct InputWebFileAudioAlbumThumbLocationConstructorFlags1 {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `performer`.
    pub performer: crate::ByteString,
}
impl std::fmt::Debug for InputWebFileAudioAlbumThumbLocationConstructorFlags1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputWebFileAudioAlbumThumbLocationConstructorFlags1")
            .field("title", &self.title)
            .field("performer", &self.performer)
            .finish()
    }
}
/// `inputWebFileAudioAlbumThumbLocation` combinator.
#[derive(Clone, PartialEq)]
pub struct InputWebFileAudioAlbumThumbLocationConstructor {
    /// Field `small`.
    pub small: bool,
    /// Field `document`.
    pub document: Option<crate::generated::types::InputDocument>,
    /// Shared-bit group for bit 1 of `flags`.
    pub flags_bit1: Option<InputWebFileAudioAlbumThumbLocationConstructorFlags1>,
}
impl std::fmt::Debug for InputWebFileAudioAlbumThumbLocationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputWebFileAudioAlbumThumbLocationConstructor")
            .field("small", &self.small)
            .field("document", &self.document)
            .field("flags_bit1", &self.flags_bit1)
            .finish()
    }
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
        let flags_out: u32 = if self.small { 1u32 << 2 } else { 0 } | if self.document.is_some() { 1u32 << 0 } else { 0 } | if self.flags_bit1.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.document {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit1 {
            g.title.serialize(out);
        }
        if let Some(g) = &self.flags_bit1 {
            g.performer.serialize(out);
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let small = flags & (1u32 << 2) != 0;
        let document = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputDocument>::deserialize_depth(input, depth)?) } else { None };
        let title = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let performer = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { small, document, flags_bit1: match (title, performer) { (Some(title), Some(performer)) => Some(InputWebFileAudioAlbumThumbLocationConstructorFlags1 { title, performer }), _ => None } })
    }
}
/// `inputPaymentCredentialsSaved` combinator.
#[derive(Clone, PartialEq)]
pub struct InputPaymentCredentialsSavedConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `tmp_password`.
    pub tmp_password: crate::Bytes,
}
impl std::fmt::Debug for InputPaymentCredentialsSavedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPaymentCredentialsSavedConstructor")
            .field("id", &self.id)
            .field("tmp_password", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPaymentCredentialsConstructor {
    /// Field `save`.
    pub save: bool,
    /// Field `data`.
    pub data: crate::generated::types::DataJSON,
}
impl std::fmt::Debug for InputPaymentCredentialsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPaymentCredentialsConstructor")
            .field("save", &self.save)
            .field("data", &self.data)
            .finish()
    }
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
        let flags_out: u32 = if self.save { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let save = flags & (1u32 << 0) != 0;
        let data = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        Ok(Self { save, data })
    }
}
/// `inputPaymentCredentialsApplePay` combinator.
#[derive(Clone, PartialEq)]
pub struct InputPaymentCredentialsApplePayConstructor {
    /// Field `payment_data`.
    pub payment_data: crate::generated::types::DataJSON,
}
impl std::fmt::Debug for InputPaymentCredentialsApplePayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPaymentCredentialsApplePayConstructor")
            .field("payment_data", &self.payment_data)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPaymentCredentialsGooglePayConstructor {
    /// Field `payment_token`.
    pub payment_token: crate::generated::types::DataJSON,
}
impl std::fmt::Debug for InputPaymentCredentialsGooglePayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPaymentCredentialsGooglePayConstructor")
            .field("payment_token", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ShippingOptionConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `prices`.
    pub prices: Vec<crate::generated::types::LabeledPrice>,
}
impl std::fmt::Debug for ShippingOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShippingOptionConstructor")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("prices", &self.prices)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetItemConstructor {
    /// Field `document`.
    pub document: crate::generated::types::InputDocument,
    /// Field `emoji`.
    pub emoji: crate::ByteString,
    /// Field `mask_coords`.
    pub mask_coords: Option<crate::generated::types::MaskCoords>,
    /// Field `keywords`.
    pub keywords: Option<crate::ByteString>,
}
impl std::fmt::Debug for InputStickerSetItemConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetItemConstructor")
            .field("document", &self.document)
            .field("emoji", &self.emoji)
            .field("mask_coords", &self.mask_coords)
            .field("keywords", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.mask_coords.is_some() { 1u32 << 0 } else { 0 } | if self.keywords.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let document = <crate::generated::types::InputDocument>::deserialize_depth(input, depth)?;
        let emoji = <crate::ByteString>::deserialize_depth(input, depth)?;
        let mask_coords = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::MaskCoords>::deserialize_depth(input, depth)?) } else { None };
        let keywords = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { document, emoji, mask_coords, keywords })
    }
}
/// `inputPhoneCall` combinator.
#[derive(Clone, PartialEq)]
pub struct InputPhoneCallConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputPhoneCallConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPhoneCallConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PhoneCallEmptyConstructor {
    /// Field `id`.
    pub id: i64,
}
impl std::fmt::Debug for PhoneCallEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallEmptyConstructor")
            .field("id", &self.id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PhoneCallWaitingConstructor {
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
impl std::fmt::Debug for PhoneCallWaitingConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallWaitingConstructor")
            .field("video", &self.video)
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("date", &self.date)
            .field("admin_id", &self.admin_id)
            .field("participant_id", &self.participant_id)
            .field("protocol", &self.protocol)
            .field("receive_date", &self.receive_date)
            .finish()
    }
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
        let flags_out: u32 = if self.video { 1u32 << 6 } else { 0 } | if self.receive_date.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000041 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000041)); }
        let video = flags & (1u32 << 6) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let participant_id = <i64>::deserialize_depth(input, depth)?;
        let protocol = <crate::generated::types::PhoneCallProtocol>::deserialize_depth(input, depth)?;
        let receive_date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { video, id, access_hash, date, admin_id, participant_id, protocol, receive_date })
    }
}
/// `phoneCallRequested` combinator.
#[derive(Clone, PartialEq)]
pub struct PhoneCallRequestedConstructor {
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
impl std::fmt::Debug for PhoneCallRequestedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallRequestedConstructor")
            .field("video", &self.video)
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("date", &self.date)
            .field("admin_id", &self.admin_id)
            .field("participant_id", &self.participant_id)
            .field("g_a_hash", &format_args!("<redacted>"))
            .field("protocol", &self.protocol)
            .finish()
    }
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
        let flags_out: u32 = if self.video { 1u32 << 6 } else { 0 };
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
        if flags & !0x00000040 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000040)); }
        let video = flags & (1u32 << 6) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let participant_id = <i64>::deserialize_depth(input, depth)?;
        let g_a_hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        let protocol = <crate::generated::types::PhoneCallProtocol>::deserialize_depth(input, depth)?;
        Ok(Self { video, id, access_hash, date, admin_id, participant_id, g_a_hash, protocol })
    }
}
/// `phoneCallAccepted` combinator.
#[derive(Clone, PartialEq)]
pub struct PhoneCallAcceptedConstructor {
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
impl std::fmt::Debug for PhoneCallAcceptedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallAcceptedConstructor")
            .field("video", &self.video)
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("date", &self.date)
            .field("admin_id", &self.admin_id)
            .field("participant_id", &self.participant_id)
            .field("g_b", &format_args!("<redacted>"))
            .field("protocol", &self.protocol)
            .finish()
    }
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
        let flags_out: u32 = if self.video { 1u32 << 6 } else { 0 };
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
        if flags & !0x00000040 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000040)); }
        let video = flags & (1u32 << 6) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_id = <i64>::deserialize_depth(input, depth)?;
        let participant_id = <i64>::deserialize_depth(input, depth)?;
        let g_b = <crate::Bytes>::deserialize_depth(input, depth)?;
        let protocol = <crate::generated::types::PhoneCallProtocol>::deserialize_depth(input, depth)?;
        Ok(Self { video, id, access_hash, date, admin_id, participant_id, g_b, protocol })
    }
}
/// `phoneCall` combinator.
#[derive(Clone, PartialEq)]
pub struct PhoneCallConstructor {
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
impl std::fmt::Debug for PhoneCallConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallConstructor")
            .field("p2p_allowed", &self.p2p_allowed)
            .field("video", &self.video)
            .field("conference_supported", &self.conference_supported)
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("date", &self.date)
            .field("admin_id", &self.admin_id)
            .field("participant_id", &self.participant_id)
            .field("g_a_or_b", &format_args!("<redacted>"))
            .field("key_fingerprint", &format_args!("<redacted>"))
            .field("protocol", &self.protocol)
            .field("connections", &self.connections)
            .field("start_date", &self.start_date)
            .field("custom_parameters", &self.custom_parameters)
            .finish()
    }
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
        let flags_out: u32 = if self.p2p_allowed { 1u32 << 5 } else { 0 } | if self.video { 1u32 << 6 } else { 0 } | if self.conference_supported { 1u32 << 8 } else { 0 } | if self.custom_parameters.is_some() { 1u32 << 7 } else { 0 };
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
        if flags & !0x000001e0 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000001e0)); }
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
        Ok(Self { p2p_allowed, video, conference_supported, id, access_hash, date, admin_id, participant_id, g_a_or_b, key_fingerprint, protocol, connections, start_date, custom_parameters })
    }
}
/// `phoneCallDiscarded` combinator.
#[derive(Clone, PartialEq)]
pub struct PhoneCallDiscardedConstructor {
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
impl std::fmt::Debug for PhoneCallDiscardedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallDiscardedConstructor")
            .field("need_rating", &self.need_rating)
            .field("need_debug", &self.need_debug)
            .field("video", &self.video)
            .field("id", &self.id)
            .field("reason", &self.reason)
            .field("duration", &self.duration)
            .finish()
    }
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
        let flags_out: u32 = if self.need_rating { 1u32 << 2 } else { 0 } | if self.need_debug { 1u32 << 3 } else { 0 } | if self.video { 1u32 << 6 } else { 0 } | if self.reason.is_some() { 1u32 << 0 } else { 0 } | if self.duration.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x0000004f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000004f)); }
        let need_rating = flags & (1u32 << 2) != 0;
        let need_debug = flags & (1u32 << 3) != 0;
        let video = flags & (1u32 << 6) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let reason = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::PhoneCallDiscardReason>::deserialize_depth(input, depth)?) } else { None };
        let duration = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { need_rating, need_debug, video, id, reason, duration })
    }
}
/// `phoneConnection` combinator.
#[derive(Clone, PartialEq)]
pub struct PhoneConnectionConstructor {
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
impl std::fmt::Debug for PhoneConnectionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneConnectionConstructor")
            .field("tcp", &self.tcp)
            .field("id", &self.id)
            .field("ip", &self.ip)
            .field("ipv6", &self.ipv6)
            .field("port", &self.port)
            .field("peer_tag", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.tcp { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let tcp = flags & (1u32 << 0) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let ip = <crate::ByteString>::deserialize_depth(input, depth)?;
        let ipv6 = <crate::ByteString>::deserialize_depth(input, depth)?;
        let port = <i32>::deserialize_depth(input, depth)?;
        let peer_tag = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { tcp, id, ip, ipv6, port, peer_tag })
    }
}
/// `phoneConnectionWebrtc` combinator.
#[derive(Clone, PartialEq)]
pub struct PhoneConnectionWebrtcConstructor {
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
impl std::fmt::Debug for PhoneConnectionWebrtcConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneConnectionWebrtcConstructor")
            .field("turn", &self.turn)
            .field("stun", &self.stun)
            .field("id", &self.id)
            .field("ip", &self.ip)
            .field("ipv6", &self.ipv6)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.turn { 1u32 << 0 } else { 0 } | if self.stun { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let turn = flags & (1u32 << 0) != 0;
        let stun = flags & (1u32 << 1) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let ip = <crate::ByteString>::deserialize_depth(input, depth)?;
        let ipv6 = <crate::ByteString>::deserialize_depth(input, depth)?;
        let port = <i32>::deserialize_depth(input, depth)?;
        let username = <crate::ByteString>::deserialize_depth(input, depth)?;
        let password = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { turn, stun, id, ip, ipv6, port, username, password })
    }
}
/// `phoneCallProtocol` combinator.
#[derive(Clone, PartialEq)]
pub struct PhoneCallProtocolConstructor {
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
impl std::fmt::Debug for PhoneCallProtocolConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneCallProtocolConstructor")
            .field("udp_p2p", &self.udp_p2p)
            .field("udp_reflector", &self.udp_reflector)
            .field("min_layer", &self.min_layer)
            .field("max_layer", &self.max_layer)
            .field("library_versions", &self.library_versions)
            .finish()
    }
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
        let flags_out: u32 = if self.udp_p2p { 1u32 << 0 } else { 0 } | if self.udp_reflector { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let udp_p2p = flags & (1u32 << 0) != 0;
        let udp_reflector = flags & (1u32 << 1) != 0;
        let min_layer = <i32>::deserialize_depth(input, depth)?;
        let max_layer = <i32>::deserialize_depth(input, depth)?;
        let library_versions = <Vec<crate::ByteString>>::deserialize_depth(input, depth)?;
        Ok(Self { udp_p2p, udp_reflector, min_layer, max_layer, library_versions })
    }
}
/// `cdnPublicKey` combinator.
#[derive(Clone, PartialEq)]
pub struct CdnPublicKeyConstructor {
    /// Field `dc_id`.
    pub dc_id: i32,
    /// Field `public_key`.
    pub public_key: crate::ByteString,
}
impl std::fmt::Debug for CdnPublicKeyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CdnPublicKeyConstructor")
            .field("dc_id", &self.dc_id)
            .field("public_key", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct CdnConfigConstructor {
    /// Field `public_keys`.
    pub public_keys: Vec<crate::generated::types::CdnPublicKey>,
}
impl std::fmt::Debug for CdnConfigConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CdnConfigConstructor")
            .field("public_keys", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct LangPackStringConstructor {
    /// Field `key`.
    pub key: crate::ByteString,
    /// Field `value`.
    pub value: crate::ByteString,
}
impl std::fmt::Debug for LangPackStringConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LangPackStringConstructor")
            .field("key", &format_args!("<redacted>"))
            .field("value", &self.value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct LangPackStringPluralizedConstructor {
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
impl std::fmt::Debug for LangPackStringPluralizedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LangPackStringPluralizedConstructor")
            .field("key", &format_args!("<redacted>"))
            .field("zero_value", &self.zero_value)
            .field("one_value", &self.one_value)
            .field("two_value", &self.two_value)
            .field("few_value", &self.few_value)
            .field("many_value", &self.many_value)
            .field("other_value", &self.other_value)
            .finish()
    }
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
        let flags_out: u32 = if self.zero_value.is_some() { 1u32 << 0 } else { 0 } | if self.one_value.is_some() { 1u32 << 1 } else { 0 } | if self.two_value.is_some() { 1u32 << 2 } else { 0 } | if self.few_value.is_some() { 1u32 << 3 } else { 0 } | if self.many_value.is_some() { 1u32 << 4 } else { 0 };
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
        if flags & !0x0000001f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000001f)); }
        let key = <crate::ByteString>::deserialize_depth(input, depth)?;
        let zero_value = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let one_value = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let two_value = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let few_value = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let many_value = if flags & (1u32 << 4) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let other_value = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { key, zero_value, one_value, two_value, few_value, many_value, other_value })
    }
}
/// `langPackStringDeleted` combinator.
#[derive(Clone, PartialEq)]
pub struct LangPackStringDeletedConstructor {
    /// Field `key`.
    pub key: crate::ByteString,
}
impl std::fmt::Debug for LangPackStringDeletedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LangPackStringDeletedConstructor")
            .field("key", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for LangPackDifferenceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LangPackDifferenceConstructor")
            .field("lang_code", &format_args!("<redacted>"))
            .field("from_version", &self.from_version)
            .field("version", &self.version)
            .field("strings", &self.strings)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct LangPackLanguageConstructor {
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
impl std::fmt::Debug for LangPackLanguageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LangPackLanguageConstructor")
            .field("official", &self.official)
            .field("rtl", &self.rtl)
            .field("beta", &self.beta)
            .field("name", &self.name)
            .field("native_name", &self.native_name)
            .field("lang_code", &format_args!("<redacted>"))
            .field("base_lang_code", &format_args!("<redacted>"))
            .field("plural_code", &format_args!("<redacted>"))
            .field("strings_count", &self.strings_count)
            .field("translated_count", &self.translated_count)
            .field("translations_url", &self.translations_url)
            .finish()
    }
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
        let flags_out: u32 = if self.official { 1u32 << 0 } else { 0 } | if self.rtl { 1u32 << 2 } else { 0 } | if self.beta { 1u32 << 3 } else { 0 } | if self.base_lang_code.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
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
        Ok(Self { official, rtl, beta, name, native_name, lang_code, base_lang_code, plural_code, strings_count, translated_count, translations_url })
    }
}
/// `channelAdminLogEventActionChangeTitle` combinator.
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeTitleConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::ByteString,
    /// Field `new_value`.
    pub new_value: crate::ByteString,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeTitleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeTitleConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeAboutConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::ByteString,
    /// Field `new_value`.
    pub new_value: crate::ByteString,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeAboutConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeAboutConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeUsernameConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::ByteString,
    /// Field `new_value`.
    pub new_value: crate::ByteString,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeUsernameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeUsernameConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangePhotoConstructor {
    /// Field `prev_photo`.
    pub prev_photo: crate::generated::types::Photo,
    /// Field `new_photo`.
    pub new_photo: crate::generated::types::Photo,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangePhotoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangePhotoConstructor")
            .field("prev_photo", &self.prev_photo)
            .field("new_photo", &self.new_photo)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleInvitesConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl std::fmt::Debug for ChannelAdminLogEventActionToggleInvitesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionToggleInvitesConstructor")
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleSignaturesConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl std::fmt::Debug for ChannelAdminLogEventActionToggleSignaturesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionToggleSignaturesConstructor")
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionUpdatePinnedConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl std::fmt::Debug for ChannelAdminLogEventActionUpdatePinnedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionUpdatePinnedConstructor")
            .field("message", &self.message)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionEditMessageConstructor {
    /// Field `prev_message`.
    pub prev_message: crate::generated::types::Message,
    /// Field `new_message`.
    pub new_message: crate::generated::types::Message,
}
impl std::fmt::Debug for ChannelAdminLogEventActionEditMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionEditMessageConstructor")
            .field("prev_message", &self.prev_message)
            .field("new_message", &self.new_message)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionDeleteMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl std::fmt::Debug for ChannelAdminLogEventActionDeleteMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionDeleteMessageConstructor")
            .field("message", &self.message)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantJoinConstructor {
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantJoinConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantJoinConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantLeaveConstructor {
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantLeaveConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantLeaveConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantInviteConstructor {
    /// Field `participant`.
    pub participant: crate::generated::types::ChannelParticipant,
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantInviteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantInviteConstructor")
            .field("participant", &self.participant)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantToggleBanConstructor {
    /// Field `prev_participant`.
    pub prev_participant: crate::generated::types::ChannelParticipant,
    /// Field `new_participant`.
    pub new_participant: crate::generated::types::ChannelParticipant,
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantToggleBanConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantToggleBanConstructor")
            .field("prev_participant", &self.prev_participant)
            .field("new_participant", &self.new_participant)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantToggleAdminConstructor {
    /// Field `prev_participant`.
    pub prev_participant: crate::generated::types::ChannelParticipant,
    /// Field `new_participant`.
    pub new_participant: crate::generated::types::ChannelParticipant,
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantToggleAdminConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantToggleAdminConstructor")
            .field("prev_participant", &self.prev_participant)
            .field("new_participant", &self.new_participant)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeStickerSetConstructor {
    /// Field `prev_stickerset`.
    pub prev_stickerset: crate::generated::types::InputStickerSet,
    /// Field `new_stickerset`.
    pub new_stickerset: crate::generated::types::InputStickerSet,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeStickerSetConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeStickerSetConstructor")
            .field("prev_stickerset", &self.prev_stickerset)
            .field("new_stickerset", &self.new_stickerset)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionTogglePreHistoryHiddenConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl std::fmt::Debug for ChannelAdminLogEventActionTogglePreHistoryHiddenConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionTogglePreHistoryHiddenConstructor")
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionDefaultBannedRightsConstructor {
    /// Field `prev_banned_rights`.
    pub prev_banned_rights: crate::generated::types::ChatBannedRights,
    /// Field `new_banned_rights`.
    pub new_banned_rights: crate::generated::types::ChatBannedRights,
}
impl std::fmt::Debug for ChannelAdminLogEventActionDefaultBannedRightsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionDefaultBannedRightsConstructor")
            .field("prev_banned_rights", &self.prev_banned_rights)
            .field("new_banned_rights", &self.new_banned_rights)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionStopPollConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl std::fmt::Debug for ChannelAdminLogEventActionStopPollConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionStopPollConstructor")
            .field("message", &self.message)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeLinkedChatConstructor {
    /// Field `prev_value`.
    pub prev_value: i64,
    /// Field `new_value`.
    pub new_value: i64,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeLinkedChatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeLinkedChatConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeLocationConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::ChannelLocation,
    /// Field `new_value`.
    pub new_value: crate::generated::types::ChannelLocation,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeLocationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeLocationConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleSlowModeConstructor {
    /// Field `prev_value`.
    pub prev_value: i32,
    /// Field `new_value`.
    pub new_value: i32,
}
impl std::fmt::Debug for ChannelAdminLogEventActionToggleSlowModeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionToggleSlowModeConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionStartGroupCallConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
}
impl std::fmt::Debug for ChannelAdminLogEventActionStartGroupCallConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionStartGroupCallConstructor")
            .field("call", &self.call)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionDiscardGroupCallConstructor {
    /// Field `call`.
    pub call: crate::generated::types::InputGroupCall,
}
impl std::fmt::Debug for ChannelAdminLogEventActionDiscardGroupCallConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionDiscardGroupCallConstructor")
            .field("call", &self.call)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantMuteConstructor {
    /// Field `participant`.
    pub participant: crate::generated::types::GroupCallParticipant,
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantMuteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantMuteConstructor")
            .field("participant", &self.participant)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantUnmuteConstructor {
    /// Field `participant`.
    pub participant: crate::generated::types::GroupCallParticipant,
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantUnmuteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantUnmuteConstructor")
            .field("participant", &self.participant)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleGroupCallSettingConstructor {
    /// Field `join_muted`.
    pub join_muted: crate::generated::types::Bool,
}
impl std::fmt::Debug for ChannelAdminLogEventActionToggleGroupCallSettingConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionToggleGroupCallSettingConstructor")
            .field("join_muted", &self.join_muted)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantJoinByInviteConstructor {
    /// Field `via_chatlist`.
    pub via_chatlist: bool,
    /// Field `invite`.
    pub invite: crate::generated::types::ExportedChatInvite,
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantJoinByInviteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantJoinByInviteConstructor")
            .field("via_chatlist", &self.via_chatlist)
            .field("invite", &self.invite)
            .finish()
    }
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
        let flags_out: u32 = if self.via_chatlist { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let via_chatlist = flags & (1u32 << 0) != 0;
        let invite = <crate::generated::types::ExportedChatInvite>::deserialize_depth(input, depth)?;
        Ok(Self { via_chatlist, invite })
    }
}
/// `channelAdminLogEventActionExportedInviteDelete` combinator.
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionExportedInviteDeleteConstructor {
    /// Field `invite`.
    pub invite: crate::generated::types::ExportedChatInvite,
}
impl std::fmt::Debug for ChannelAdminLogEventActionExportedInviteDeleteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionExportedInviteDeleteConstructor")
            .field("invite", &self.invite)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionExportedInviteRevokeConstructor {
    /// Field `invite`.
    pub invite: crate::generated::types::ExportedChatInvite,
}
impl std::fmt::Debug for ChannelAdminLogEventActionExportedInviteRevokeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionExportedInviteRevokeConstructor")
            .field("invite", &self.invite)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionExportedInviteEditConstructor {
    /// Field `prev_invite`.
    pub prev_invite: crate::generated::types::ExportedChatInvite,
    /// Field `new_invite`.
    pub new_invite: crate::generated::types::ExportedChatInvite,
}
impl std::fmt::Debug for ChannelAdminLogEventActionExportedInviteEditConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionExportedInviteEditConstructor")
            .field("prev_invite", &self.prev_invite)
            .field("new_invite", &self.new_invite)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantVolumeConstructor {
    /// Field `participant`.
    pub participant: crate::generated::types::GroupCallParticipant,
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantVolumeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantVolumeConstructor")
            .field("participant", &self.participant)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeHistoryTTLConstructor {
    /// Field `prev_value`.
    pub prev_value: i32,
    /// Field `new_value`.
    pub new_value: i32,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeHistoryTTLConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeHistoryTTLConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantJoinByRequestConstructor {
    /// Field `invite`.
    pub invite: crate::generated::types::ExportedChatInvite,
    /// Field `approved_by`.
    pub approved_by: i64,
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantJoinByRequestConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantJoinByRequestConstructor")
            .field("invite", &self.invite)
            .field("approved_by", &self.approved_by)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleNoForwardsConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl std::fmt::Debug for ChannelAdminLogEventActionToggleNoForwardsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionToggleNoForwardsConstructor")
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionSendMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
}
impl std::fmt::Debug for ChannelAdminLogEventActionSendMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionSendMessageConstructor")
            .field("message", &self.message)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeAvailableReactionsConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::ChatReactions,
    /// Field `new_value`.
    pub new_value: crate::generated::types::ChatReactions,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeAvailableReactionsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeAvailableReactionsConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeUsernamesConstructor {
    /// Field `prev_value`.
    pub prev_value: Vec<crate::ByteString>,
    /// Field `new_value`.
    pub new_value: Vec<crate::ByteString>,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeUsernamesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeUsernamesConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleForumConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl std::fmt::Debug for ChannelAdminLogEventActionToggleForumConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionToggleForumConstructor")
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionCreateTopicConstructor {
    /// Field `topic`.
    pub topic: crate::generated::types::ForumTopic,
}
impl std::fmt::Debug for ChannelAdminLogEventActionCreateTopicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionCreateTopicConstructor")
            .field("topic", &self.topic)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionEditTopicConstructor {
    /// Field `prev_topic`.
    pub prev_topic: crate::generated::types::ForumTopic,
    /// Field `new_topic`.
    pub new_topic: crate::generated::types::ForumTopic,
}
impl std::fmt::Debug for ChannelAdminLogEventActionEditTopicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionEditTopicConstructor")
            .field("prev_topic", &self.prev_topic)
            .field("new_topic", &self.new_topic)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionDeleteTopicConstructor {
    /// Field `topic`.
    pub topic: crate::generated::types::ForumTopic,
}
impl std::fmt::Debug for ChannelAdminLogEventActionDeleteTopicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionDeleteTopicConstructor")
            .field("topic", &self.topic)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionPinTopicConstructor {
    /// Field `prev_topic`.
    pub prev_topic: Option<crate::generated::types::ForumTopic>,
    /// Field `new_topic`.
    pub new_topic: Option<crate::generated::types::ForumTopic>,
}
impl std::fmt::Debug for ChannelAdminLogEventActionPinTopicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionPinTopicConstructor")
            .field("prev_topic", &self.prev_topic)
            .field("new_topic", &self.new_topic)
            .finish()
    }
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
        let flags_out: u32 = if self.prev_topic.is_some() { 1u32 << 0 } else { 0 } | if self.new_topic.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let prev_topic = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::ForumTopic>::deserialize_depth(input, depth)?) } else { None };
        let new_topic = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ForumTopic>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { prev_topic, new_topic })
    }
}
/// `channelAdminLogEventActionToggleAntiSpam` combinator.
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleAntiSpamConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl std::fmt::Debug for ChannelAdminLogEventActionToggleAntiSpamConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionToggleAntiSpamConstructor")
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangePeerColorConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::PeerColor,
    /// Field `new_value`.
    pub new_value: crate::generated::types::PeerColor,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangePeerColorConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangePeerColorConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeProfilePeerColorConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::PeerColor,
    /// Field `new_value`.
    pub new_value: crate::generated::types::PeerColor,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeProfilePeerColorConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeProfilePeerColorConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeWallpaperConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::WallPaper,
    /// Field `new_value`.
    pub new_value: crate::generated::types::WallPaper,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeWallpaperConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeWallpaperConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeEmojiStatusConstructor {
    /// Field `prev_value`.
    pub prev_value: crate::generated::types::EmojiStatus,
    /// Field `new_value`.
    pub new_value: crate::generated::types::EmojiStatus,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeEmojiStatusConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeEmojiStatusConstructor")
            .field("prev_value", &self.prev_value)
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionChangeEmojiStickerSetConstructor {
    /// Field `prev_stickerset`.
    pub prev_stickerset: crate::generated::types::InputStickerSet,
    /// Field `new_stickerset`.
    pub new_stickerset: crate::generated::types::InputStickerSet,
}
impl std::fmt::Debug for ChannelAdminLogEventActionChangeEmojiStickerSetConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionChangeEmojiStickerSetConstructor")
            .field("prev_stickerset", &self.prev_stickerset)
            .field("new_stickerset", &self.new_stickerset)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleSignatureProfilesConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl std::fmt::Debug for ChannelAdminLogEventActionToggleSignatureProfilesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionToggleSignatureProfilesConstructor")
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantSubExtendConstructor {
    /// Field `prev_participant`.
    pub prev_participant: crate::generated::types::ChannelParticipant,
    /// Field `new_participant`.
    pub new_participant: crate::generated::types::ChannelParticipant,
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantSubExtendConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantSubExtendConstructor")
            .field("prev_participant", &self.prev_participant)
            .field("new_participant", &self.new_participant)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionToggleAutotranslationConstructor {
    /// Field `new_value`.
    pub new_value: crate::generated::types::Bool,
}
impl std::fmt::Debug for ChannelAdminLogEventActionToggleAutotranslationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionToggleAutotranslationConstructor")
            .field("new_value", &self.new_value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventActionParticipantEditRankConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `prev_rank`.
    pub prev_rank: crate::ByteString,
    /// Field `new_rank`.
    pub new_rank: crate::ByteString,
}
impl std::fmt::Debug for ChannelAdminLogEventActionParticipantEditRankConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventActionParticipantEditRankConstructor")
            .field("user_id", &self.user_id)
            .field("prev_rank", &self.prev_rank)
            .field("new_rank", &self.new_rank)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for ChannelAdminLogEventConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventConstructor")
            .field("id", &self.id)
            .field("date", &self.date)
            .field("user_id", &self.user_id)
            .field("action", &self.action)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelAdminLogEventsFilterConstructor {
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
impl std::fmt::Debug for ChannelAdminLogEventsFilterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelAdminLogEventsFilterConstructor")
            .field("join", &self.join)
            .field("leave", &self.leave)
            .field("invite", &self.invite)
            .field("ban", &self.ban)
            .field("unban", &self.unban)
            .field("kick", &self.kick)
            .field("unkick", &self.unkick)
            .field("promote", &self.promote)
            .field("demote", &self.demote)
            .field("info", &self.info)
            .field("settings", &self.settings)
            .field("pinned", &self.pinned)
            .field("edit", &self.edit)
            .field("delete", &self.delete)
            .field("group_call", &self.group_call)
            .field("invites", &self.invites)
            .field("send", &self.send)
            .field("forums", &self.forums)
            .field("sub_extend", &self.sub_extend)
            .field("edit_rank", &self.edit_rank)
            .finish()
    }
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
        let flags_out: u32 = if self.join { 1u32 << 0 } else { 0 } | if self.leave { 1u32 << 1 } else { 0 } | if self.invite { 1u32 << 2 } else { 0 } | if self.ban { 1u32 << 3 } else { 0 } | if self.unban { 1u32 << 4 } else { 0 } | if self.kick { 1u32 << 5 } else { 0 } | if self.unkick { 1u32 << 6 } else { 0 } | if self.promote { 1u32 << 7 } else { 0 } | if self.demote { 1u32 << 8 } else { 0 } | if self.info { 1u32 << 9 } else { 0 } | if self.settings { 1u32 << 10 } else { 0 } | if self.pinned { 1u32 << 11 } else { 0 } | if self.edit { 1u32 << 12 } else { 0 } | if self.delete { 1u32 << 13 } else { 0 } | if self.group_call { 1u32 << 14 } else { 0 } | if self.invites { 1u32 << 15 } else { 0 } | if self.send { 1u32 << 16 } else { 0 } | if self.forums { 1u32 << 17 } else { 0 } | if self.sub_extend { 1u32 << 18 } else { 0 } | if self.edit_rank { 1u32 << 19 } else { 0 };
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
        if flags & !0x000fffff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000fffff)); }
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
        Ok(Self { join, leave, invite, ban, unban, kick, unkick, promote, demote, info, settings, pinned, edit, delete, group_call, invites, send, forums, sub_extend, edit_rank })
    }
}
/// `popularContact` combinator.
#[derive(Clone, PartialEq)]
pub struct PopularContactConstructor {
    /// Field `client_id`.
    pub client_id: i64,
    /// Field `importers`.
    pub importers: i32,
}
impl std::fmt::Debug for PopularContactConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PopularContactConstructor")
            .field("client_id", &self.client_id)
            .field("importers", &self.importers)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct RecentMeUrlUnknownConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for RecentMeUrlUnknownConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RecentMeUrlUnknownConstructor")
            .field("url", &self.url)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct RecentMeUrlUserConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `user_id`.
    pub user_id: i64,
}
impl std::fmt::Debug for RecentMeUrlUserConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RecentMeUrlUserConstructor")
            .field("url", &self.url)
            .field("user_id", &self.user_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct RecentMeUrlChatConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `chat_id`.
    pub chat_id: i64,
}
impl std::fmt::Debug for RecentMeUrlChatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RecentMeUrlChatConstructor")
            .field("url", &self.url)
            .field("chat_id", &self.chat_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct RecentMeUrlChatInviteConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `chat_invite`.
    pub chat_invite: crate::generated::types::ChatInvite,
}
impl std::fmt::Debug for RecentMeUrlChatInviteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RecentMeUrlChatInviteConstructor")
            .field("url", &self.url)
            .field("chat_invite", &self.chat_invite)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct RecentMeUrlStickerSetConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `set`.
    pub set: crate::generated::types::StickerSetCovered,
}
impl std::fmt::Debug for RecentMeUrlStickerSetConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RecentMeUrlStickerSetConstructor")
            .field("url", &self.url)
            .field("set", &self.set)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputSingleMediaConstructor {
    /// Field `media`.
    pub media: crate::generated::types::InputMedia,
    /// Field `random_id`.
    pub random_id: i64,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
}
impl std::fmt::Debug for InputSingleMediaConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputSingleMediaConstructor")
            .field("media", &self.media)
            .field("random_id", &self.random_id)
            .field("message", &self.message)
            .field("entities", &self.entities)
            .finish()
    }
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
        let flags_out: u32 = if self.entities.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let media = <crate::generated::types::InputMedia>::deserialize_depth(input, depth)?;
        let random_id = <i64>::deserialize_depth(input, depth)?;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { media, random_id, message, entities })
    }
}
/// `webAuthorization` combinator.
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for WebAuthorizationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebAuthorizationConstructor")
            .field("hash", &format_args!("<redacted>"))
            .field("bot_id", &self.bot_id)
            .field("domain", &self.domain)
            .field("browser", &self.browser)
            .field("platform", &self.platform)
            .field("date_created", &self.date_created)
            .field("date_active", &self.date_active)
            .field("ip", &self.ip)
            .field("region", &self.region)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputMessageIDConstructor {
    /// Field `id`.
    pub id: i32,
}
impl std::fmt::Debug for InputMessageIDConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessageIDConstructor")
            .field("id", &self.id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputMessageReplyToConstructor {
    /// Field `id`.
    pub id: i32,
}
impl std::fmt::Debug for InputMessageReplyToConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessageReplyToConstructor")
            .field("id", &self.id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputMessagePinnedConstructor {
}
impl std::fmt::Debug for InputMessagePinnedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessagePinnedConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputMessageCallbackQueryConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `query_id`.
    pub query_id: i64,
}
impl std::fmt::Debug for InputMessageCallbackQueryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessageCallbackQueryConstructor")
            .field("id", &self.id)
            .field("query_id", &self.query_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputDialogPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
}
impl std::fmt::Debug for InputDialogPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputDialogPeerConstructor")
            .field("peer", &self.peer)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputDialogPeerFolderConstructor {
    /// Field `folder_id`.
    pub folder_id: i32,
}
impl std::fmt::Debug for InputDialogPeerFolderConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputDialogPeerFolderConstructor")
            .field("folder_id", &self.folder_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct DialogPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
}
impl std::fmt::Debug for DialogPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DialogPeerConstructor")
            .field("peer", &self.peer)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct DialogPeerFolderConstructor {
    /// Field `folder_id`.
    pub folder_id: i32,
}
impl std::fmt::Debug for DialogPeerFolderConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DialogPeerFolderConstructor")
            .field("folder_id", &self.folder_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct FileHashConstructor {
    /// Field `offset`.
    pub offset: i64,
    /// Field `limit`.
    pub limit: i32,
    /// Field `hash`.
    pub hash: crate::Bytes,
}
impl std::fmt::Debug for FileHashConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileHashConstructor")
            .field("offset", &self.offset)
            .field("limit", &self.limit)
            .field("hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputClientProxyConstructor {
    /// Field `address`.
    pub address: crate::ByteString,
    /// Field `port`.
    pub port: i32,
}
impl std::fmt::Debug for InputClientProxyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputClientProxyConstructor")
            .field("address", &self.address)
            .field("port", &self.port)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for InputSecureFileUploadedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputSecureFileUploadedConstructor")
            .field("id", &self.id)
            .field("parts", &self.parts)
            .field("md5_checksum", &self.md5_checksum)
            .field("file_hash", &format_args!("<redacted>"))
            .field("secret", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputSecureFileConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputSecureFileConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputSecureFileConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureFileEmptyConstructor {
}
impl std::fmt::Debug for SecureFileEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureFileEmptyConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for SecureFileConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureFileConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("size", &self.size)
            .field("dc_id", &self.dc_id)
            .field("date", &self.date)
            .field("file_hash", &format_args!("<redacted>"))
            .field("secret", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureDataConstructor {
    /// Field `data`.
    pub data: crate::Bytes,
    /// Field `data_hash`.
    pub data_hash: crate::Bytes,
    /// Field `secret`.
    pub secret: crate::Bytes,
}
impl std::fmt::Debug for SecureDataConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureDataConstructor")
            .field("data", &format_args!("<redacted>"))
            .field("data_hash", &format_args!("<redacted>"))
            .field("secret", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecurePlainPhoneConstructor {
    /// Field `phone`.
    pub phone: crate::ByteString,
}
impl std::fmt::Debug for SecurePlainPhoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecurePlainPhoneConstructor")
            .field("phone", &self.phone)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecurePlainEmailConstructor {
    /// Field `email`.
    pub email: crate::ByteString,
}
impl std::fmt::Debug for SecurePlainEmailConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecurePlainEmailConstructor")
            .field("email", &self.email)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypePersonalDetailsConstructor {
}
impl std::fmt::Debug for SecureValueTypePersonalDetailsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypePersonalDetailsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypePassportConstructor {
}
impl std::fmt::Debug for SecureValueTypePassportConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypePassportConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypeDriverLicenseConstructor {
}
impl std::fmt::Debug for SecureValueTypeDriverLicenseConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypeDriverLicenseConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypeIdentityCardConstructor {
}
impl std::fmt::Debug for SecureValueTypeIdentityCardConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypeIdentityCardConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypeInternalPassportConstructor {
}
impl std::fmt::Debug for SecureValueTypeInternalPassportConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypeInternalPassportConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypeAddressConstructor {
}
impl std::fmt::Debug for SecureValueTypeAddressConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypeAddressConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypeUtilityBillConstructor {
}
impl std::fmt::Debug for SecureValueTypeUtilityBillConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypeUtilityBillConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypeBankStatementConstructor {
}
impl std::fmt::Debug for SecureValueTypeBankStatementConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypeBankStatementConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypeRentalAgreementConstructor {
}
impl std::fmt::Debug for SecureValueTypeRentalAgreementConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypeRentalAgreementConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypePassportRegistrationConstructor {
}
impl std::fmt::Debug for SecureValueTypePassportRegistrationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypePassportRegistrationConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypeTemporaryRegistrationConstructor {
}
impl std::fmt::Debug for SecureValueTypeTemporaryRegistrationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypeTemporaryRegistrationConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypePhoneConstructor {
}
impl std::fmt::Debug for SecureValueTypePhoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypePhoneConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueTypeEmailConstructor {
}
impl std::fmt::Debug for SecureValueTypeEmailConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueTypeEmailConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueConstructor {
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
impl std::fmt::Debug for SecureValueConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueConstructor")
            .field("type_", &self.type_)
            .field("data", &self.data)
            .field("front_side", &self.front_side)
            .field("reverse_side", &self.reverse_side)
            .field("selfie", &self.selfie)
            .field("translation", &self.translation)
            .field("files", &self.files)
            .field("plain_data", &self.plain_data)
            .field("hash", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.data.is_some() { 1u32 << 0 } else { 0 } | if self.front_side.is_some() { 1u32 << 1 } else { 0 } | if self.reverse_side.is_some() { 1u32 << 2 } else { 0 } | if self.selfie.is_some() { 1u32 << 3 } else { 0 } | if self.translation.is_some() { 1u32 << 6 } else { 0 } | if self.files.is_some() { 1u32 << 4 } else { 0 } | if self.plain_data.is_some() { 1u32 << 5 } else { 0 };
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
        if flags & !0x0000007f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000007f)); }
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let data = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::SecureData>::deserialize_depth(input, depth)?) } else { None };
        let front_side = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::SecureFile>::deserialize_depth(input, depth)?) } else { None };
        let reverse_side = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::SecureFile>::deserialize_depth(input, depth)?) } else { None };
        let selfie = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::SecureFile>::deserialize_depth(input, depth)?) } else { None };
        let translation = if flags & (1u32 << 6) != 0 { Some(<Vec<crate::generated::types::SecureFile>>::deserialize_depth(input, depth)?) } else { None };
        let files = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::SecureFile>>::deserialize_depth(input, depth)?) } else { None };
        let plain_data = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::SecurePlainData>::deserialize_depth(input, depth)?) } else { None };
        let hash = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { type_, data, front_side, reverse_side, selfie, translation, files, plain_data, hash })
    }
}
/// `inputSecureValue` combinator.
#[derive(Clone, PartialEq)]
pub struct InputSecureValueConstructor {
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
impl std::fmt::Debug for InputSecureValueConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputSecureValueConstructor")
            .field("type_", &self.type_)
            .field("data", &self.data)
            .field("front_side", &self.front_side)
            .field("reverse_side", &self.reverse_side)
            .field("selfie", &self.selfie)
            .field("translation", &self.translation)
            .field("files", &self.files)
            .field("plain_data", &self.plain_data)
            .finish()
    }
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
        let flags_out: u32 = if self.data.is_some() { 1u32 << 0 } else { 0 } | if self.front_side.is_some() { 1u32 << 1 } else { 0 } | if self.reverse_side.is_some() { 1u32 << 2 } else { 0 } | if self.selfie.is_some() { 1u32 << 3 } else { 0 } | if self.translation.is_some() { 1u32 << 6 } else { 0 } | if self.files.is_some() { 1u32 << 4 } else { 0 } | if self.plain_data.is_some() { 1u32 << 5 } else { 0 };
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
        if flags & !0x0000007f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000007f)); }
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        let data = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::SecureData>::deserialize_depth(input, depth)?) } else { None };
        let front_side = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::InputSecureFile>::deserialize_depth(input, depth)?) } else { None };
        let reverse_side = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::InputSecureFile>::deserialize_depth(input, depth)?) } else { None };
        let selfie = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::InputSecureFile>::deserialize_depth(input, depth)?) } else { None };
        let translation = if flags & (1u32 << 6) != 0 { Some(<Vec<crate::generated::types::InputSecureFile>>::deserialize_depth(input, depth)?) } else { None };
        let files = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::InputSecureFile>>::deserialize_depth(input, depth)?) } else { None };
        let plain_data = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::SecurePlainData>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { type_, data, front_side, reverse_side, selfie, translation, files, plain_data })
    }
}
/// `secureValueHash` combinator.
#[derive(Clone, PartialEq)]
pub struct SecureValueHashConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `hash`.
    pub hash: crate::Bytes,
}
impl std::fmt::Debug for SecureValueHashConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueHashConstructor")
            .field("type_", &self.type_)
            .field("hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for SecureValueErrorDataConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueErrorDataConstructor")
            .field("type_", &self.type_)
            .field("data_hash", &format_args!("<redacted>"))
            .field("field", &self.field)
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueErrorFrontSideConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for SecureValueErrorFrontSideConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueErrorFrontSideConstructor")
            .field("type_", &self.type_)
            .field("file_hash", &format_args!("<redacted>"))
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueErrorReverseSideConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for SecureValueErrorReverseSideConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueErrorReverseSideConstructor")
            .field("type_", &self.type_)
            .field("file_hash", &format_args!("<redacted>"))
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueErrorSelfieConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for SecureValueErrorSelfieConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueErrorSelfieConstructor")
            .field("type_", &self.type_)
            .field("file_hash", &format_args!("<redacted>"))
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueErrorFileConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for SecureValueErrorFileConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueErrorFileConstructor")
            .field("type_", &self.type_)
            .field("file_hash", &format_args!("<redacted>"))
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueErrorFilesConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: Vec<crate::Bytes>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for SecureValueErrorFilesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueErrorFilesConstructor")
            .field("type_", &self.type_)
            .field("file_hash", &format_args!("<redacted>"))
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueErrorConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `hash`.
    pub hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for SecureValueErrorConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueErrorConstructor")
            .field("type_", &self.type_)
            .field("hash", &format_args!("<redacted>"))
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueErrorTranslationFileConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: crate::Bytes,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for SecureValueErrorTranslationFileConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueErrorTranslationFileConstructor")
            .field("type_", &self.type_)
            .field("file_hash", &format_args!("<redacted>"))
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureValueErrorTranslationFilesConstructor {
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
    /// Field `file_hash`.
    pub file_hash: Vec<crate::Bytes>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for SecureValueErrorTranslationFilesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureValueErrorTranslationFilesConstructor")
            .field("type_", &self.type_)
            .field("file_hash", &format_args!("<redacted>"))
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureCredentialsEncryptedConstructor {
    /// Field `data`.
    pub data: crate::Bytes,
    /// Field `hash`.
    pub hash: crate::Bytes,
    /// Field `secret`.
    pub secret: crate::Bytes,
}
impl std::fmt::Debug for SecureCredentialsEncryptedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureCredentialsEncryptedConstructor")
            .field("data", &format_args!("<redacted>"))
            .field("hash", &format_args!("<redacted>"))
            .field("secret", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for SavedPhoneContactConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SavedPhoneContactConstructor")
            .field("phone", &self.phone)
            .field("first_name", &self.first_name)
            .field("last_name", &self.last_name)
            .field("date", &self.date)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PasswordKdfAlgoUnknownConstructor {
}
impl std::fmt::Debug for PasswordKdfAlgoUnknownConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PasswordKdfAlgoUnknownConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPowConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPowConstructor")
            .field("salt1", &format_args!("<redacted>"))
            .field("salt2", &format_args!("<redacted>"))
            .field("g", &self.g)
            .field("p", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecurePasswordKdfAlgoUnknownConstructor {
}
impl std::fmt::Debug for SecurePasswordKdfAlgoUnknownConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecurePasswordKdfAlgoUnknownConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000Constructor {
    /// Field `salt`.
    pub salt: crate::Bytes,
}
impl std::fmt::Debug for SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000Constructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000Constructor")
            .field("salt", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecurePasswordKdfAlgoSHA512Constructor {
    /// Field `salt`.
    pub salt: crate::Bytes,
}
impl std::fmt::Debug for SecurePasswordKdfAlgoSHA512Constructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecurePasswordKdfAlgoSHA512Constructor")
            .field("salt", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureSecretSettingsConstructor {
    /// Field `secure_algo`.
    pub secure_algo: crate::generated::types::SecurePasswordKdfAlgo,
    /// Field `secure_secret`.
    pub secure_secret: crate::Bytes,
    /// Field `secure_secret_id`.
    pub secure_secret_id: i64,
}
impl std::fmt::Debug for SecureSecretSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureSecretSettingsConstructor")
            .field("secure_algo", &self.secure_algo)
            .field("secure_secret", &format_args!("<redacted>"))
            .field("secure_secret_id", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputCheckPasswordEmptyConstructor {
}
impl std::fmt::Debug for InputCheckPasswordEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputCheckPasswordEmptyConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputCheckPasswordSRPConstructor {
    /// Field `srp_id`.
    pub srp_id: i64,
    /// Field `A`.
    pub a: crate::Bytes,
    /// Field `M1`.
    pub m1: crate::Bytes,
}
impl std::fmt::Debug for InputCheckPasswordSRPConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputCheckPasswordSRPConstructor")
            .field("srp_id", &self.srp_id)
            .field("a", &format_args!("<redacted>"))
            .field("m1", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SecureRequiredTypeConstructor {
    /// Field `native_names`.
    pub native_names: bool,
    /// Field `selfie_required`.
    pub selfie_required: bool,
    /// Field `translation_required`.
    pub translation_required: bool,
    /// Field `type`.
    pub type_: crate::generated::types::SecureValueType,
}
impl std::fmt::Debug for SecureRequiredTypeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureRequiredTypeConstructor")
            .field("native_names", &self.native_names)
            .field("selfie_required", &self.selfie_required)
            .field("translation_required", &self.translation_required)
            .field("type_", &self.type_)
            .finish()
    }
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
        let flags_out: u32 = if self.native_names { 1u32 << 0 } else { 0 } | if self.selfie_required { 1u32 << 1 } else { 0 } | if self.translation_required { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let native_names = flags & (1u32 << 0) != 0;
        let selfie_required = flags & (1u32 << 1) != 0;
        let translation_required = flags & (1u32 << 2) != 0;
        let type_ = <crate::generated::types::SecureValueType>::deserialize_depth(input, depth)?;
        Ok(Self { native_names, selfie_required, translation_required, type_ })
    }
}
/// `secureRequiredTypeOneOf` combinator.
#[derive(Clone, PartialEq)]
pub struct SecureRequiredTypeOneOfConstructor {
    /// Field `types`.
    pub types: Vec<crate::generated::types::SecureRequiredType>,
}
impl std::fmt::Debug for SecureRequiredTypeOneOfConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureRequiredTypeOneOfConstructor")
            .field("types", &self.types)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for InputAppEventConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputAppEventConstructor")
            .field("time", &self.time)
            .field("type_", &self.type_)
            .field("peer", &self.peer)
            .field("data", &self.data)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct JsonObjectValueConstructor {
    /// Field `key`.
    pub key: crate::ByteString,
    /// Field `value`.
    pub value: crate::generated::types::JSONValue,
}
impl std::fmt::Debug for JsonObjectValueConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsonObjectValueConstructor")
            .field("key", &format_args!("<redacted>"))
            .field("value", &self.value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct JsonNullConstructor {
}
impl std::fmt::Debug for JsonNullConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsonNullConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct JsonBoolConstructor {
    /// Field `value`.
    pub value: crate::generated::types::Bool,
}
impl std::fmt::Debug for JsonBoolConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsonBoolConstructor")
            .field("value", &self.value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct JsonNumberConstructor {
    /// Field `value`.
    pub value: f64,
}
impl std::fmt::Debug for JsonNumberConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsonNumberConstructor")
            .field("value", &self.value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct JsonStringConstructor {
    /// Field `value`.
    pub value: crate::ByteString,
}
impl std::fmt::Debug for JsonStringConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsonStringConstructor")
            .field("value", &self.value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct JsonArrayConstructor {
    /// Field `value`.
    pub value: Vec<crate::generated::types::JSONValue>,
}
impl std::fmt::Debug for JsonArrayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsonArrayConstructor")
            .field("value", &self.value)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct JsonObjectConstructor {
    /// Field `value`.
    pub value: Vec<crate::generated::types::JSONObjectValue>,
}
impl std::fmt::Debug for JsonObjectConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsonObjectConstructor")
            .field("value", &self.value)
            .finish()
    }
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
/// `pageTableCell` combinator.
#[derive(Clone, PartialEq)]
pub struct PageTableCellConstructor {
    /// Field `header`.
    pub header: bool,
    /// Field `align_center`.
    pub align_center: bool,
    /// Field `align_right`.
    pub align_right: bool,
    /// Field `valign_middle`.
    pub valign_middle: bool,
    /// Field `valign_bottom`.
    pub valign_bottom: bool,
    /// Field `text`.
    pub text: Option<crate::generated::types::RichText>,
    /// Field `colspan`.
    pub colspan: Option<i32>,
    /// Field `rowspan`.
    pub rowspan: Option<i32>,
}
impl std::fmt::Debug for PageTableCellConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageTableCellConstructor")
            .field("header", &self.header)
            .field("align_center", &self.align_center)
            .field("align_right", &self.align_right)
            .field("valign_middle", &self.valign_middle)
            .field("valign_bottom", &self.valign_bottom)
            .field("text", &self.text)
            .field("colspan", &self.colspan)
            .field("rowspan", &self.rowspan)
            .finish()
    }
}
impl PageTableCellConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x34566b6a;
}
impl crate::Serialize for PageTableCellConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.header { 1u32 << 0 } else { 0 } | if self.align_center { 1u32 << 3 } else { 0 } | if self.align_right { 1u32 << 4 } else { 0 } | if self.valign_middle { 1u32 << 5 } else { 0 } | if self.valign_bottom { 1u32 << 6 } else { 0 } | if self.text.is_some() { 1u32 << 7 } else { 0 } | if self.colspan.is_some() { 1u32 << 1 } else { 0 } | if self.rowspan.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.text {
            v.serialize(out);
        }
        if let Some(v) = &self.colspan {
            v.serialize(out);
        }
        if let Some(v) = &self.rowspan {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PageTableCellConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let header = flags & (1u32 << 0) != 0;
        let align_center = flags & (1u32 << 3) != 0;
        let align_right = flags & (1u32 << 4) != 0;
        let valign_middle = flags & (1u32 << 5) != 0;
        let valign_bottom = flags & (1u32 << 6) != 0;
        let text = if flags & (1u32 << 7) != 0 { Some(<crate::generated::types::RichText>::deserialize_depth(input, depth)?) } else { None };
        let colspan = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let rowspan = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { header, align_center, align_right, valign_middle, valign_bottom, text, colspan, rowspan })
    }
}
/// `pageTableRow` combinator.
#[derive(Clone, PartialEq)]
pub struct PageTableRowConstructor {
    /// Field `cells`.
    pub cells: Vec<crate::generated::types::PageTableCell>,
}
impl std::fmt::Debug for PageTableRowConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageTableRowConstructor")
            .field("cells", &self.cells)
            .finish()
    }
}
impl PageTableRowConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe0c0c5e5;
}
impl crate::Serialize for PageTableRowConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.cells.serialize(out);
    }
}
impl crate::Deserialize for PageTableRowConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let cells = <Vec<crate::generated::types::PageTableCell>>::deserialize_depth(input, depth)?;
        Ok(Self { cells })
    }
}
/// `pageCaption` combinator.
#[derive(Clone, PartialEq)]
pub struct PageCaptionConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `credit`.
    pub credit: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageCaptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageCaptionConstructor")
            .field("text", &self.text)
            .field("credit", &self.credit)
            .finish()
    }
}
impl PageCaptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6f747657;
}
impl crate::Serialize for PageCaptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.credit.serialize(out);
    }
}
impl crate::Deserialize for PageCaptionConstructor {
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
        let credit = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { text, credit })
    }
}
/// `pageListItemText` combinator.
#[derive(Clone, PartialEq)]
pub struct PageListItemTextConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageListItemTextConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageListItemTextConstructor")
            .field("text", &self.text)
            .finish()
    }
}
impl PageListItemTextConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb92fb6cd;
}
impl crate::Serialize for PageListItemTextConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
    }
}
impl crate::Deserialize for PageListItemTextConstructor {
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
/// `pageListItemBlocks` combinator.
#[derive(Clone, PartialEq)]
pub struct PageListItemBlocksConstructor {
    /// Field `blocks`.
    pub blocks: Vec<crate::generated::types::PageBlock>,
}
impl std::fmt::Debug for PageListItemBlocksConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageListItemBlocksConstructor")
            .field("blocks", &self.blocks)
            .finish()
    }
}
impl PageListItemBlocksConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x25e073fc;
}
impl crate::Serialize for PageListItemBlocksConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.blocks.serialize(out);
    }
}
impl crate::Deserialize for PageListItemBlocksConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let blocks = <Vec<crate::generated::types::PageBlock>>::deserialize_depth(input, depth)?;
        Ok(Self { blocks })
    }
}
/// `pageListOrderedItemText` combinator.
#[derive(Clone, PartialEq)]
pub struct PageListOrderedItemTextConstructor {
    /// Field `num`.
    pub num: crate::ByteString,
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageListOrderedItemTextConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageListOrderedItemTextConstructor")
            .field("num", &self.num)
            .field("text", &self.text)
            .finish()
    }
}
impl PageListOrderedItemTextConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5e068047;
}
impl crate::Serialize for PageListOrderedItemTextConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.num.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for PageListOrderedItemTextConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let num = <crate::ByteString>::deserialize_depth(input, depth)?;
        let text = <crate::generated::types::RichText>::deserialize_depth(input, depth)?;
        Ok(Self { num, text })
    }
}
/// `pageListOrderedItemBlocks` combinator.
#[derive(Clone, PartialEq)]
pub struct PageListOrderedItemBlocksConstructor {
    /// Field `num`.
    pub num: crate::ByteString,
    /// Field `blocks`.
    pub blocks: Vec<crate::generated::types::PageBlock>,
}
impl std::fmt::Debug for PageListOrderedItemBlocksConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageListOrderedItemBlocksConstructor")
            .field("num", &self.num)
            .field("blocks", &self.blocks)
            .finish()
    }
}
impl PageListOrderedItemBlocksConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x98dd8936;
}
impl crate::Serialize for PageListOrderedItemBlocksConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.num.serialize(out);
        self.blocks.serialize(out);
    }
}
impl crate::Deserialize for PageListOrderedItemBlocksConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let num = <crate::ByteString>::deserialize_depth(input, depth)?;
        let blocks = <Vec<crate::generated::types::PageBlock>>::deserialize_depth(input, depth)?;
        Ok(Self { num, blocks })
    }
}
/// `pageRelatedArticle` combinator.
#[derive(Clone, PartialEq)]
pub struct PageRelatedArticleConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `webpage_id`.
    pub webpage_id: i64,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `description`.
    pub description: Option<crate::ByteString>,
    /// Field `photo_id`.
    pub photo_id: Option<i64>,
    /// Field `author`.
    pub author: Option<crate::ByteString>,
    /// Field `published_date`.
    pub published_date: Option<i32>,
}
impl std::fmt::Debug for PageRelatedArticleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageRelatedArticleConstructor")
            .field("url", &self.url)
            .field("webpage_id", &self.webpage_id)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("photo_id", &self.photo_id)
            .field("author", &self.author)
            .field("published_date", &self.published_date)
            .finish()
    }
}
impl PageRelatedArticleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb390dc08;
}
impl crate::Serialize for PageRelatedArticleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.title.is_some() { 1u32 << 0 } else { 0 } | if self.description.is_some() { 1u32 << 1 } else { 0 } | if self.photo_id.is_some() { 1u32 << 2 } else { 0 } | if self.author.is_some() { 1u32 << 3 } else { 0 } | if self.published_date.is_some() { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.url.serialize(out);
        self.webpage_id.serialize(out);
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.description {
            v.serialize(out);
        }
        if let Some(v) = &self.photo_id {
            v.serialize(out);
        }
        if let Some(v) = &self.author {
            v.serialize(out);
        }
        if let Some(v) = &self.published_date {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PageRelatedArticleConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let webpage_id = <i64>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let photo_id = if flags & (1u32 << 2) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let author = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let published_date = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { url, webpage_id, title, description, photo_id, author, published_date })
    }
}
/// `page` combinator.
#[derive(Clone, PartialEq)]
pub struct PageConstructor {
    /// Field `part`.
    pub part: bool,
    /// Field `rtl`.
    pub rtl: bool,
    /// Field `v2`.
    pub v2: bool,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `blocks`.
    pub blocks: Vec<crate::generated::types::PageBlock>,
    /// Field `photos`.
    pub photos: Vec<crate::generated::types::Photo>,
    /// Field `documents`.
    pub documents: Vec<crate::generated::types::Document>,
    /// Field `views`.
    pub views: Option<i32>,
}
impl std::fmt::Debug for PageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageConstructor")
            .field("part", &self.part)
            .field("rtl", &self.rtl)
            .field("v2", &self.v2)
            .field("url", &self.url)
            .field("blocks", &self.blocks)
            .field("photos", &self.photos)
            .field("documents", &self.documents)
            .field("views", &self.views)
            .finish()
    }
}
impl PageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x98657f0d;
}
impl crate::Serialize for PageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.part { 1u32 << 0 } else { 0 } | if self.rtl { 1u32 << 1 } else { 0 } | if self.v2 { 1u32 << 2 } else { 0 } | if self.views.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.url.serialize(out);
        self.blocks.serialize(out);
        self.photos.serialize(out);
        self.documents.serialize(out);
        if let Some(v) = &self.views {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let part = flags & (1u32 << 0) != 0;
        let rtl = flags & (1u32 << 1) != 0;
        let v2 = flags & (1u32 << 2) != 0;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let blocks = <Vec<crate::generated::types::PageBlock>>::deserialize_depth(input, depth)?;
        let photos = <Vec<crate::generated::types::Photo>>::deserialize_depth(input, depth)?;
        let documents = <Vec<crate::generated::types::Document>>::deserialize_depth(input, depth)?;
        let views = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { part, rtl, v2, url, blocks, photos, documents, views })
    }
}
/// Fields sharing bit 1 of `flags` in `pollAnswer`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct PollAnswerConstructorFlags1 {
    /// Field `added_by`.
    pub added_by: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for PollAnswerConstructorFlags1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PollAnswerConstructorFlags1")
            .field("added_by", &self.added_by)
            .field("date", &self.date)
            .finish()
    }
}
/// `pollAnswer` combinator.
#[derive(Clone, PartialEq)]
pub struct PollAnswerConstructor {
    /// Field `text`.
    pub text: crate::generated::types::TextWithEntities,
    /// Field `option`.
    pub option: crate::Bytes,
    /// Field `media`.
    pub media: Option<crate::generated::types::MessageMedia>,
    /// Shared-bit group for bit 1 of `flags`.
    pub flags_bit1: Option<PollAnswerConstructorFlags1>,
}
impl std::fmt::Debug for PollAnswerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PollAnswerConstructor")
            .field("text", &self.text)
            .field("option", &format_args!("<redacted>"))
            .field("media", &self.media)
            .field("flags_bit1", &self.flags_bit1)
            .finish()
    }
}
impl PollAnswerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4b7d786a;
}
impl crate::Serialize for PollAnswerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.media.is_some() { 1u32 << 0 } else { 0 } | if self.flags_bit1.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.text.serialize(out);
        self.option.serialize(out);
        if let Some(v) = &self.media {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit1 {
            g.added_by.serialize(out);
        }
        if let Some(g) = &self.flags_bit1 {
            g.date.serialize(out);
        }
    }
}
impl crate::Deserialize for PollAnswerConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let text = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let option = <crate::Bytes>::deserialize_depth(input, depth)?;
        let media = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?) } else { None };
        let added_by = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { text, option, media, flags_bit1: match (added_by, date) { (Some(added_by), Some(date)) => Some(PollAnswerConstructorFlags1 { added_by, date }), _ => None } })
    }
}
/// `inputPollAnswer` combinator.
#[derive(Clone, PartialEq)]
pub struct InputPollAnswerConstructor {
    /// Field `text`.
    pub text: crate::generated::types::TextWithEntities,
    /// Field `media`.
    pub media: Option<crate::generated::types::InputMedia>,
}
impl std::fmt::Debug for InputPollAnswerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPollAnswerConstructor")
            .field("text", &self.text)
            .field("media", &self.media)
            .finish()
    }
}
impl InputPollAnswerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x199fed96;
}
impl crate::Serialize for InputPollAnswerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.media.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.text.serialize(out);
        if let Some(v) = &self.media {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for InputPollAnswerConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let text = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let media = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputMedia>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { text, media })
    }
}
/// `poll` combinator.
#[derive(Clone, PartialEq)]
pub struct PollConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `closed`.
    pub closed: bool,
    /// Field `public_voters`.
    pub public_voters: bool,
    /// Field `multiple_choice`.
    pub multiple_choice: bool,
    /// Field `quiz`.
    pub quiz: bool,
    /// Field `open_answers`.
    pub open_answers: bool,
    /// Field `revoting_disabled`.
    pub revoting_disabled: bool,
    /// Field `shuffle_answers`.
    pub shuffle_answers: bool,
    /// Field `hide_results_until_close`.
    pub hide_results_until_close: bool,
    /// Field `creator`.
    pub creator: bool,
    /// Field `subscribers_only`.
    pub subscribers_only: bool,
    /// Field `question`.
    pub question: crate::generated::types::TextWithEntities,
    /// Field `answers`.
    pub answers: Vec<crate::generated::types::PollAnswer>,
    /// Field `close_period`.
    pub close_period: Option<i32>,
    /// Field `close_date`.
    pub close_date: Option<i32>,
    /// Field `countries_iso2`.
    pub countries_iso2: Option<Vec<crate::ByteString>>,
    /// Field `hash`.
    pub hash: i64,
}
impl std::fmt::Debug for PollConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PollConstructor")
            .field("id", &self.id)
            .field("closed", &self.closed)
            .field("public_voters", &self.public_voters)
            .field("multiple_choice", &self.multiple_choice)
            .field("quiz", &self.quiz)
            .field("open_answers", &self.open_answers)
            .field("revoting_disabled", &self.revoting_disabled)
            .field("shuffle_answers", &self.shuffle_answers)
            .field("hide_results_until_close", &self.hide_results_until_close)
            .field("creator", &self.creator)
            .field("subscribers_only", &self.subscribers_only)
            .field("question", &self.question)
            .field("answers", &self.answers)
            .field("close_period", &self.close_period)
            .field("close_date", &self.close_date)
            .field("countries_iso2", &self.countries_iso2)
            .field("hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl PollConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x966e2dbf;
}
impl crate::Serialize for PollConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        let flags_out: u32 = if self.closed { 1u32 << 0 } else { 0 } | if self.public_voters { 1u32 << 1 } else { 0 } | if self.multiple_choice { 1u32 << 2 } else { 0 } | if self.quiz { 1u32 << 3 } else { 0 } | if self.open_answers { 1u32 << 6 } else { 0 } | if self.revoting_disabled { 1u32 << 7 } else { 0 } | if self.shuffle_answers { 1u32 << 8 } else { 0 } | if self.hide_results_until_close { 1u32 << 9 } else { 0 } | if self.creator { 1u32 << 10 } else { 0 } | if self.subscribers_only { 1u32 << 11 } else { 0 } | if self.close_period.is_some() { 1u32 << 4 } else { 0 } | if self.close_date.is_some() { 1u32 << 5 } else { 0 } | if self.countries_iso2.is_some() { 1u32 << 12 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.question.serialize(out);
        self.answers.serialize(out);
        if let Some(v) = &self.close_period {
            v.serialize(out);
        }
        if let Some(v) = &self.close_date {
            v.serialize(out);
        }
        if let Some(v) = &self.countries_iso2 {
            v.serialize(out);
        }
        self.hash.serialize(out);
    }
}
impl crate::Deserialize for PollConstructor {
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
        if flags & !0x00001fff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00001fff)); }
        let closed = flags & (1u32 << 0) != 0;
        let public_voters = flags & (1u32 << 1) != 0;
        let multiple_choice = flags & (1u32 << 2) != 0;
        let quiz = flags & (1u32 << 3) != 0;
        let open_answers = flags & (1u32 << 6) != 0;
        let revoting_disabled = flags & (1u32 << 7) != 0;
        let shuffle_answers = flags & (1u32 << 8) != 0;
        let hide_results_until_close = flags & (1u32 << 9) != 0;
        let creator = flags & (1u32 << 10) != 0;
        let subscribers_only = flags & (1u32 << 11) != 0;
        let question = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let answers = <Vec<crate::generated::types::PollAnswer>>::deserialize_depth(input, depth)?;
        let close_period = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let close_date = if flags & (1u32 << 5) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let countries_iso2 = if flags & (1u32 << 12) != 0 { Some(<Vec<crate::ByteString>>::deserialize_depth(input, depth)?) } else { None };
        let hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { id, closed, public_voters, multiple_choice, quiz, open_answers, revoting_disabled, shuffle_answers, hide_results_until_close, creator, subscribers_only, question, answers, close_period, close_date, countries_iso2, hash })
    }
}
/// Fields sharing bit 2 of `flags` in `pollAnswerVoters`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct PollAnswerVotersConstructorFlags2 {
    /// Field `voters`.
    pub voters: i32,
    /// Field `recent_voters`.
    pub recent_voters: Vec<crate::generated::types::Peer>,
}
impl std::fmt::Debug for PollAnswerVotersConstructorFlags2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PollAnswerVotersConstructorFlags2")
            .field("voters", &self.voters)
            .field("recent_voters", &self.recent_voters)
            .finish()
    }
}
/// `pollAnswerVoters` combinator.
#[derive(Clone, PartialEq)]
pub struct PollAnswerVotersConstructor {
    /// Field `chosen`.
    pub chosen: bool,
    /// Field `correct`.
    pub correct: bool,
    /// Field `option`.
    pub option: crate::Bytes,
    /// Shared-bit group for bit 2 of `flags`.
    pub flags_bit2: Option<PollAnswerVotersConstructorFlags2>,
}
impl std::fmt::Debug for PollAnswerVotersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PollAnswerVotersConstructor")
            .field("chosen", &self.chosen)
            .field("correct", &self.correct)
            .field("option", &format_args!("<redacted>"))
            .field("flags_bit2", &self.flags_bit2)
            .finish()
    }
}
impl PollAnswerVotersConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3645230a;
}
impl crate::Serialize for PollAnswerVotersConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.chosen { 1u32 << 0 } else { 0 } | if self.correct { 1u32 << 1 } else { 0 } | if self.flags_bit2.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.option.serialize(out);
        if let Some(g) = &self.flags_bit2 {
            g.voters.serialize(out);
        }
        if let Some(g) = &self.flags_bit2 {
            g.recent_voters.serialize(out);
        }
    }
}
impl crate::Deserialize for PollAnswerVotersConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let chosen = flags & (1u32 << 0) != 0;
        let correct = flags & (1u32 << 1) != 0;
        let option = <crate::Bytes>::deserialize_depth(input, depth)?;
        let voters = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let recent_voters = if flags & (1u32 << 2) != 0 { Some(<Vec<crate::generated::types::Peer>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { chosen, correct, option, flags_bit2: match (voters, recent_voters) { (Some(voters), Some(recent_voters)) => Some(PollAnswerVotersConstructorFlags2 { voters, recent_voters }), _ => None } })
    }
}
/// Fields sharing bit 4 of `flags` in `pollResults`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct PollResultsConstructorFlags4 {
    /// Field `solution`.
    pub solution: crate::ByteString,
    /// Field `solution_entities`.
    pub solution_entities: Vec<crate::generated::types::MessageEntity>,
}
impl std::fmt::Debug for PollResultsConstructorFlags4 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PollResultsConstructorFlags4")
            .field("solution", &self.solution)
            .field("solution_entities", &self.solution_entities)
            .finish()
    }
}
/// `pollResults` combinator.
#[derive(Clone, PartialEq)]
pub struct PollResultsConstructor {
    /// Field `min`.
    pub min: bool,
    /// Field `has_unread_votes`.
    pub has_unread_votes: bool,
    /// Field `can_view_stats`.
    pub can_view_stats: bool,
    /// Field `results`.
    pub results: Option<Vec<crate::generated::types::PollAnswerVoters>>,
    /// Field `total_voters`.
    pub total_voters: Option<i32>,
    /// Field `recent_voters`.
    pub recent_voters: Option<Vec<crate::generated::types::Peer>>,
    /// Shared-bit group for bit 4 of `flags`.
    pub flags_bit4: Option<PollResultsConstructorFlags4>,
    /// Field `solution_media`.
    pub solution_media: Option<crate::generated::types::MessageMedia>,
}
impl std::fmt::Debug for PollResultsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PollResultsConstructor")
            .field("min", &self.min)
            .field("has_unread_votes", &self.has_unread_votes)
            .field("can_view_stats", &self.can_view_stats)
            .field("results", &self.results)
            .field("total_voters", &self.total_voters)
            .field("recent_voters", &self.recent_voters)
            .field("flags_bit4", &self.flags_bit4)
            .field("solution_media", &self.solution_media)
            .finish()
    }
}
impl PollResultsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xba7bb15e;
}
impl crate::Serialize for PollResultsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.min { 1u32 << 0 } else { 0 } | if self.has_unread_votes { 1u32 << 6 } else { 0 } | if self.can_view_stats { 1u32 << 7 } else { 0 } | if self.results.is_some() { 1u32 << 1 } else { 0 } | if self.total_voters.is_some() { 1u32 << 2 } else { 0 } | if self.recent_voters.is_some() { 1u32 << 3 } else { 0 } | if self.flags_bit4.is_some() { 1u32 << 4 } else { 0 } | if self.solution_media.is_some() { 1u32 << 5 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.results {
            v.serialize(out);
        }
        if let Some(v) = &self.total_voters {
            v.serialize(out);
        }
        if let Some(v) = &self.recent_voters {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit4 {
            g.solution.serialize(out);
        }
        if let Some(g) = &self.flags_bit4 {
            g.solution_entities.serialize(out);
        }
        if let Some(v) = &self.solution_media {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PollResultsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let min = flags & (1u32 << 0) != 0;
        let has_unread_votes = flags & (1u32 << 6) != 0;
        let can_view_stats = flags & (1u32 << 7) != 0;
        let results = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::PollAnswerVoters>>::deserialize_depth(input, depth)?) } else { None };
        let total_voters = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let recent_voters = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::generated::types::Peer>>::deserialize_depth(input, depth)?) } else { None };
        let solution = if flags & (1u32 << 4) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let solution_entities = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let solution_media = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { min, has_unread_votes, can_view_stats, results, total_voters, recent_voters, flags_bit4: match (solution, solution_entities) { (Some(solution), Some(solution_entities)) => Some(PollResultsConstructorFlags4 { solution, solution_entities }), _ => None }, solution_media })
    }
}
/// `chatOnlines` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatOnlinesConstructor {
    /// Field `onlines`.
    pub onlines: i32,
}
impl std::fmt::Debug for ChatOnlinesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatOnlinesConstructor")
            .field("onlines", &self.onlines)
            .finish()
    }
}
impl ChatOnlinesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf041e250;
}
impl crate::Serialize for ChatOnlinesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.onlines.serialize(out);
    }
}
impl crate::Deserialize for ChatOnlinesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let onlines = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { onlines })
    }
}
/// `statsURL` combinator.
#[derive(Clone, PartialEq)]
pub struct StatsURLConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for StatsURLConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatsURLConstructor")
            .field("url", &self.url)
            .finish()
    }
}
impl StatsURLConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x47a971e0;
}
impl crate::Serialize for StatsURLConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
    }
}
impl crate::Deserialize for StatsURLConstructor {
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
/// `chatAdminRights` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatAdminRightsConstructor {
    /// Field `change_info`.
    pub change_info: bool,
    /// Field `post_messages`.
    pub post_messages: bool,
    /// Field `edit_messages`.
    pub edit_messages: bool,
    /// Field `delete_messages`.
    pub delete_messages: bool,
    /// Field `ban_users`.
    pub ban_users: bool,
    /// Field `invite_users`.
    pub invite_users: bool,
    /// Field `pin_messages`.
    pub pin_messages: bool,
    /// Field `add_admins`.
    pub add_admins: bool,
    /// Field `anonymous`.
    pub anonymous: bool,
    /// Field `manage_call`.
    pub manage_call: bool,
    /// Field `other`.
    pub other: bool,
    /// Field `manage_topics`.
    pub manage_topics: bool,
    /// Field `post_stories`.
    pub post_stories: bool,
    /// Field `edit_stories`.
    pub edit_stories: bool,
    /// Field `delete_stories`.
    pub delete_stories: bool,
    /// Field `manage_direct_messages`.
    pub manage_direct_messages: bool,
    /// Field `manage_ranks`.
    pub manage_ranks: bool,
}
impl std::fmt::Debug for ChatAdminRightsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatAdminRightsConstructor")
            .field("change_info", &self.change_info)
            .field("post_messages", &self.post_messages)
            .field("edit_messages", &self.edit_messages)
            .field("delete_messages", &self.delete_messages)
            .field("ban_users", &self.ban_users)
            .field("invite_users", &self.invite_users)
            .field("pin_messages", &self.pin_messages)
            .field("add_admins", &self.add_admins)
            .field("anonymous", &self.anonymous)
            .field("manage_call", &self.manage_call)
            .field("other", &self.other)
            .field("manage_topics", &self.manage_topics)
            .field("post_stories", &self.post_stories)
            .field("edit_stories", &self.edit_stories)
            .field("delete_stories", &self.delete_stories)
            .field("manage_direct_messages", &self.manage_direct_messages)
            .field("manage_ranks", &self.manage_ranks)
            .finish()
    }
}
impl ChatAdminRightsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5fb224d5;
}
impl crate::Serialize for ChatAdminRightsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.change_info { 1u32 << 0 } else { 0 } | if self.post_messages { 1u32 << 1 } else { 0 } | if self.edit_messages { 1u32 << 2 } else { 0 } | if self.delete_messages { 1u32 << 3 } else { 0 } | if self.ban_users { 1u32 << 4 } else { 0 } | if self.invite_users { 1u32 << 5 } else { 0 } | if self.pin_messages { 1u32 << 7 } else { 0 } | if self.add_admins { 1u32 << 9 } else { 0 } | if self.anonymous { 1u32 << 10 } else { 0 } | if self.manage_call { 1u32 << 11 } else { 0 } | if self.other { 1u32 << 12 } else { 0 } | if self.manage_topics { 1u32 << 13 } else { 0 } | if self.post_stories { 1u32 << 14 } else { 0 } | if self.edit_stories { 1u32 << 15 } else { 0 } | if self.delete_stories { 1u32 << 16 } else { 0 } | if self.manage_direct_messages { 1u32 << 17 } else { 0 } | if self.manage_ranks { 1u32 << 18 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
    }
}
impl crate::Deserialize for ChatAdminRightsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        if flags & !0x0007febf != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0007febf)); }
        let change_info = flags & (1u32 << 0) != 0;
        let post_messages = flags & (1u32 << 1) != 0;
        let edit_messages = flags & (1u32 << 2) != 0;
        let delete_messages = flags & (1u32 << 3) != 0;
        let ban_users = flags & (1u32 << 4) != 0;
        let invite_users = flags & (1u32 << 5) != 0;
        let pin_messages = flags & (1u32 << 7) != 0;
        let add_admins = flags & (1u32 << 9) != 0;
        let anonymous = flags & (1u32 << 10) != 0;
        let manage_call = flags & (1u32 << 11) != 0;
        let other = flags & (1u32 << 12) != 0;
        let manage_topics = flags & (1u32 << 13) != 0;
        let post_stories = flags & (1u32 << 14) != 0;
        let edit_stories = flags & (1u32 << 15) != 0;
        let delete_stories = flags & (1u32 << 16) != 0;
        let manage_direct_messages = flags & (1u32 << 17) != 0;
        let manage_ranks = flags & (1u32 << 18) != 0;
        Ok(Self { change_info, post_messages, edit_messages, delete_messages, ban_users, invite_users, pin_messages, add_admins, anonymous, manage_call, other, manage_topics, post_stories, edit_stories, delete_stories, manage_direct_messages, manage_ranks })
    }
}
/// `chatBannedRights` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatBannedRightsConstructor {
    /// Field `view_messages`.
    pub view_messages: bool,
    /// Field `send_messages`.
    pub send_messages: bool,
    /// Field `send_media`.
    pub send_media: bool,
    /// Field `send_stickers`.
    pub send_stickers: bool,
    /// Field `send_gifs`.
    pub send_gifs: bool,
    /// Field `send_games`.
    pub send_games: bool,
    /// Field `send_inline`.
    pub send_inline: bool,
    /// Field `embed_links`.
    pub embed_links: bool,
    /// Field `send_polls`.
    pub send_polls: bool,
    /// Field `change_info`.
    pub change_info: bool,
    /// Field `invite_users`.
    pub invite_users: bool,
    /// Field `pin_messages`.
    pub pin_messages: bool,
    /// Field `manage_topics`.
    pub manage_topics: bool,
    /// Field `send_photos`.
    pub send_photos: bool,
    /// Field `send_videos`.
    pub send_videos: bool,
    /// Field `send_roundvideos`.
    pub send_roundvideos: bool,
    /// Field `send_audios`.
    pub send_audios: bool,
    /// Field `send_voices`.
    pub send_voices: bool,
    /// Field `send_docs`.
    pub send_docs: bool,
    /// Field `send_plain`.
    pub send_plain: bool,
    /// Field `edit_rank`.
    pub edit_rank: bool,
    /// Field `send_reactions`.
    pub send_reactions: bool,
    /// Field `until_date`.
    pub until_date: i32,
}
impl std::fmt::Debug for ChatBannedRightsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatBannedRightsConstructor")
            .field("view_messages", &self.view_messages)
            .field("send_messages", &self.send_messages)
            .field("send_media", &self.send_media)
            .field("send_stickers", &self.send_stickers)
            .field("send_gifs", &self.send_gifs)
            .field("send_games", &self.send_games)
            .field("send_inline", &self.send_inline)
            .field("embed_links", &self.embed_links)
            .field("send_polls", &self.send_polls)
            .field("change_info", &self.change_info)
            .field("invite_users", &self.invite_users)
            .field("pin_messages", &self.pin_messages)
            .field("manage_topics", &self.manage_topics)
            .field("send_photos", &self.send_photos)
            .field("send_videos", &self.send_videos)
            .field("send_roundvideos", &self.send_roundvideos)
            .field("send_audios", &self.send_audios)
            .field("send_voices", &self.send_voices)
            .field("send_docs", &self.send_docs)
            .field("send_plain", &self.send_plain)
            .field("edit_rank", &self.edit_rank)
            .field("send_reactions", &self.send_reactions)
            .field("until_date", &self.until_date)
            .finish()
    }
}
impl ChatBannedRightsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9f120418;
}
impl crate::Serialize for ChatBannedRightsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.view_messages { 1u32 << 0 } else { 0 } | if self.send_messages { 1u32 << 1 } else { 0 } | if self.send_media { 1u32 << 2 } else { 0 } | if self.send_stickers { 1u32 << 3 } else { 0 } | if self.send_gifs { 1u32 << 4 } else { 0 } | if self.send_games { 1u32 << 5 } else { 0 } | if self.send_inline { 1u32 << 6 } else { 0 } | if self.embed_links { 1u32 << 7 } else { 0 } | if self.send_polls { 1u32 << 8 } else { 0 } | if self.change_info { 1u32 << 10 } else { 0 } | if self.invite_users { 1u32 << 15 } else { 0 } | if self.pin_messages { 1u32 << 17 } else { 0 } | if self.manage_topics { 1u32 << 18 } else { 0 } | if self.send_photos { 1u32 << 19 } else { 0 } | if self.send_videos { 1u32 << 20 } else { 0 } | if self.send_roundvideos { 1u32 << 21 } else { 0 } | if self.send_audios { 1u32 << 22 } else { 0 } | if self.send_voices { 1u32 << 23 } else { 0 } | if self.send_docs { 1u32 << 24 } else { 0 } | if self.send_plain { 1u32 << 25 } else { 0 } | if self.edit_rank { 1u32 << 26 } else { 0 } | if self.send_reactions { 1u32 << 27 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.until_date.serialize(out);
    }
}
impl crate::Deserialize for ChatBannedRightsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        if flags & !0x0ffe85ff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0ffe85ff)); }
        let view_messages = flags & (1u32 << 0) != 0;
        let send_messages = flags & (1u32 << 1) != 0;
        let send_media = flags & (1u32 << 2) != 0;
        let send_stickers = flags & (1u32 << 3) != 0;
        let send_gifs = flags & (1u32 << 4) != 0;
        let send_games = flags & (1u32 << 5) != 0;
        let send_inline = flags & (1u32 << 6) != 0;
        let embed_links = flags & (1u32 << 7) != 0;
        let send_polls = flags & (1u32 << 8) != 0;
        let change_info = flags & (1u32 << 10) != 0;
        let invite_users = flags & (1u32 << 15) != 0;
        let pin_messages = flags & (1u32 << 17) != 0;
        let manage_topics = flags & (1u32 << 18) != 0;
        let send_photos = flags & (1u32 << 19) != 0;
        let send_videos = flags & (1u32 << 20) != 0;
        let send_roundvideos = flags & (1u32 << 21) != 0;
        let send_audios = flags & (1u32 << 22) != 0;
        let send_voices = flags & (1u32 << 23) != 0;
        let send_docs = flags & (1u32 << 24) != 0;
        let send_plain = flags & (1u32 << 25) != 0;
        let edit_rank = flags & (1u32 << 26) != 0;
        let send_reactions = flags & (1u32 << 27) != 0;
        let until_date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { view_messages, send_messages, send_media, send_stickers, send_gifs, send_games, send_inline, embed_links, send_polls, change_info, invite_users, pin_messages, manage_topics, send_photos, send_videos, send_roundvideos, send_audios, send_voices, send_docs, send_plain, edit_rank, send_reactions, until_date })
    }
}
/// `inputWallPaper` combinator.
#[derive(Clone, PartialEq)]
pub struct InputWallPaperConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputWallPaperConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputWallPaperConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl InputWallPaperConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe630b979;
}
impl crate::Serialize for InputWallPaperConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputWallPaperConstructor {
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
/// `inputWallPaperSlug` combinator.
#[derive(Clone, PartialEq)]
pub struct InputWallPaperSlugConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
}
impl std::fmt::Debug for InputWallPaperSlugConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputWallPaperSlugConstructor")
            .field("slug", &self.slug)
            .finish()
    }
}
impl InputWallPaperSlugConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x72091c80;
}
impl crate::Serialize for InputWallPaperSlugConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.slug.serialize(out);
    }
}
impl crate::Deserialize for InputWallPaperSlugConstructor {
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
/// `inputWallPaperNoFile` combinator.
#[derive(Clone, PartialEq)]
pub struct InputWallPaperNoFileConstructor {
    /// Field `id`.
    pub id: i64,
}
impl std::fmt::Debug for InputWallPaperNoFileConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputWallPaperNoFileConstructor")
            .field("id", &self.id)
            .finish()
    }
}
impl InputWallPaperNoFileConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x967a462e;
}
impl crate::Serialize for InputWallPaperNoFileConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
    }
}
impl crate::Deserialize for InputWallPaperNoFileConstructor {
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
/// Fields sharing bit 8 of `flags` in `codeSettings`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct CodeSettingsConstructorFlags8 {
    /// Field `token`.
    pub token: crate::ByteString,
    /// Field `app_sandbox`.
    pub app_sandbox: crate::generated::types::Bool,
}
impl std::fmt::Debug for CodeSettingsConstructorFlags8 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CodeSettingsConstructorFlags8")
            .field("token", &format_args!("<redacted>"))
            .field("app_sandbox", &self.app_sandbox)
            .finish()
    }
}
/// `codeSettings` combinator.
#[derive(Clone, PartialEq)]
pub struct CodeSettingsConstructor {
    /// Field `allow_flashcall`.
    pub allow_flashcall: bool,
    /// Field `current_number`.
    pub current_number: bool,
    /// Field `allow_app_hash`.
    pub allow_app_hash: bool,
    /// Field `allow_missed_call`.
    pub allow_missed_call: bool,
    /// Field `allow_firebase`.
    pub allow_firebase: bool,
    /// Field `unknown_number`.
    pub unknown_number: bool,
    /// Field `logout_tokens`.
    pub logout_tokens: Option<Vec<crate::Bytes>>,
    /// Shared-bit group for bit 8 of `flags`.
    pub flags_bit8: Option<CodeSettingsConstructorFlags8>,
}
impl std::fmt::Debug for CodeSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CodeSettingsConstructor")
            .field("allow_flashcall", &self.allow_flashcall)
            .field("current_number", &self.current_number)
            .field("allow_app_hash", &format_args!("<redacted>"))
            .field("allow_missed_call", &self.allow_missed_call)
            .field("allow_firebase", &self.allow_firebase)
            .field("unknown_number", &self.unknown_number)
            .field("logout_tokens", &format_args!("<redacted>"))
            .field("flags_bit8", &self.flags_bit8)
            .finish()
    }
}
impl CodeSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xad253d78;
}
impl crate::Serialize for CodeSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.allow_flashcall { 1u32 << 0 } else { 0 } | if self.current_number { 1u32 << 1 } else { 0 } | if self.allow_app_hash { 1u32 << 4 } else { 0 } | if self.allow_missed_call { 1u32 << 5 } else { 0 } | if self.allow_firebase { 1u32 << 7 } else { 0 } | if self.unknown_number { 1u32 << 9 } else { 0 } | if self.logout_tokens.is_some() { 1u32 << 6 } else { 0 } | if self.flags_bit8.is_some() { 1u32 << 8 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.logout_tokens {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit8 {
            g.token.serialize(out);
        }
        if let Some(g) = &self.flags_bit8 {
            g.app_sandbox.serialize(out);
        }
    }
}
impl crate::Deserialize for CodeSettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        if flags & !0x000003f3 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000003f3)); }
        let allow_flashcall = flags & (1u32 << 0) != 0;
        let current_number = flags & (1u32 << 1) != 0;
        let allow_app_hash = flags & (1u32 << 4) != 0;
        let allow_missed_call = flags & (1u32 << 5) != 0;
        let allow_firebase = flags & (1u32 << 7) != 0;
        let unknown_number = flags & (1u32 << 9) != 0;
        let logout_tokens = if flags & (1u32 << 6) != 0 { Some(<Vec<crate::Bytes>>::deserialize_depth(input, depth)?) } else { None };
        let token = if flags & (1u32 << 8) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let app_sandbox = if flags & (1u32 << 8) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { allow_flashcall, current_number, allow_app_hash, allow_missed_call, allow_firebase, unknown_number, logout_tokens, flags_bit8: match (token, app_sandbox) { (Some(token), Some(app_sandbox)) => Some(CodeSettingsConstructorFlags8 { token, app_sandbox }), _ => None } })
    }
}
/// Fields sharing bit 4 of `flags` in `wallPaperSettings`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct WallPaperSettingsConstructorFlags4 {
    /// Field `second_background_color`.
    pub second_background_color: i32,
    /// Field `rotation`.
    pub rotation: i32,
}
impl std::fmt::Debug for WallPaperSettingsConstructorFlags4 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WallPaperSettingsConstructorFlags4")
            .field("second_background_color", &self.second_background_color)
            .field("rotation", &self.rotation)
            .finish()
    }
}
/// `wallPaperSettings` combinator.
#[derive(Clone, PartialEq)]
pub struct WallPaperSettingsConstructor {
    /// Field `blur`.
    pub blur: bool,
    /// Field `motion`.
    pub motion: bool,
    /// Field `background_color`.
    pub background_color: Option<i32>,
    /// Shared-bit group for bit 4 of `flags`.
    pub flags_bit4: Option<WallPaperSettingsConstructorFlags4>,
    /// Field `third_background_color`.
    pub third_background_color: Option<i32>,
    /// Field `fourth_background_color`.
    pub fourth_background_color: Option<i32>,
    /// Field `intensity`.
    pub intensity: Option<i32>,
    /// Field `emoticon`.
    pub emoticon: Option<crate::ByteString>,
}
impl std::fmt::Debug for WallPaperSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WallPaperSettingsConstructor")
            .field("blur", &self.blur)
            .field("motion", &self.motion)
            .field("background_color", &self.background_color)
            .field("flags_bit4", &self.flags_bit4)
            .field("third_background_color", &self.third_background_color)
            .field("fourth_background_color", &self.fourth_background_color)
            .field("intensity", &self.intensity)
            .field("emoticon", &self.emoticon)
            .finish()
    }
}
impl WallPaperSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x372efcd0;
}
impl crate::Serialize for WallPaperSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.blur { 1u32 << 1 } else { 0 } | if self.motion { 1u32 << 2 } else { 0 } | if self.background_color.is_some() { 1u32 << 0 } else { 0 } | if self.flags_bit4.is_some() { 1u32 << 4 } else { 0 } | if self.third_background_color.is_some() { 1u32 << 5 } else { 0 } | if self.fourth_background_color.is_some() { 1u32 << 6 } else { 0 } | if self.intensity.is_some() { 1u32 << 3 } else { 0 } | if self.emoticon.is_some() { 1u32 << 7 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.background_color {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit4 {
            g.second_background_color.serialize(out);
        }
        if let Some(v) = &self.third_background_color {
            v.serialize(out);
        }
        if let Some(v) = &self.fourth_background_color {
            v.serialize(out);
        }
        if let Some(v) = &self.intensity {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit4 {
            g.rotation.serialize(out);
        }
        if let Some(v) = &self.emoticon {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for WallPaperSettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let blur = flags & (1u32 << 1) != 0;
        let motion = flags & (1u32 << 2) != 0;
        let background_color = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let second_background_color = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let third_background_color = if flags & (1u32 << 5) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let fourth_background_color = if flags & (1u32 << 6) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let intensity = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let rotation = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let emoticon = if flags & (1u32 << 7) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { blur, motion, background_color, flags_bit4: match (second_background_color, rotation) { (Some(second_background_color), Some(rotation)) => Some(WallPaperSettingsConstructorFlags4 { second_background_color, rotation }), _ => None }, third_background_color, fourth_background_color, intensity, emoticon })
    }
}
/// `autoDownloadSettings` combinator.
#[derive(Clone, PartialEq)]
pub struct AutoDownloadSettingsConstructor {
    /// Field `disabled`.
    pub disabled: bool,
    /// Field `video_preload_large`.
    pub video_preload_large: bool,
    /// Field `audio_preload_next`.
    pub audio_preload_next: bool,
    /// Field `phonecalls_less_data`.
    pub phonecalls_less_data: bool,
    /// Field `stories_preload`.
    pub stories_preload: bool,
    /// Field `photo_size_max`.
    pub photo_size_max: i32,
    /// Field `video_size_max`.
    pub video_size_max: i64,
    /// Field `file_size_max`.
    pub file_size_max: i64,
    /// Field `video_upload_maxbitrate`.
    pub video_upload_maxbitrate: i32,
    /// Field `small_queue_active_operations_max`.
    pub small_queue_active_operations_max: i32,
    /// Field `large_queue_active_operations_max`.
    pub large_queue_active_operations_max: i32,
}
impl std::fmt::Debug for AutoDownloadSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AutoDownloadSettingsConstructor")
            .field("disabled", &self.disabled)
            .field("video_preload_large", &self.video_preload_large)
            .field("audio_preload_next", &self.audio_preload_next)
            .field("phonecalls_less_data", &self.phonecalls_less_data)
            .field("stories_preload", &self.stories_preload)
            .field("photo_size_max", &self.photo_size_max)
            .field("video_size_max", &self.video_size_max)
            .field("file_size_max", &self.file_size_max)
            .field("video_upload_maxbitrate", &self.video_upload_maxbitrate)
            .field("small_queue_active_operations_max", &self.small_queue_active_operations_max)
            .field("large_queue_active_operations_max", &self.large_queue_active_operations_max)
            .finish()
    }
}
impl AutoDownloadSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbaa57628;
}
impl crate::Serialize for AutoDownloadSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.disabled { 1u32 << 0 } else { 0 } | if self.video_preload_large { 1u32 << 1 } else { 0 } | if self.audio_preload_next { 1u32 << 2 } else { 0 } | if self.phonecalls_less_data { 1u32 << 3 } else { 0 } | if self.stories_preload { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.photo_size_max.serialize(out);
        self.video_size_max.serialize(out);
        self.file_size_max.serialize(out);
        self.video_upload_maxbitrate.serialize(out);
        self.small_queue_active_operations_max.serialize(out);
        self.large_queue_active_operations_max.serialize(out);
    }
}
impl crate::Deserialize for AutoDownloadSettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let disabled = flags & (1u32 << 0) != 0;
        let video_preload_large = flags & (1u32 << 1) != 0;
        let audio_preload_next = flags & (1u32 << 2) != 0;
        let phonecalls_less_data = flags & (1u32 << 3) != 0;
        let stories_preload = flags & (1u32 << 4) != 0;
        let photo_size_max = <i32>::deserialize_depth(input, depth)?;
        let video_size_max = <i64>::deserialize_depth(input, depth)?;
        let file_size_max = <i64>::deserialize_depth(input, depth)?;
        let video_upload_maxbitrate = <i32>::deserialize_depth(input, depth)?;
        let small_queue_active_operations_max = <i32>::deserialize_depth(input, depth)?;
        let large_queue_active_operations_max = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { disabled, video_preload_large, audio_preload_next, phonecalls_less_data, stories_preload, photo_size_max, video_size_max, file_size_max, video_upload_maxbitrate, small_queue_active_operations_max, large_queue_active_operations_max })
    }
}
/// `emojiKeyword` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiKeywordConstructor {
    /// Field `keyword`.
    pub keyword: crate::ByteString,
    /// Field `emoticons`.
    pub emoticons: Vec<crate::ByteString>,
}
impl std::fmt::Debug for EmojiKeywordConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiKeywordConstructor")
            .field("keyword", &format_args!("<redacted>"))
            .field("emoticons", &self.emoticons)
            .finish()
    }
}
impl EmojiKeywordConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd5b3b9f9;
}
impl crate::Serialize for EmojiKeywordConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.keyword.serialize(out);
        self.emoticons.serialize(out);
    }
}
impl crate::Deserialize for EmojiKeywordConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let keyword = <crate::ByteString>::deserialize_depth(input, depth)?;
        let emoticons = <Vec<crate::ByteString>>::deserialize_depth(input, depth)?;
        Ok(Self { keyword, emoticons })
    }
}
/// `emojiKeywordDeleted` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiKeywordDeletedConstructor {
    /// Field `keyword`.
    pub keyword: crate::ByteString,
    /// Field `emoticons`.
    pub emoticons: Vec<crate::ByteString>,
}
impl std::fmt::Debug for EmojiKeywordDeletedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiKeywordDeletedConstructor")
            .field("keyword", &format_args!("<redacted>"))
            .field("emoticons", &self.emoticons)
            .finish()
    }
}
impl EmojiKeywordDeletedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x236df622;
}
impl crate::Serialize for EmojiKeywordDeletedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.keyword.serialize(out);
        self.emoticons.serialize(out);
    }
}
impl crate::Deserialize for EmojiKeywordDeletedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let keyword = <crate::ByteString>::deserialize_depth(input, depth)?;
        let emoticons = <Vec<crate::ByteString>>::deserialize_depth(input, depth)?;
        Ok(Self { keyword, emoticons })
    }
}
/// `emojiKeywordsDifference` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiKeywordsDifferenceConstructor {
    /// Field `lang_code`.
    pub lang_code: crate::ByteString,
    /// Field `from_version`.
    pub from_version: i32,
    /// Field `version`.
    pub version: i32,
    /// Field `keywords`.
    pub keywords: Vec<crate::generated::types::EmojiKeyword>,
}
impl std::fmt::Debug for EmojiKeywordsDifferenceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiKeywordsDifferenceConstructor")
            .field("lang_code", &format_args!("<redacted>"))
            .field("from_version", &self.from_version)
            .field("version", &self.version)
            .field("keywords", &format_args!("<redacted>"))
            .finish()
    }
}
impl EmojiKeywordsDifferenceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5cc761bd;
}
impl crate::Serialize for EmojiKeywordsDifferenceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.lang_code.serialize(out);
        self.from_version.serialize(out);
        self.version.serialize(out);
        self.keywords.serialize(out);
    }
}
impl crate::Deserialize for EmojiKeywordsDifferenceConstructor {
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
        let keywords = <Vec<crate::generated::types::EmojiKeyword>>::deserialize_depth(input, depth)?;
        Ok(Self { lang_code, from_version, version, keywords })
    }
}
/// `emojiURL` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiURLConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for EmojiURLConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiURLConstructor")
            .field("url", &self.url)
            .finish()
    }
}
impl EmojiURLConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa575739d;
}
impl crate::Serialize for EmojiURLConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
    }
}
impl crate::Deserialize for EmojiURLConstructor {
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
/// `emojiLanguage` combinator.
#[derive(Clone, PartialEq)]
pub struct EmojiLanguageConstructor {
    /// Field `lang_code`.
    pub lang_code: crate::ByteString,
}
impl std::fmt::Debug for EmojiLanguageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmojiLanguageConstructor")
            .field("lang_code", &format_args!("<redacted>"))
            .finish()
    }
}
impl EmojiLanguageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb3fb5361;
}
impl crate::Serialize for EmojiLanguageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.lang_code.serialize(out);
    }
}
impl crate::Deserialize for EmojiLanguageConstructor {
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
/// `folder` combinator.
#[derive(Clone, PartialEq)]
pub struct FolderConstructor {
    /// Field `autofill_new_broadcasts`.
    pub autofill_new_broadcasts: bool,
    /// Field `autofill_public_groups`.
    pub autofill_public_groups: bool,
    /// Field `autofill_new_correspondents`.
    pub autofill_new_correspondents: bool,
    /// Field `id`.
    pub id: i32,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `photo`.
    pub photo: Option<crate::generated::types::ChatPhoto>,
}
impl std::fmt::Debug for FolderConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FolderConstructor")
            .field("autofill_new_broadcasts", &self.autofill_new_broadcasts)
            .field("autofill_public_groups", &self.autofill_public_groups)
            .field("autofill_new_correspondents", &self.autofill_new_correspondents)
            .field("id", &self.id)
            .field("title", &self.title)
            .field("photo", &self.photo)
            .finish()
    }
}
impl FolderConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xff544e65;
}
impl crate::Serialize for FolderConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.autofill_new_broadcasts { 1u32 << 0 } else { 0 } | if self.autofill_public_groups { 1u32 << 1 } else { 0 } | if self.autofill_new_correspondents { 1u32 << 2 } else { 0 } | if self.photo.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.title.serialize(out);
        if let Some(v) = &self.photo {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for FolderConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let autofill_new_broadcasts = flags & (1u32 << 0) != 0;
        let autofill_public_groups = flags & (1u32 << 1) != 0;
        let autofill_new_correspondents = flags & (1u32 << 2) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::ChatPhoto>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { autofill_new_broadcasts, autofill_public_groups, autofill_new_correspondents, id, title, photo })
    }
}
/// `inputFolderPeer` combinator.
#[derive(Clone, PartialEq)]
pub struct InputFolderPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `folder_id`.
    pub folder_id: i32,
}
impl std::fmt::Debug for InputFolderPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputFolderPeerConstructor")
            .field("peer", &self.peer)
            .field("folder_id", &self.folder_id)
            .finish()
    }
}
impl InputFolderPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfbd2c296;
}
impl crate::Serialize for InputFolderPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.folder_id.serialize(out);
    }
}
impl crate::Deserialize for InputFolderPeerConstructor {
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
        let folder_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, folder_id })
    }
}
/// `folderPeer` combinator.
#[derive(Clone, PartialEq)]
pub struct FolderPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `folder_id`.
    pub folder_id: i32,
}
impl std::fmt::Debug for FolderPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FolderPeerConstructor")
            .field("peer", &self.peer)
            .field("folder_id", &self.folder_id)
            .finish()
    }
}
impl FolderPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe9baa668;
}
impl crate::Serialize for FolderPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.folder_id.serialize(out);
    }
}
impl crate::Deserialize for FolderPeerConstructor {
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
        let folder_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, folder_id })
    }
}
/// Fields sharing bit 2 of `flags` in `urlAuthResultRequest`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct UrlAuthResultRequestConstructorFlags2 {
    /// Field `browser`.
    pub browser: crate::ByteString,
    /// Field `platform`.
    pub platform: crate::ByteString,
    /// Field `ip`.
    pub ip: crate::ByteString,
    /// Field `region`.
    pub region: crate::ByteString,
}
impl std::fmt::Debug for UrlAuthResultRequestConstructorFlags2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UrlAuthResultRequestConstructorFlags2")
            .field("browser", &self.browser)
            .field("platform", &self.platform)
            .field("ip", &self.ip)
            .field("region", &self.region)
            .finish()
    }
}
/// `urlAuthResultRequest` combinator.
#[derive(Clone, PartialEq)]
pub struct UrlAuthResultRequestConstructor {
    /// Field `request_write_access`.
    pub request_write_access: bool,
    /// Field `request_phone_number`.
    pub request_phone_number: bool,
    /// Field `match_codes_first`.
    pub match_codes_first: bool,
    /// Field `is_app`.
    pub is_app: bool,
    /// Field `bot`.
    pub bot: crate::generated::types::User,
    /// Field `domain`.
    pub domain: crate::ByteString,
    /// Shared-bit group for bit 2 of `flags`.
    pub flags_bit2: Option<UrlAuthResultRequestConstructorFlags2>,
    /// Field `match_codes`.
    pub match_codes: Option<Vec<crate::ByteString>>,
    /// Field `user_id_hint`.
    pub user_id_hint: Option<i64>,
    /// Field `verified_app_name`.
    pub verified_app_name: Option<crate::ByteString>,
}
impl std::fmt::Debug for UrlAuthResultRequestConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UrlAuthResultRequestConstructor")
            .field("request_write_access", &self.request_write_access)
            .field("request_phone_number", &self.request_phone_number)
            .field("match_codes_first", &format_args!("<redacted>"))
            .field("is_app", &self.is_app)
            .field("bot", &self.bot)
            .field("domain", &self.domain)
            .field("flags_bit2", &self.flags_bit2)
            .field("match_codes", &format_args!("<redacted>"))
            .field("user_id_hint", &self.user_id_hint)
            .field("verified_app_name", &self.verified_app_name)
            .finish()
    }
}
impl UrlAuthResultRequestConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3cd623ec;
}
impl crate::Serialize for UrlAuthResultRequestConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.request_write_access { 1u32 << 0 } else { 0 } | if self.request_phone_number { 1u32 << 1 } else { 0 } | if self.match_codes_first { 1u32 << 5 } else { 0 } | if self.is_app { 1u32 << 6 } else { 0 } | if self.flags_bit2.is_some() { 1u32 << 2 } else { 0 } | if self.match_codes.is_some() { 1u32 << 3 } else { 0 } | if self.user_id_hint.is_some() { 1u32 << 4 } else { 0 } | if self.verified_app_name.is_some() { 1u32 << 7 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.bot.serialize(out);
        self.domain.serialize(out);
        if let Some(g) = &self.flags_bit2 {
            g.browser.serialize(out);
        }
        if let Some(g) = &self.flags_bit2 {
            g.platform.serialize(out);
        }
        if let Some(g) = &self.flags_bit2 {
            g.ip.serialize(out);
        }
        if let Some(g) = &self.flags_bit2 {
            g.region.serialize(out);
        }
        if let Some(v) = &self.match_codes {
            v.serialize(out);
        }
        if let Some(v) = &self.user_id_hint {
            v.serialize(out);
        }
        if let Some(v) = &self.verified_app_name {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UrlAuthResultRequestConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let request_write_access = flags & (1u32 << 0) != 0;
        let request_phone_number = flags & (1u32 << 1) != 0;
        let match_codes_first = flags & (1u32 << 5) != 0;
        let is_app = flags & (1u32 << 6) != 0;
        let bot = <crate::generated::types::User>::deserialize_depth(input, depth)?;
        let domain = <crate::ByteString>::deserialize_depth(input, depth)?;
        let browser = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let platform = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let ip = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let region = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let match_codes = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::ByteString>>::deserialize_depth(input, depth)?) } else { None };
        let user_id_hint = if flags & (1u32 << 4) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let verified_app_name = if flags & (1u32 << 7) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { request_write_access, request_phone_number, match_codes_first, is_app, bot, domain, flags_bit2: match (browser, platform, ip, region) { (Some(browser), Some(platform), Some(ip), Some(region)) => Some(UrlAuthResultRequestConstructorFlags2 { browser, platform, ip, region }), _ => None }, match_codes, user_id_hint, verified_app_name })
    }
}
/// `urlAuthResultAccepted` combinator.
#[derive(Clone, PartialEq)]
pub struct UrlAuthResultAcceptedConstructor {
    /// Field `url`.
    pub url: Option<crate::ByteString>,
}
impl std::fmt::Debug for UrlAuthResultAcceptedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UrlAuthResultAcceptedConstructor")
            .field("url", &self.url)
            .finish()
    }
}
impl UrlAuthResultAcceptedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x623a8fa0;
}
impl crate::Serialize for UrlAuthResultAcceptedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.url.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.url {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for UrlAuthResultAcceptedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let url = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { url })
    }
}
/// `urlAuthResultDefault` combinator.
#[derive(Clone, PartialEq)]
pub struct UrlAuthResultDefaultConstructor {
}
impl std::fmt::Debug for UrlAuthResultDefaultConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UrlAuthResultDefaultConstructor")
            .finish()
    }
}
impl UrlAuthResultDefaultConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa9d6db1f;
}
impl crate::Serialize for UrlAuthResultDefaultConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for UrlAuthResultDefaultConstructor {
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
/// `channelLocationEmpty` combinator.
#[derive(Clone, PartialEq)]
pub struct ChannelLocationEmptyConstructor {
}
impl std::fmt::Debug for ChannelLocationEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelLocationEmptyConstructor")
            .finish()
    }
}
impl ChannelLocationEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbfb5ad8b;
}
impl crate::Serialize for ChannelLocationEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ChannelLocationEmptyConstructor {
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
/// `channelLocation` combinator.
#[derive(Clone, PartialEq)]
pub struct ChannelLocationConstructor {
    /// Field `geo_point`.
    pub geo_point: crate::generated::types::GeoPoint,
    /// Field `address`.
    pub address: crate::ByteString,
}
impl std::fmt::Debug for ChannelLocationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelLocationConstructor")
            .field("geo_point", &self.geo_point)
            .field("address", &self.address)
            .finish()
    }
}
impl ChannelLocationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x209b82db;
}
impl crate::Serialize for ChannelLocationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.geo_point.serialize(out);
        self.address.serialize(out);
    }
}
impl crate::Deserialize for ChannelLocationConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let geo_point = <crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?;
        let address = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { geo_point, address })
    }
}
/// `peerLocated` combinator.
#[derive(Clone, PartialEq)]
pub struct PeerLocatedConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `expires`.
    pub expires: i32,
    /// Field `distance`.
    pub distance: i32,
}
impl std::fmt::Debug for PeerLocatedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeerLocatedConstructor")
            .field("peer", &self.peer)
            .field("expires", &self.expires)
            .field("distance", &self.distance)
            .finish()
    }
}
impl PeerLocatedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xca461b5d;
}
impl crate::Serialize for PeerLocatedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.expires.serialize(out);
        self.distance.serialize(out);
    }
}
impl crate::Deserialize for PeerLocatedConstructor {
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
        let expires = <i32>::deserialize_depth(input, depth)?;
        let distance = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { peer, expires, distance })
    }
}
/// `peerSelfLocated` combinator.
#[derive(Clone, PartialEq)]
pub struct PeerSelfLocatedConstructor {
    /// Field `expires`.
    pub expires: i32,
}
impl std::fmt::Debug for PeerSelfLocatedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeerSelfLocatedConstructor")
            .field("expires", &self.expires)
            .finish()
    }
}
impl PeerSelfLocatedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf8ec284b;
}
impl crate::Serialize for PeerSelfLocatedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.expires.serialize(out);
    }
}
impl crate::Deserialize for PeerSelfLocatedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let expires = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { expires })
    }
}
/// `restrictionReason` combinator.
#[derive(Clone, PartialEq)]
pub struct RestrictionReasonConstructor {
    /// Field `platform`.
    pub platform: crate::ByteString,
    /// Field `reason`.
    pub reason: crate::ByteString,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for RestrictionReasonConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RestrictionReasonConstructor")
            .field("platform", &self.platform)
            .field("reason", &self.reason)
            .field("text", &self.text)
            .finish()
    }
}
impl RestrictionReasonConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd072acb4;
}
impl crate::Serialize for RestrictionReasonConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.platform.serialize(out);
        self.reason.serialize(out);
        self.text.serialize(out);
    }
}
impl crate::Deserialize for RestrictionReasonConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let platform = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reason = <crate::ByteString>::deserialize_depth(input, depth)?;
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { platform, reason, text })
    }
}
/// `inputTheme` combinator.
#[derive(Clone, PartialEq)]
pub struct InputThemeConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputThemeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputThemeConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl InputThemeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3c5693e9;
}
impl crate::Serialize for InputThemeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputThemeConstructor {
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
/// `inputThemeSlug` combinator.
#[derive(Clone, PartialEq)]
pub struct InputThemeSlugConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
}
impl std::fmt::Debug for InputThemeSlugConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputThemeSlugConstructor")
            .field("slug", &self.slug)
            .finish()
    }
}
impl InputThemeSlugConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf5890df1;
}
impl crate::Serialize for InputThemeSlugConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.slug.serialize(out);
    }
}
impl crate::Deserialize for InputThemeSlugConstructor {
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
/// `theme` combinator.
#[derive(Clone, PartialEq)]
pub struct ThemeConstructor {
    /// Field `creator`.
    pub creator: bool,
    /// Field `default`.
    pub default: bool,
    /// Field `for_chat`.
    pub for_chat: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `slug`.
    pub slug: crate::ByteString,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `document`.
    pub document: Option<crate::generated::types::Document>,
    /// Field `settings`.
    pub settings: Option<Vec<crate::generated::types::ThemeSettings>>,
    /// Field `emoticon`.
    pub emoticon: Option<crate::ByteString>,
    /// Field `installs_count`.
    pub installs_count: Option<i32>,
}
impl std::fmt::Debug for ThemeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ThemeConstructor")
            .field("creator", &self.creator)
            .field("default", &self.default)
            .field("for_chat", &self.for_chat)
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("slug", &self.slug)
            .field("title", &self.title)
            .field("document", &self.document)
            .field("settings", &self.settings)
            .field("emoticon", &self.emoticon)
            .field("installs_count", &self.installs_count)
            .finish()
    }
}
impl ThemeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa00e67d6;
}
impl crate::Serialize for ThemeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.creator { 1u32 << 0 } else { 0 } | if self.default { 1u32 << 1 } else { 0 } | if self.for_chat { 1u32 << 5 } else { 0 } | if self.document.is_some() { 1u32 << 2 } else { 0 } | if self.settings.is_some() { 1u32 << 3 } else { 0 } | if self.emoticon.is_some() { 1u32 << 6 } else { 0 } | if self.installs_count.is_some() { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.slug.serialize(out);
        self.title.serialize(out);
        if let Some(v) = &self.document {
            v.serialize(out);
        }
        if let Some(v) = &self.settings {
            v.serialize(out);
        }
        if let Some(v) = &self.emoticon {
            v.serialize(out);
        }
        if let Some(v) = &self.installs_count {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ThemeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let creator = flags & (1u32 << 0) != 0;
        let default = flags & (1u32 << 1) != 0;
        let for_chat = flags & (1u32 << 5) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let slug = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let document = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        let settings = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::generated::types::ThemeSettings>>::deserialize_depth(input, depth)?) } else { None };
        let emoticon = if flags & (1u32 << 6) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let installs_count = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { creator, default, for_chat, id, access_hash, slug, title, document, settings, emoticon, installs_count })
    }
}
/// `baseThemeClassic` combinator.
#[derive(Clone, PartialEq)]
pub struct BaseThemeClassicConstructor {
}
impl std::fmt::Debug for BaseThemeClassicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaseThemeClassicConstructor")
            .finish()
    }
}
impl BaseThemeClassicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc3a12462;
}
impl crate::Serialize for BaseThemeClassicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BaseThemeClassicConstructor {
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
/// `baseThemeDay` combinator.
#[derive(Clone, PartialEq)]
pub struct BaseThemeDayConstructor {
}
impl std::fmt::Debug for BaseThemeDayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaseThemeDayConstructor")
            .finish()
    }
}
impl BaseThemeDayConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfbd81688;
}
impl crate::Serialize for BaseThemeDayConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BaseThemeDayConstructor {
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
/// `baseThemeNight` combinator.
#[derive(Clone, PartialEq)]
pub struct BaseThemeNightConstructor {
}
impl std::fmt::Debug for BaseThemeNightConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaseThemeNightConstructor")
            .finish()
    }
}
impl BaseThemeNightConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb7b31ea8;
}
impl crate::Serialize for BaseThemeNightConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BaseThemeNightConstructor {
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
/// `baseThemeTinted` combinator.
#[derive(Clone, PartialEq)]
pub struct BaseThemeTintedConstructor {
}
impl std::fmt::Debug for BaseThemeTintedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaseThemeTintedConstructor")
            .finish()
    }
}
impl BaseThemeTintedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6d5f77ee;
}
impl crate::Serialize for BaseThemeTintedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BaseThemeTintedConstructor {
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
/// `baseThemeArctic` combinator.
#[derive(Clone, PartialEq)]
pub struct BaseThemeArcticConstructor {
}
impl std::fmt::Debug for BaseThemeArcticConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaseThemeArcticConstructor")
            .finish()
    }
}
impl BaseThemeArcticConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5b11125a;
}
impl crate::Serialize for BaseThemeArcticConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for BaseThemeArcticConstructor {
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
/// Fields sharing bit 1 of `flags` in `inputThemeSettings`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct InputThemeSettingsConstructorFlags1 {
    /// Field `wallpaper`.
    pub wallpaper: crate::generated::types::InputWallPaper,
    /// Field `wallpaper_settings`.
    pub wallpaper_settings: crate::generated::types::WallPaperSettings,
}
impl std::fmt::Debug for InputThemeSettingsConstructorFlags1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputThemeSettingsConstructorFlags1")
            .field("wallpaper", &self.wallpaper)
            .field("wallpaper_settings", &self.wallpaper_settings)
            .finish()
    }
}
/// `inputThemeSettings` combinator.
#[derive(Clone, PartialEq)]
pub struct InputThemeSettingsConstructor {
    /// Field `message_colors_animated`.
    pub message_colors_animated: bool,
    /// Field `base_theme`.
    pub base_theme: crate::generated::types::BaseTheme,
    /// Field `accent_color`.
    pub accent_color: i32,
    /// Field `outbox_accent_color`.
    pub outbox_accent_color: Option<i32>,
    /// Field `message_colors`.
    pub message_colors: Option<Vec<i32>>,
    /// Shared-bit group for bit 1 of `flags`.
    pub flags_bit1: Option<InputThemeSettingsConstructorFlags1>,
}
impl std::fmt::Debug for InputThemeSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputThemeSettingsConstructor")
            .field("message_colors_animated", &self.message_colors_animated)
            .field("base_theme", &self.base_theme)
            .field("accent_color", &self.accent_color)
            .field("outbox_accent_color", &self.outbox_accent_color)
            .field("message_colors", &self.message_colors)
            .field("flags_bit1", &self.flags_bit1)
            .finish()
    }
}
impl InputThemeSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8fde504f;
}
impl crate::Serialize for InputThemeSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.message_colors_animated { 1u32 << 2 } else { 0 } | if self.outbox_accent_color.is_some() { 1u32 << 3 } else { 0 } | if self.message_colors.is_some() { 1u32 << 0 } else { 0 } | if self.flags_bit1.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.base_theme.serialize(out);
        self.accent_color.serialize(out);
        if let Some(v) = &self.outbox_accent_color {
            v.serialize(out);
        }
        if let Some(v) = &self.message_colors {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit1 {
            g.wallpaper.serialize(out);
        }
        if let Some(g) = &self.flags_bit1 {
            g.wallpaper_settings.serialize(out);
        }
    }
}
impl crate::Deserialize for InputThemeSettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let message_colors_animated = flags & (1u32 << 2) != 0;
        let base_theme = <crate::generated::types::BaseTheme>::deserialize_depth(input, depth)?;
        let accent_color = <i32>::deserialize_depth(input, depth)?;
        let outbox_accent_color = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let message_colors = if flags & (1u32 << 0) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        let wallpaper = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::InputWallPaper>::deserialize_depth(input, depth)?) } else { None };
        let wallpaper_settings = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::WallPaperSettings>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { message_colors_animated, base_theme, accent_color, outbox_accent_color, message_colors, flags_bit1: match (wallpaper, wallpaper_settings) { (Some(wallpaper), Some(wallpaper_settings)) => Some(InputThemeSettingsConstructorFlags1 { wallpaper, wallpaper_settings }), _ => None } })
    }
}
/// `themeSettings` combinator.
#[derive(Clone, PartialEq)]
pub struct ThemeSettingsConstructor {
    /// Field `message_colors_animated`.
    pub message_colors_animated: bool,
    /// Field `base_theme`.
    pub base_theme: crate::generated::types::BaseTheme,
    /// Field `accent_color`.
    pub accent_color: i32,
    /// Field `outbox_accent_color`.
    pub outbox_accent_color: Option<i32>,
    /// Field `message_colors`.
    pub message_colors: Option<Vec<i32>>,
    /// Field `wallpaper`.
    pub wallpaper: Option<crate::generated::types::WallPaper>,
}
impl std::fmt::Debug for ThemeSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ThemeSettingsConstructor")
            .field("message_colors_animated", &self.message_colors_animated)
            .field("base_theme", &self.base_theme)
            .field("accent_color", &self.accent_color)
            .field("outbox_accent_color", &self.outbox_accent_color)
            .field("message_colors", &self.message_colors)
            .field("wallpaper", &self.wallpaper)
            .finish()
    }
}
impl ThemeSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfa58b6d4;
}
impl crate::Serialize for ThemeSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.message_colors_animated { 1u32 << 2 } else { 0 } | if self.outbox_accent_color.is_some() { 1u32 << 3 } else { 0 } | if self.message_colors.is_some() { 1u32 << 0 } else { 0 } | if self.wallpaper.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.base_theme.serialize(out);
        self.accent_color.serialize(out);
        if let Some(v) = &self.outbox_accent_color {
            v.serialize(out);
        }
        if let Some(v) = &self.message_colors {
            v.serialize(out);
        }
        if let Some(v) = &self.wallpaper {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for ThemeSettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let message_colors_animated = flags & (1u32 << 2) != 0;
        let base_theme = <crate::generated::types::BaseTheme>::deserialize_depth(input, depth)?;
        let accent_color = <i32>::deserialize_depth(input, depth)?;
        let outbox_accent_color = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let message_colors = if flags & (1u32 << 0) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        let wallpaper = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::WallPaper>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { message_colors_animated, base_theme, accent_color, outbox_accent_color, message_colors, wallpaper })
    }
}
/// `webPageAttributeTheme` combinator.
#[derive(Clone, PartialEq)]
pub struct WebPageAttributeThemeConstructor {
    /// Field `documents`.
    pub documents: Option<Vec<crate::generated::types::Document>>,
    /// Field `settings`.
    pub settings: Option<crate::generated::types::ThemeSettings>,
}
impl std::fmt::Debug for WebPageAttributeThemeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageAttributeThemeConstructor")
            .field("documents", &self.documents)
            .field("settings", &self.settings)
            .finish()
    }
}
impl WebPageAttributeThemeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x54b56617;
}
impl crate::Serialize for WebPageAttributeThemeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.documents.is_some() { 1u32 << 0 } else { 0 } | if self.settings.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.documents {
            v.serialize(out);
        }
        if let Some(v) = &self.settings {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for WebPageAttributeThemeConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let documents = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::Document>>::deserialize_depth(input, depth)?) } else { None };
        let settings = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ThemeSettings>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { documents, settings })
    }
}
/// `webPageAttributeStory` combinator.
#[derive(Clone, PartialEq)]
pub struct WebPageAttributeStoryConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `id`.
    pub id: i32,
    /// Field `story`.
    pub story: Option<crate::generated::types::StoryItem>,
}
impl std::fmt::Debug for WebPageAttributeStoryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageAttributeStoryConstructor")
            .field("peer", &self.peer)
            .field("id", &self.id)
            .field("story", &self.story)
            .finish()
    }
}
impl WebPageAttributeStoryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2e94c3e7;
}
impl crate::Serialize for WebPageAttributeStoryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.story.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.id.serialize(out);
        if let Some(v) = &self.story {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for WebPageAttributeStoryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let id = <i32>::deserialize_depth(input, depth)?;
        let story = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::StoryItem>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { peer, id, story })
    }
}
/// `webPageAttributeStickerSet` combinator.
#[derive(Clone, PartialEq)]
pub struct WebPageAttributeStickerSetConstructor {
    /// Field `emojis`.
    pub emojis: bool,
    /// Field `text_color`.
    pub text_color: bool,
    /// Field `stickers`.
    pub stickers: Vec<crate::generated::types::Document>,
}
impl std::fmt::Debug for WebPageAttributeStickerSetConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageAttributeStickerSetConstructor")
            .field("emojis", &self.emojis)
            .field("text_color", &self.text_color)
            .field("stickers", &self.stickers)
            .finish()
    }
}
impl WebPageAttributeStickerSetConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x50cc03d3;
}
impl crate::Serialize for WebPageAttributeStickerSetConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.emojis { 1u32 << 0 } else { 0 } | if self.text_color { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.stickers.serialize(out);
    }
}
impl crate::Deserialize for WebPageAttributeStickerSetConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let emojis = flags & (1u32 << 0) != 0;
        let text_color = flags & (1u32 << 1) != 0;
        let stickers = <Vec<crate::generated::types::Document>>::deserialize_depth(input, depth)?;
        Ok(Self { emojis, text_color, stickers })
    }
}
/// `webPageAttributeUniqueStarGift` combinator.
#[derive(Clone, PartialEq)]
pub struct WebPageAttributeUniqueStarGiftConstructor {
    /// Field `gift`.
    pub gift: crate::generated::types::StarGift,
}
impl std::fmt::Debug for WebPageAttributeUniqueStarGiftConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageAttributeUniqueStarGiftConstructor")
            .field("gift", &self.gift)
            .finish()
    }
}
impl WebPageAttributeUniqueStarGiftConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcf6f6db8;
}
impl crate::Serialize for WebPageAttributeUniqueStarGiftConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.gift.serialize(out);
    }
}
impl crate::Deserialize for WebPageAttributeUniqueStarGiftConstructor {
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
        Ok(Self { gift })
    }
}
/// `webPageAttributeStarGiftCollection` combinator.
#[derive(Clone, PartialEq)]
pub struct WebPageAttributeStarGiftCollectionConstructor {
    /// Field `icons`.
    pub icons: Vec<crate::generated::types::Document>,
}
impl std::fmt::Debug for WebPageAttributeStarGiftCollectionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageAttributeStarGiftCollectionConstructor")
            .field("icons", &self.icons)
            .finish()
    }
}
impl WebPageAttributeStarGiftCollectionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x31cad303;
}
impl crate::Serialize for WebPageAttributeStarGiftCollectionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.icons.serialize(out);
    }
}
impl crate::Deserialize for WebPageAttributeStarGiftCollectionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let icons = <Vec<crate::generated::types::Document>>::deserialize_depth(input, depth)?;
        Ok(Self { icons })
    }
}
/// `webPageAttributeStarGiftAuction` combinator.
#[derive(Clone, PartialEq)]
pub struct WebPageAttributeStarGiftAuctionConstructor {
    /// Field `gift`.
    pub gift: crate::generated::types::StarGift,
    /// Field `end_date`.
    pub end_date: i32,
}
impl std::fmt::Debug for WebPageAttributeStarGiftAuctionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageAttributeStarGiftAuctionConstructor")
            .field("gift", &self.gift)
            .field("end_date", &self.end_date)
            .finish()
    }
}
impl WebPageAttributeStarGiftAuctionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x01c641c2;
}
impl crate::Serialize for WebPageAttributeStarGiftAuctionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.gift.serialize(out);
        self.end_date.serialize(out);
    }
}
impl crate::Deserialize for WebPageAttributeStarGiftAuctionConstructor {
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
        let end_date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { gift, end_date })
    }
}
/// `webPageAttributeAiComposeTone` combinator.
#[derive(Clone, PartialEq)]
pub struct WebPageAttributeAiComposeToneConstructor {
    /// Field `emoji_id`.
    pub emoji_id: i64,
}
impl std::fmt::Debug for WebPageAttributeAiComposeToneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageAttributeAiComposeToneConstructor")
            .field("emoji_id", &self.emoji_id)
            .finish()
    }
}
impl WebPageAttributeAiComposeToneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7781fe18;
}
impl crate::Serialize for WebPageAttributeAiComposeToneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.emoji_id.serialize(out);
    }
}
impl crate::Deserialize for WebPageAttributeAiComposeToneConstructor {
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
        Ok(Self { emoji_id })
    }
}
/// `bankCardOpenUrl` combinator.
#[derive(Clone, PartialEq)]
pub struct BankCardOpenUrlConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `name`.
    pub name: crate::ByteString,
}
impl std::fmt::Debug for BankCardOpenUrlConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BankCardOpenUrlConstructor")
            .field("url", &self.url)
            .field("name", &self.name)
            .finish()
    }
}
impl BankCardOpenUrlConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf568028a;
}
impl crate::Serialize for BankCardOpenUrlConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.url.serialize(out);
        self.name.serialize(out);
    }
}
impl crate::Deserialize for BankCardOpenUrlConstructor {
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
        let name = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { url, name })
    }
}
/// `dialogFilter` combinator.
#[derive(Clone, PartialEq)]
pub struct DialogFilterConstructor {
    /// Field `contacts`.
    pub contacts: bool,
    /// Field `non_contacts`.
    pub non_contacts: bool,
    /// Field `groups`.
    pub groups: bool,
    /// Field `broadcasts`.
    pub broadcasts: bool,
    /// Field `bots`.
    pub bots: bool,
    /// Field `exclude_muted`.
    pub exclude_muted: bool,
    /// Field `exclude_read`.
    pub exclude_read: bool,
    /// Field `exclude_archived`.
    pub exclude_archived: bool,
    /// Field `title_noanimate`.
    pub title_noanimate: bool,
    /// Field `id`.
    pub id: i32,
    /// Field `title`.
    pub title: crate::generated::types::TextWithEntities,
    /// Field `emoticon`.
    pub emoticon: Option<crate::ByteString>,
    /// Field `color`.
    pub color: Option<i32>,
    /// Field `pinned_peers`.
    pub pinned_peers: Vec<crate::generated::types::InputPeer>,
    /// Field `include_peers`.
    pub include_peers: Vec<crate::generated::types::InputPeer>,
    /// Field `exclude_peers`.
    pub exclude_peers: Vec<crate::generated::types::InputPeer>,
}
impl std::fmt::Debug for DialogFilterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DialogFilterConstructor")
            .field("contacts", &self.contacts)
            .field("non_contacts", &self.non_contacts)
            .field("groups", &self.groups)
            .field("broadcasts", &self.broadcasts)
            .field("bots", &self.bots)
            .field("exclude_muted", &self.exclude_muted)
            .field("exclude_read", &self.exclude_read)
            .field("exclude_archived", &self.exclude_archived)
            .field("title_noanimate", &self.title_noanimate)
            .field("id", &self.id)
            .field("title", &self.title)
            .field("emoticon", &self.emoticon)
            .field("color", &self.color)
            .field("pinned_peers", &self.pinned_peers)
            .field("include_peers", &self.include_peers)
            .field("exclude_peers", &self.exclude_peers)
            .finish()
    }
}
impl DialogFilterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xaa472651;
}
impl crate::Serialize for DialogFilterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.contacts { 1u32 << 0 } else { 0 } | if self.non_contacts { 1u32 << 1 } else { 0 } | if self.groups { 1u32 << 2 } else { 0 } | if self.broadcasts { 1u32 << 3 } else { 0 } | if self.bots { 1u32 << 4 } else { 0 } | if self.exclude_muted { 1u32 << 11 } else { 0 } | if self.exclude_read { 1u32 << 12 } else { 0 } | if self.exclude_archived { 1u32 << 13 } else { 0 } | if self.title_noanimate { 1u32 << 28 } else { 0 } | if self.emoticon.is_some() { 1u32 << 25 } else { 0 } | if self.color.is_some() { 1u32 << 27 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.title.serialize(out);
        if let Some(v) = &self.emoticon {
            v.serialize(out);
        }
        if let Some(v) = &self.color {
            v.serialize(out);
        }
        self.pinned_peers.serialize(out);
        self.include_peers.serialize(out);
        self.exclude_peers.serialize(out);
    }
}
impl crate::Deserialize for DialogFilterConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        if flags & !0x1a00381f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x1a00381f)); }
        let contacts = flags & (1u32 << 0) != 0;
        let non_contacts = flags & (1u32 << 1) != 0;
        let groups = flags & (1u32 << 2) != 0;
        let broadcasts = flags & (1u32 << 3) != 0;
        let bots = flags & (1u32 << 4) != 0;
        let exclude_muted = flags & (1u32 << 11) != 0;
        let exclude_read = flags & (1u32 << 12) != 0;
        let exclude_archived = flags & (1u32 << 13) != 0;
        let title_noanimate = flags & (1u32 << 28) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let title = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let emoticon = if flags & (1u32 << 25) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let color = if flags & (1u32 << 27) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let pinned_peers = <Vec<crate::generated::types::InputPeer>>::deserialize_depth(input, depth)?;
        let include_peers = <Vec<crate::generated::types::InputPeer>>::deserialize_depth(input, depth)?;
        let exclude_peers = <Vec<crate::generated::types::InputPeer>>::deserialize_depth(input, depth)?;
        Ok(Self { contacts, non_contacts, groups, broadcasts, bots, exclude_muted, exclude_read, exclude_archived, title_noanimate, id, title, emoticon, color, pinned_peers, include_peers, exclude_peers })
    }
}
/// `dialogFilterDefault` combinator.
#[derive(Clone, PartialEq)]
pub struct DialogFilterDefaultConstructor {
}
impl std::fmt::Debug for DialogFilterDefaultConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DialogFilterDefaultConstructor")
            .finish()
    }
}
impl DialogFilterDefaultConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x363293ae;
}
impl crate::Serialize for DialogFilterDefaultConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for DialogFilterDefaultConstructor {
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
/// `dialogFilterChatlist` combinator.
#[derive(Clone, PartialEq)]
pub struct DialogFilterChatlistConstructor {
    /// Field `has_my_invites`.
    pub has_my_invites: bool,
    /// Field `title_noanimate`.
    pub title_noanimate: bool,
    /// Field `id`.
    pub id: i32,
    /// Field `title`.
    pub title: crate::generated::types::TextWithEntities,
    /// Field `emoticon`.
    pub emoticon: Option<crate::ByteString>,
    /// Field `color`.
    pub color: Option<i32>,
    /// Field `pinned_peers`.
    pub pinned_peers: Vec<crate::generated::types::InputPeer>,
    /// Field `include_peers`.
    pub include_peers: Vec<crate::generated::types::InputPeer>,
}
impl std::fmt::Debug for DialogFilterChatlistConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DialogFilterChatlistConstructor")
            .field("has_my_invites", &self.has_my_invites)
            .field("title_noanimate", &self.title_noanimate)
            .field("id", &self.id)
            .field("title", &self.title)
            .field("emoticon", &self.emoticon)
            .field("color", &self.color)
            .field("pinned_peers", &self.pinned_peers)
            .field("include_peers", &self.include_peers)
            .finish()
    }
}
impl DialogFilterChatlistConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x96537bd7;
}
impl crate::Serialize for DialogFilterChatlistConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.has_my_invites { 1u32 << 26 } else { 0 } | if self.title_noanimate { 1u32 << 28 } else { 0 } | if self.emoticon.is_some() { 1u32 << 25 } else { 0 } | if self.color.is_some() { 1u32 << 27 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.title.serialize(out);
        if let Some(v) = &self.emoticon {
            v.serialize(out);
        }
        if let Some(v) = &self.color {
            v.serialize(out);
        }
        self.pinned_peers.serialize(out);
        self.include_peers.serialize(out);
    }
}
impl crate::Deserialize for DialogFilterChatlistConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        if flags & !0x1e000000 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x1e000000)); }
        let has_my_invites = flags & (1u32 << 26) != 0;
        let title_noanimate = flags & (1u32 << 28) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let title = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let emoticon = if flags & (1u32 << 25) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let color = if flags & (1u32 << 27) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let pinned_peers = <Vec<crate::generated::types::InputPeer>>::deserialize_depth(input, depth)?;
        let include_peers = <Vec<crate::generated::types::InputPeer>>::deserialize_depth(input, depth)?;
        Ok(Self { has_my_invites, title_noanimate, id, title, emoticon, color, pinned_peers, include_peers })
    }
}
/// `dialogFilterSuggested` combinator.
#[derive(Clone, PartialEq)]
pub struct DialogFilterSuggestedConstructor {
    /// Field `filter`.
    pub filter: crate::generated::types::DialogFilter,
    /// Field `description`.
    pub description: crate::ByteString,
}
impl std::fmt::Debug for DialogFilterSuggestedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DialogFilterSuggestedConstructor")
            .field("filter", &self.filter)
            .field("description", &self.description)
            .finish()
    }
}
impl DialogFilterSuggestedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x77744d4a;
}
impl crate::Serialize for DialogFilterSuggestedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.filter.serialize(out);
        self.description.serialize(out);
    }
}
impl crate::Deserialize for DialogFilterSuggestedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let filter = <crate::generated::types::DialogFilter>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { filter, description })
    }
}
/// `statsDateRangeDays` combinator.
#[derive(Clone, PartialEq)]
pub struct StatsDateRangeDaysConstructor {
    /// Field `min_date`.
    pub min_date: i32,
    /// Field `max_date`.
    pub max_date: i32,
}
impl std::fmt::Debug for StatsDateRangeDaysConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatsDateRangeDaysConstructor")
            .field("min_date", &self.min_date)
            .field("max_date", &self.max_date)
            .finish()
    }
}
impl StatsDateRangeDaysConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb637edaf;
}
impl crate::Serialize for StatsDateRangeDaysConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.min_date.serialize(out);
        self.max_date.serialize(out);
    }
}
impl crate::Deserialize for StatsDateRangeDaysConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let min_date = <i32>::deserialize_depth(input, depth)?;
        let max_date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { min_date, max_date })
    }
}
/// `statsAbsValueAndPrev` combinator.
#[derive(Clone, PartialEq)]
pub struct StatsAbsValueAndPrevConstructor {
    /// Field `current`.
    pub current: f64,
    /// Field `previous`.
    pub previous: f64,
}
impl std::fmt::Debug for StatsAbsValueAndPrevConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatsAbsValueAndPrevConstructor")
            .field("current", &self.current)
            .field("previous", &self.previous)
            .finish()
    }
}
impl StatsAbsValueAndPrevConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcb43acde;
}
impl crate::Serialize for StatsAbsValueAndPrevConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.current.serialize(out);
        self.previous.serialize(out);
    }
}
impl crate::Deserialize for StatsAbsValueAndPrevConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let current = <f64>::deserialize_depth(input, depth)?;
        let previous = <f64>::deserialize_depth(input, depth)?;
        Ok(Self { current, previous })
    }
}
/// `statsPercentValue` combinator.
#[derive(Clone, PartialEq)]
pub struct StatsPercentValueConstructor {
    /// Field `part`.
    pub part: f64,
    /// Field `total`.
    pub total: f64,
}
impl std::fmt::Debug for StatsPercentValueConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatsPercentValueConstructor")
            .field("part", &self.part)
            .field("total", &self.total)
            .finish()
    }
}
impl StatsPercentValueConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcbce2fe0;
}
impl crate::Serialize for StatsPercentValueConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.part.serialize(out);
        self.total.serialize(out);
    }
}
impl crate::Deserialize for StatsPercentValueConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let part = <f64>::deserialize_depth(input, depth)?;
        let total = <f64>::deserialize_depth(input, depth)?;
        Ok(Self { part, total })
    }
}
/// `statsGraphAsync` combinator.
#[derive(Clone, PartialEq)]
pub struct StatsGraphAsyncConstructor {
    /// Field `token`.
    pub token: crate::ByteString,
}
impl std::fmt::Debug for StatsGraphAsyncConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatsGraphAsyncConstructor")
            .field("token", &format_args!("<redacted>"))
            .finish()
    }
}
impl StatsGraphAsyncConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4a27eb2d;
}
impl crate::Serialize for StatsGraphAsyncConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.token.serialize(out);
    }
}
impl crate::Deserialize for StatsGraphAsyncConstructor {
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
/// `statsGraphError` combinator.
#[derive(Clone, PartialEq)]
pub struct StatsGraphErrorConstructor {
    /// Field `error`.
    pub error: crate::ByteString,
}
impl std::fmt::Debug for StatsGraphErrorConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatsGraphErrorConstructor")
            .field("error", &self.error)
            .finish()
    }
}
impl StatsGraphErrorConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbedc9822;
}
impl crate::Serialize for StatsGraphErrorConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.error.serialize(out);
    }
}
impl crate::Deserialize for StatsGraphErrorConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let error = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { error })
    }
}
/// `statsGraph` combinator.
#[derive(Clone, PartialEq)]
pub struct StatsGraphConstructor {
    /// Field `json`.
    pub json: crate::generated::types::DataJSON,
    /// Field `zoom_token`.
    pub zoom_token: Option<crate::ByteString>,
}
impl std::fmt::Debug for StatsGraphConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatsGraphConstructor")
            .field("json", &self.json)
            .field("zoom_token", &format_args!("<redacted>"))
            .finish()
    }
}
impl StatsGraphConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8ea464b6;
}
impl crate::Serialize for StatsGraphConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.zoom_token.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.json.serialize(out);
        if let Some(v) = &self.zoom_token {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StatsGraphConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let json = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        let zoom_token = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { json, zoom_token })
    }
}
