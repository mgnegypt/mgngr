/// `pageTableCell` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageTableCellConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x000000ff) | if self.header { 1u32 << 0 } else { 0 } | if self.align_center { 1u32 << 3 } else { 0 } | if self.align_right { 1u32 << 4 } else { 0 } | if self.valign_middle { 1u32 << 5 } else { 0 } | if self.valign_bottom { 1u32 << 6 } else { 0 } | if self.text.is_some() { 1u32 << 7 } else { 0 } | if self.colspan.is_some() { 1u32 << 1 } else { 0 } | if self.rowspan.is_some() { 1u32 << 2 } else { 0 };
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
        let _ = &flags;
        let header = flags & (1u32 << 0) != 0;
        let align_center = flags & (1u32 << 3) != 0;
        let align_right = flags & (1u32 << 4) != 0;
        let valign_middle = flags & (1u32 << 5) != 0;
        let valign_bottom = flags & (1u32 << 6) != 0;
        let text = if flags & (1u32 << 7) != 0 { Some(<crate::generated::types::RichText>::deserialize_depth(input, depth)?) } else { None };
        let colspan = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let rowspan = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, header, align_center, align_right, valign_middle, valign_bottom, text, colspan, rowspan })
    }
}
/// `pageTableRow` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageTableRowConstructor {
    /// Field `cells`.
    pub cells: Vec<crate::generated::types::PageTableCell>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PageCaptionConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `credit`.
    pub credit: crate::generated::types::RichText,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PageListItemTextConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PageListItemBlocksConstructor {
    /// Field `blocks`.
    pub blocks: Vec<crate::generated::types::PageBlock>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PageListOrderedItemTextConstructor {
    /// Field `num`.
    pub num: crate::ByteString,
    /// Field `text`.
    pub text: crate::generated::types::RichText,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PageListOrderedItemBlocksConstructor {
    /// Field `num`.
    pub num: crate::ByteString,
    /// Field `blocks`.
    pub blocks: Vec<crate::generated::types::PageBlock>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PageRelatedArticleConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000001f) | if self.title.is_some() { 1u32 << 0 } else { 0 } | if self.description.is_some() { 1u32 << 1 } else { 0 } | if self.photo_id.is_some() { 1u32 << 2 } else { 0 } | if self.author.is_some() { 1u32 << 3 } else { 0 } | if self.published_date.is_some() { 1u32 << 4 } else { 0 };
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
        let _ = &flags;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let webpage_id = <i64>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let photo_id = if flags & (1u32 << 2) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let author = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let published_date = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, url, webpage_id, title, description, photo_id, author, published_date })
    }
}
/// `page` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PageConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000000f) | if self.part { 1u32 << 0 } else { 0 } | if self.rtl { 1u32 << 1 } else { 0 } | if self.v2 { 1u32 << 2 } else { 0 } | if self.views.is_some() { 1u32 << 3 } else { 0 };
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
        let _ = &flags;
        let part = flags & (1u32 << 0) != 0;
        let rtl = flags & (1u32 << 1) != 0;
        let v2 = flags & (1u32 << 2) != 0;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let blocks = <Vec<crate::generated::types::PageBlock>>::deserialize_depth(input, depth)?;
        let photos = <Vec<crate::generated::types::Photo>>::deserialize_depth(input, depth)?;
        let documents = <Vec<crate::generated::types::Document>>::deserialize_depth(input, depth)?;
        let views = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, part, rtl, v2, url, blocks, photos, documents, views })
    }
}
/// `pollAnswer` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PollAnswerConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `text`.
    pub text: crate::generated::types::TextWithEntities,
    /// Field `option`.
    pub option: crate::Bytes,
    /// Field `media`.
    pub media: Option<crate::generated::types::MessageMedia>,
    /// Field `added_by`.
    pub added_by: Option<crate::generated::types::Peer>,
    /// Field `date`.
    pub date: Option<i32>,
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
        let flags_out = (self.flags & !0x00000003) | if self.media.is_some() { 1u32 << 0 } else { 0 } | if self.added_by.is_some() { 1u32 << 1 } else { 0 } | if self.date.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.text.serialize(out);
        self.option.serialize(out);
        if let Some(v) = &self.media {
            v.serialize(out);
        }
        if let Some(v) = &self.added_by {
            v.serialize(out);
        }
        if let Some(v) = &self.date {
            v.serialize(out);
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
        let _ = &flags;
        let text = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let option = <crate::Bytes>::deserialize_depth(input, depth)?;
        let media = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?) } else { None };
        let added_by = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, text, option, media, added_by, date })
    }
}
/// `inputPollAnswer` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPollAnswerConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `text`.
    pub text: crate::generated::types::TextWithEntities,
    /// Field `media`.
    pub media: Option<crate::generated::types::InputMedia>,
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
        let flags_out = (self.flags & !0x00000001) | if self.media.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let text = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let media = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputMedia>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, text, media })
    }
}
/// `poll` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PollConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00001fff) | if self.closed { 1u32 << 0 } else { 0 } | if self.public_voters { 1u32 << 1 } else { 0 } | if self.multiple_choice { 1u32 << 2 } else { 0 } | if self.quiz { 1u32 << 3 } else { 0 } | if self.open_answers { 1u32 << 6 } else { 0 } | if self.revoting_disabled { 1u32 << 7 } else { 0 } | if self.shuffle_answers { 1u32 << 8 } else { 0 } | if self.hide_results_until_close { 1u32 << 9 } else { 0 } | if self.creator { 1u32 << 10 } else { 0 } | if self.subscribers_only { 1u32 << 11 } else { 0 } | if self.close_period.is_some() { 1u32 << 4 } else { 0 } | if self.close_date.is_some() { 1u32 << 5 } else { 0 } | if self.countries_iso2.is_some() { 1u32 << 12 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { id, flags, closed, public_voters, multiple_choice, quiz, open_answers, revoting_disabled, shuffle_answers, hide_results_until_close, creator, subscribers_only, question, answers, close_period, close_date, countries_iso2, hash })
    }
}
/// `pollAnswerVoters` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PollAnswerVotersConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `chosen`.
    pub chosen: bool,
    /// Field `correct`.
    pub correct: bool,
    /// Field `option`.
    pub option: crate::Bytes,
    /// Field `voters`.
    pub voters: Option<i32>,
    /// Field `recent_voters`.
    pub recent_voters: Option<Vec<crate::generated::types::Peer>>,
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
        let flags_out = (self.flags & !0x00000007) | if self.chosen { 1u32 << 0 } else { 0 } | if self.correct { 1u32 << 1 } else { 0 } | if self.voters.is_some() { 1u32 << 2 } else { 0 } | if self.recent_voters.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.option.serialize(out);
        if let Some(v) = &self.voters {
            v.serialize(out);
        }
        if let Some(v) = &self.recent_voters {
            v.serialize(out);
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
        let _ = &flags;
        let chosen = flags & (1u32 << 0) != 0;
        let correct = flags & (1u32 << 1) != 0;
        let option = <crate::Bytes>::deserialize_depth(input, depth)?;
        let voters = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let recent_voters = if flags & (1u32 << 2) != 0 { Some(<Vec<crate::generated::types::Peer>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, chosen, correct, option, voters, recent_voters })
    }
}
/// `pollResults` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PollResultsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
    /// Field `solution`.
    pub solution: Option<crate::ByteString>,
    /// Field `solution_entities`.
    pub solution_entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `solution_media`.
    pub solution_media: Option<crate::generated::types::MessageMedia>,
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
        let flags_out = (self.flags & !0x000000ff) | if self.min { 1u32 << 0 } else { 0 } | if self.has_unread_votes { 1u32 << 6 } else { 0 } | if self.can_view_stats { 1u32 << 7 } else { 0 } | if self.results.is_some() { 1u32 << 1 } else { 0 } | if self.total_voters.is_some() { 1u32 << 2 } else { 0 } | if self.recent_voters.is_some() { 1u32 << 3 } else { 0 } | if self.solution.is_some() { 1u32 << 4 } else { 0 } | if self.solution_entities.is_some() { 1u32 << 4 } else { 0 } | if self.solution_media.is_some() { 1u32 << 5 } else { 0 };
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
        if let Some(v) = &self.solution {
            v.serialize(out);
        }
        if let Some(v) = &self.solution_entities {
            v.serialize(out);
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
        let _ = &flags;
        let min = flags & (1u32 << 0) != 0;
        let has_unread_votes = flags & (1u32 << 6) != 0;
        let can_view_stats = flags & (1u32 << 7) != 0;
        let results = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::PollAnswerVoters>>::deserialize_depth(input, depth)?) } else { None };
        let total_voters = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let recent_voters = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::generated::types::Peer>>::deserialize_depth(input, depth)?) } else { None };
        let solution = if flags & (1u32 << 4) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let solution_entities = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let solution_media = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, min, has_unread_votes, can_view_stats, results, total_voters, recent_voters, solution, solution_entities, solution_media })
    }
}
/// `chatOnlines` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatOnlinesConstructor {
    /// Field `onlines`.
    pub onlines: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StatsURLConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ChatAdminRightsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0007febf) | if self.change_info { 1u32 << 0 } else { 0 } | if self.post_messages { 1u32 << 1 } else { 0 } | if self.edit_messages { 1u32 << 2 } else { 0 } | if self.delete_messages { 1u32 << 3 } else { 0 } | if self.ban_users { 1u32 << 4 } else { 0 } | if self.invite_users { 1u32 << 5 } else { 0 } | if self.pin_messages { 1u32 << 7 } else { 0 } | if self.add_admins { 1u32 << 9 } else { 0 } | if self.anonymous { 1u32 << 10 } else { 0 } | if self.manage_call { 1u32 << 11 } else { 0 } | if self.other { 1u32 << 12 } else { 0 } | if self.manage_topics { 1u32 << 13 } else { 0 } | if self.post_stories { 1u32 << 14 } else { 0 } | if self.edit_stories { 1u32 << 15 } else { 0 } | if self.delete_stories { 1u32 << 16 } else { 0 } | if self.manage_direct_messages { 1u32 << 17 } else { 0 } | if self.manage_ranks { 1u32 << 18 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, change_info, post_messages, edit_messages, delete_messages, ban_users, invite_users, pin_messages, add_admins, anonymous, manage_call, other, manage_topics, post_stories, edit_stories, delete_stories, manage_direct_messages, manage_ranks })
    }
}
/// `chatBannedRights` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatBannedRightsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0ffe85ff) | if self.view_messages { 1u32 << 0 } else { 0 } | if self.send_messages { 1u32 << 1 } else { 0 } | if self.send_media { 1u32 << 2 } else { 0 } | if self.send_stickers { 1u32 << 3 } else { 0 } | if self.send_gifs { 1u32 << 4 } else { 0 } | if self.send_games { 1u32 << 5 } else { 0 } | if self.send_inline { 1u32 << 6 } else { 0 } | if self.embed_links { 1u32 << 7 } else { 0 } | if self.send_polls { 1u32 << 8 } else { 0 } | if self.change_info { 1u32 << 10 } else { 0 } | if self.invite_users { 1u32 << 15 } else { 0 } | if self.pin_messages { 1u32 << 17 } else { 0 } | if self.manage_topics { 1u32 << 18 } else { 0 } | if self.send_photos { 1u32 << 19 } else { 0 } | if self.send_videos { 1u32 << 20 } else { 0 } | if self.send_roundvideos { 1u32 << 21 } else { 0 } | if self.send_audios { 1u32 << 22 } else { 0 } | if self.send_voices { 1u32 << 23 } else { 0 } | if self.send_docs { 1u32 << 24 } else { 0 } | if self.send_plain { 1u32 << 25 } else { 0 } | if self.edit_rank { 1u32 << 26 } else { 0 } | if self.send_reactions { 1u32 << 27 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, view_messages, send_messages, send_media, send_stickers, send_gifs, send_games, send_inline, embed_links, send_polls, change_info, invite_users, pin_messages, manage_topics, send_photos, send_videos, send_roundvideos, send_audios, send_voices, send_docs, send_plain, edit_rank, send_reactions, until_date })
    }
}
/// `inputWallPaper` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputWallPaperConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputWallPaperSlugConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputWallPaperNoFileConstructor {
    /// Field `id`.
    pub id: i64,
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
/// `codeSettings` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct CodeSettingsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
    /// Field `token`.
    pub token: Option<crate::ByteString>,
    /// Field `app_sandbox`.
    pub app_sandbox: Option<crate::generated::types::Bool>,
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
        let flags_out = (self.flags & !0x000003f3) | if self.allow_flashcall { 1u32 << 0 } else { 0 } | if self.current_number { 1u32 << 1 } else { 0 } | if self.allow_app_hash { 1u32 << 4 } else { 0 } | if self.allow_missed_call { 1u32 << 5 } else { 0 } | if self.allow_firebase { 1u32 << 7 } else { 0 } | if self.unknown_number { 1u32 << 9 } else { 0 } | if self.logout_tokens.is_some() { 1u32 << 6 } else { 0 } | if self.token.is_some() { 1u32 << 8 } else { 0 } | if self.app_sandbox.is_some() { 1u32 << 8 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.logout_tokens {
            v.serialize(out);
        }
        if let Some(v) = &self.token {
            v.serialize(out);
        }
        if let Some(v) = &self.app_sandbox {
            v.serialize(out);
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
        let _ = &flags;
        let allow_flashcall = flags & (1u32 << 0) != 0;
        let current_number = flags & (1u32 << 1) != 0;
        let allow_app_hash = flags & (1u32 << 4) != 0;
        let allow_missed_call = flags & (1u32 << 5) != 0;
        let allow_firebase = flags & (1u32 << 7) != 0;
        let unknown_number = flags & (1u32 << 9) != 0;
        let logout_tokens = if flags & (1u32 << 6) != 0 { Some(<Vec<crate::Bytes>>::deserialize_depth(input, depth)?) } else { None };
        let token = if flags & (1u32 << 8) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let app_sandbox = if flags & (1u32 << 8) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, allow_flashcall, current_number, allow_app_hash, allow_missed_call, allow_firebase, unknown_number, logout_tokens, token, app_sandbox })
    }
}
/// `wallPaperSettings` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WallPaperSettingsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `blur`.
    pub blur: bool,
    /// Field `motion`.
    pub motion: bool,
    /// Field `background_color`.
    pub background_color: Option<i32>,
    /// Field `second_background_color`.
    pub second_background_color: Option<i32>,
    /// Field `third_background_color`.
    pub third_background_color: Option<i32>,
    /// Field `fourth_background_color`.
    pub fourth_background_color: Option<i32>,
    /// Field `intensity`.
    pub intensity: Option<i32>,
    /// Field `rotation`.
    pub rotation: Option<i32>,
    /// Field `emoticon`.
    pub emoticon: Option<crate::ByteString>,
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
        let flags_out = (self.flags & !0x000000ff) | if self.blur { 1u32 << 1 } else { 0 } | if self.motion { 1u32 << 2 } else { 0 } | if self.background_color.is_some() { 1u32 << 0 } else { 0 } | if self.second_background_color.is_some() { 1u32 << 4 } else { 0 } | if self.third_background_color.is_some() { 1u32 << 5 } else { 0 } | if self.fourth_background_color.is_some() { 1u32 << 6 } else { 0 } | if self.intensity.is_some() { 1u32 << 3 } else { 0 } | if self.rotation.is_some() { 1u32 << 4 } else { 0 } | if self.emoticon.is_some() { 1u32 << 7 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.background_color {
            v.serialize(out);
        }
        if let Some(v) = &self.second_background_color {
            v.serialize(out);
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
        if let Some(v) = &self.rotation {
            v.serialize(out);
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
        let _ = &flags;
        let blur = flags & (1u32 << 1) != 0;
        let motion = flags & (1u32 << 2) != 0;
        let background_color = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let second_background_color = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let third_background_color = if flags & (1u32 << 5) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let fourth_background_color = if flags & (1u32 << 6) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let intensity = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let rotation = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let emoticon = if flags & (1u32 << 7) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, blur, motion, background_color, second_background_color, third_background_color, fourth_background_color, intensity, rotation, emoticon })
    }
}
/// `autoDownloadSettings` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct AutoDownloadSettingsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000001f) | if self.disabled { 1u32 << 0 } else { 0 } | if self.video_preload_large { 1u32 << 1 } else { 0 } | if self.audio_preload_next { 1u32 << 2 } else { 0 } | if self.phonecalls_less_data { 1u32 << 3 } else { 0 } | if self.stories_preload { 1u32 << 4 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, disabled, video_preload_large, audio_preload_next, phonecalls_less_data, stories_preload, photo_size_max, video_size_max, file_size_max, video_upload_maxbitrate, small_queue_active_operations_max, large_queue_active_operations_max })
    }
}
/// `emojiKeyword` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiKeywordConstructor {
    /// Field `keyword`.
    pub keyword: crate::ByteString,
    /// Field `emoticons`.
    pub emoticons: Vec<crate::ByteString>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiKeywordDeletedConstructor {
    /// Field `keyword`.
    pub keyword: crate::ByteString,
    /// Field `emoticons`.
    pub emoticons: Vec<crate::ByteString>,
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiURLConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiLanguageConstructor {
    /// Field `lang_code`.
    pub lang_code: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct FolderConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000000f) | if self.autofill_new_broadcasts { 1u32 << 0 } else { 0 } | if self.autofill_public_groups { 1u32 << 1 } else { 0 } | if self.autofill_new_correspondents { 1u32 << 2 } else { 0 } | if self.photo.is_some() { 1u32 << 3 } else { 0 };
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
        let _ = &flags;
        let autofill_new_broadcasts = flags & (1u32 << 0) != 0;
        let autofill_public_groups = flags & (1u32 << 1) != 0;
        let autofill_new_correspondents = flags & (1u32 << 2) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::ChatPhoto>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, autofill_new_broadcasts, autofill_public_groups, autofill_new_correspondents, id, title, photo })
    }
}
/// `inputFolderPeer` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputFolderPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `folder_id`.
    pub folder_id: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct FolderPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `folder_id`.
    pub folder_id: i32,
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
/// `urlAuthResultRequest` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UrlAuthResultRequestConstructor {
    /// Field `flags`.
    pub flags: u32,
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
    /// Field `browser`.
    pub browser: Option<crate::ByteString>,
    /// Field `platform`.
    pub platform: Option<crate::ByteString>,
    /// Field `ip`.
    pub ip: Option<crate::ByteString>,
    /// Field `region`.
    pub region: Option<crate::ByteString>,
    /// Field `match_codes`.
    pub match_codes: Option<Vec<crate::ByteString>>,
    /// Field `user_id_hint`.
    pub user_id_hint: Option<i64>,
    /// Field `verified_app_name`.
    pub verified_app_name: Option<crate::ByteString>,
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
        let flags_out = (self.flags & !0x000000ff) | if self.request_write_access { 1u32 << 0 } else { 0 } | if self.request_phone_number { 1u32 << 1 } else { 0 } | if self.match_codes_first { 1u32 << 5 } else { 0 } | if self.is_app { 1u32 << 6 } else { 0 } | if self.browser.is_some() { 1u32 << 2 } else { 0 } | if self.platform.is_some() { 1u32 << 2 } else { 0 } | if self.ip.is_some() { 1u32 << 2 } else { 0 } | if self.region.is_some() { 1u32 << 2 } else { 0 } | if self.match_codes.is_some() { 1u32 << 3 } else { 0 } | if self.user_id_hint.is_some() { 1u32 << 4 } else { 0 } | if self.verified_app_name.is_some() { 1u32 << 7 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.bot.serialize(out);
        self.domain.serialize(out);
        if let Some(v) = &self.browser {
            v.serialize(out);
        }
        if let Some(v) = &self.platform {
            v.serialize(out);
        }
        if let Some(v) = &self.ip {
            v.serialize(out);
        }
        if let Some(v) = &self.region {
            v.serialize(out);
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
        let _ = &flags;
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
        Ok(Self { flags, request_write_access, request_phone_number, match_codes_first, is_app, bot, domain, browser, platform, ip, region, match_codes, user_id_hint, verified_app_name })
    }
}
/// `urlAuthResultAccepted` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UrlAuthResultAcceptedConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `url`.
    pub url: Option<crate::ByteString>,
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
        let flags_out = (self.flags & !0x00000001) | if self.url.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let url = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, url })
    }
}
/// `urlAuthResultDefault` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct UrlAuthResultDefaultConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelLocationEmptyConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelLocationConstructor {
    /// Field `geo_point`.
    pub geo_point: crate::generated::types::GeoPoint,
    /// Field `address`.
    pub address: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PeerLocatedConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `expires`.
    pub expires: i32,
    /// Field `distance`.
    pub distance: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PeerSelfLocatedConstructor {
    /// Field `expires`.
    pub expires: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct RestrictionReasonConstructor {
    /// Field `platform`.
    pub platform: crate::ByteString,
    /// Field `reason`.
    pub reason: crate::ByteString,
    /// Field `text`.
    pub text: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputThemeConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputThemeSlugConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000007f) | if self.creator { 1u32 << 0 } else { 0 } | if self.default { 1u32 << 1 } else { 0 } | if self.for_chat { 1u32 << 5 } else { 0 } | if self.document.is_some() { 1u32 << 2 } else { 0 } | if self.settings.is_some() { 1u32 << 3 } else { 0 } | if self.emoticon.is_some() { 1u32 << 6 } else { 0 } | if self.installs_count.is_some() { 1u32 << 4 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, creator, default, for_chat, id, access_hash, slug, title, document, settings, emoticon, installs_count })
    }
}
/// `baseThemeClassic` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BaseThemeClassicConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BaseThemeDayConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BaseThemeNightConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BaseThemeTintedConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BaseThemeArcticConstructor {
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
/// `inputThemeSettings` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputThemeSettingsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
    pub wallpaper: Option<crate::generated::types::InputWallPaper>,
    /// Field `wallpaper_settings`.
    pub wallpaper_settings: Option<crate::generated::types::WallPaperSettings>,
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
        let flags_out = (self.flags & !0x0000000f) | if self.message_colors_animated { 1u32 << 2 } else { 0 } | if self.outbox_accent_color.is_some() { 1u32 << 3 } else { 0 } | if self.message_colors.is_some() { 1u32 << 0 } else { 0 } | if self.wallpaper.is_some() { 1u32 << 1 } else { 0 } | if self.wallpaper_settings.is_some() { 1u32 << 1 } else { 0 };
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
        if let Some(v) = &self.wallpaper_settings {
            v.serialize(out);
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
        let _ = &flags;
        let message_colors_animated = flags & (1u32 << 2) != 0;
        let base_theme = <crate::generated::types::BaseTheme>::deserialize_depth(input, depth)?;
        let accent_color = <i32>::deserialize_depth(input, depth)?;
        let outbox_accent_color = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let message_colors = if flags & (1u32 << 0) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        let wallpaper = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::InputWallPaper>::deserialize_depth(input, depth)?) } else { None };
        let wallpaper_settings = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::WallPaperSettings>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, message_colors_animated, base_theme, accent_color, outbox_accent_color, message_colors, wallpaper, wallpaper_settings })
    }
}
/// `themeSettings` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeSettingsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000000f) | if self.message_colors_animated { 1u32 << 2 } else { 0 } | if self.outbox_accent_color.is_some() { 1u32 << 3 } else { 0 } | if self.message_colors.is_some() { 1u32 << 0 } else { 0 } | if self.wallpaper.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let message_colors_animated = flags & (1u32 << 2) != 0;
        let base_theme = <crate::generated::types::BaseTheme>::deserialize_depth(input, depth)?;
        let accent_color = <i32>::deserialize_depth(input, depth)?;
        let outbox_accent_color = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let message_colors = if flags & (1u32 << 0) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        let wallpaper = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::WallPaper>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, message_colors_animated, base_theme, accent_color, outbox_accent_color, message_colors, wallpaper })
    }
}
/// `webPageAttributeTheme` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebPageAttributeThemeConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `documents`.
    pub documents: Option<Vec<crate::generated::types::Document>>,
    /// Field `settings`.
    pub settings: Option<crate::generated::types::ThemeSettings>,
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
        let flags_out = (self.flags & !0x00000003) | if self.documents.is_some() { 1u32 << 0 } else { 0 } | if self.settings.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let documents = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::Document>>::deserialize_depth(input, depth)?) } else { None };
        let settings = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ThemeSettings>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, documents, settings })
    }
}
/// `webPageAttributeStory` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebPageAttributeStoryConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `id`.
    pub id: i32,
    /// Field `story`.
    pub story: Option<crate::generated::types::StoryItem>,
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
        let flags_out = (self.flags & !0x00000001) | if self.story.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let id = <i32>::deserialize_depth(input, depth)?;
        let story = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::StoryItem>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, peer, id, story })
    }
}
/// `webPageAttributeStickerSet` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebPageAttributeStickerSetConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `emojis`.
    pub emojis: bool,
    /// Field `text_color`.
    pub text_color: bool,
    /// Field `stickers`.
    pub stickers: Vec<crate::generated::types::Document>,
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
        let flags_out = (self.flags & !0x00000003) | if self.emojis { 1u32 << 0 } else { 0 } | if self.text_color { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let emojis = flags & (1u32 << 0) != 0;
        let text_color = flags & (1u32 << 1) != 0;
        let stickers = <Vec<crate::generated::types::Document>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, emojis, text_color, stickers })
    }
}
/// `webPageAttributeUniqueStarGift` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebPageAttributeUniqueStarGiftConstructor {
    /// Field `gift`.
    pub gift: crate::generated::types::StarGift,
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
#[derive(Debug, Clone, PartialEq)]
pub struct WebPageAttributeStarGiftCollectionConstructor {
    /// Field `icons`.
    pub icons: Vec<crate::generated::types::Document>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct WebPageAttributeStarGiftAuctionConstructor {
    /// Field `gift`.
    pub gift: crate::generated::types::StarGift,
    /// Field `end_date`.
    pub end_date: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct WebPageAttributeAiComposeToneConstructor {
    /// Field `emoji_id`.
    pub emoji_id: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct BankCardOpenUrlConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `name`.
    pub name: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct DialogFilterConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x1a00381f) | if self.contacts { 1u32 << 0 } else { 0 } | if self.non_contacts { 1u32 << 1 } else { 0 } | if self.groups { 1u32 << 2 } else { 0 } | if self.broadcasts { 1u32 << 3 } else { 0 } | if self.bots { 1u32 << 4 } else { 0 } | if self.exclude_muted { 1u32 << 11 } else { 0 } | if self.exclude_read { 1u32 << 12 } else { 0 } | if self.exclude_archived { 1u32 << 13 } else { 0 } | if self.title_noanimate { 1u32 << 28 } else { 0 } | if self.emoticon.is_some() { 1u32 << 25 } else { 0 } | if self.color.is_some() { 1u32 << 27 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, contacts, non_contacts, groups, broadcasts, bots, exclude_muted, exclude_read, exclude_archived, title_noanimate, id, title, emoticon, color, pinned_peers, include_peers, exclude_peers })
    }
}
/// `dialogFilterDefault` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogFilterDefaultConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct DialogFilterChatlistConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x1e000000) | if self.has_my_invites { 1u32 << 26 } else { 0 } | if self.title_noanimate { 1u32 << 28 } else { 0 } | if self.emoticon.is_some() { 1u32 << 25 } else { 0 } | if self.color.is_some() { 1u32 << 27 } else { 0 };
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
        let _ = &flags;
        let has_my_invites = flags & (1u32 << 26) != 0;
        let title_noanimate = flags & (1u32 << 28) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let title = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let emoticon = if flags & (1u32 << 25) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let color = if flags & (1u32 << 27) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let pinned_peers = <Vec<crate::generated::types::InputPeer>>::deserialize_depth(input, depth)?;
        let include_peers = <Vec<crate::generated::types::InputPeer>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, has_my_invites, title_noanimate, id, title, emoticon, color, pinned_peers, include_peers })
    }
}
/// `dialogFilterSuggested` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogFilterSuggestedConstructor {
    /// Field `filter`.
    pub filter: crate::generated::types::DialogFilter,
    /// Field `description`.
    pub description: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StatsDateRangeDaysConstructor {
    /// Field `min_date`.
    pub min_date: i32,
    /// Field `max_date`.
    pub max_date: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StatsAbsValueAndPrevConstructor {
    /// Field `current`.
    pub current: f64,
    /// Field `previous`.
    pub previous: f64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StatsPercentValueConstructor {
    /// Field `part`.
    pub part: f64,
    /// Field `total`.
    pub total: f64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StatsGraphAsyncConstructor {
    /// Field `token`.
    pub token: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StatsGraphErrorConstructor {
    /// Field `error`.
    pub error: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StatsGraphConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `json`.
    pub json: crate::generated::types::DataJSON,
    /// Field `zoom_token`.
    pub zoom_token: Option<crate::ByteString>,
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
        let flags_out = (self.flags & !0x00000001) | if self.zoom_token.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let json = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        let zoom_token = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, json, zoom_token })
    }
}
/// `videoSize` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoSizeConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000001) | if self.video_start_ts.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let w = <i32>::deserialize_depth(input, depth)?;
        let h = <i32>::deserialize_depth(input, depth)?;
        let size = <i32>::deserialize_depth(input, depth)?;
        let video_start_ts = if flags & (1u32 << 0) != 0 { Some(<f64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, type_, w, h, size, video_start_ts })
    }
}
/// `videoSizeEmojiMarkup` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoSizeEmojiMarkupConstructor {
    /// Field `emoji_id`.
    pub emoji_id: i64,
    /// Field `background_colors`.
    pub background_colors: Vec<i32>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct VideoSizeStickerMarkupConstructor {
    /// Field `stickerset`.
    pub stickerset: crate::generated::types::InputStickerSet,
    /// Field `sticker_id`.
    pub sticker_id: i64,
    /// Field `background_colors`.
    pub background_colors: Vec<i32>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StatsGroupTopPosterConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `messages`.
    pub messages: i32,
    /// Field `avg_chars`.
    pub avg_chars: i32,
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub struct StatsGroupTopInviterConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `invitations`.
    pub invitations: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalPrivacySettingsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x000000ff) | if self.archive_and_mute_new_noncontact_peers { 1u32 << 0 } else { 0 } | if self.keep_archived_unmuted { 1u32 << 1 } else { 0 } | if self.keep_archived_folders { 1u32 << 2 } else { 0 } | if self.hide_read_marks { 1u32 << 3 } else { 0 } | if self.new_noncontact_peers_require_premium { 1u32 << 4 } else { 0 } | if self.display_gifts_button { 1u32 << 7 } else { 0 } | if self.noncontact_peers_paid_stars.is_some() { 1u32 << 5 } else { 0 } | if self.disallowed_gifts.is_some() { 1u32 << 6 } else { 0 };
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
        let _ = &flags;
        let archive_and_mute_new_noncontact_peers = flags & (1u32 << 0) != 0;
        let keep_archived_unmuted = flags & (1u32 << 1) != 0;
        let keep_archived_folders = flags & (1u32 << 2) != 0;
        let hide_read_marks = flags & (1u32 << 3) != 0;
        let new_noncontact_peers_require_premium = flags & (1u32 << 4) != 0;
        let display_gifts_button = flags & (1u32 << 7) != 0;
        let noncontact_peers_paid_stars = if flags & (1u32 << 5) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let disallowed_gifts = if flags & (1u32 << 6) != 0 { Some(<crate::generated::types::DisallowedGiftsSettings>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, archive_and_mute_new_noncontact_peers, keep_archived_unmuted, keep_archived_folders, hide_read_marks, new_noncontact_peers_require_premium, display_gifts_button, noncontact_peers_paid_stars, disallowed_gifts })
    }
}
/// `messageViews` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageViewsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `views`.
    pub views: Option<i32>,
    /// Field `forwards`.
    pub forwards: Option<i32>,
    /// Field `replies`.
    pub replies: Option<crate::generated::types::MessageReplies>,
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
        let flags_out = (self.flags & !0x00000007) | if self.views.is_some() { 1u32 << 0 } else { 0 } | if self.forwards.is_some() { 1u32 << 1 } else { 0 } | if self.replies.is_some() { 1u32 << 2 } else { 0 };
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
        let _ = &flags;
        let views = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let forwards = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let replies = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::MessageReplies>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, views, forwards, replies })
    }
}
/// `messageReplyHeader` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageReplyHeaderConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00003fff) | if self.reply_to_scheduled { 1u32 << 2 } else { 0 } | if self.forum_topic { 1u32 << 3 } else { 0 } | if self.quote { 1u32 << 9 } else { 0 } | if self.reply_to_ephemeral { 1u32 << 13 } else { 0 } | if self.reply_to_msg_id.is_some() { 1u32 << 4 } else { 0 } | if self.reply_to_peer_id.is_some() { 1u32 << 0 } else { 0 } | if self.reply_from.is_some() { 1u32 << 5 } else { 0 } | if self.reply_media.is_some() { 1u32 << 8 } else { 0 } | if self.reply_to_top_id.is_some() { 1u32 << 1 } else { 0 } | if self.quote_text.is_some() { 1u32 << 6 } else { 0 } | if self.quote_entities.is_some() { 1u32 << 7 } else { 0 } | if self.quote_offset.is_some() { 1u32 << 10 } else { 0 } | if self.todo_item_id.is_some() { 1u32 << 11 } else { 0 } | if self.poll_option.is_some() { 1u32 << 12 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, reply_to_scheduled, forum_topic, quote, reply_to_ephemeral, reply_to_msg_id, reply_to_peer_id, reply_from, reply_media, reply_to_top_id, quote_text, quote_entities, quote_offset, todo_item_id, poll_option })
    }
}
/// `messageReplyStoryHeader` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageReplyStoryHeaderConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `story_id`.
    pub story_id: i32,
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
/// `messageReplies` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageRepliesConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `comments`.
    pub comments: bool,
    /// Field `replies`.
    pub replies: i32,
    /// Field `replies_pts`.
    pub replies_pts: i32,
    /// Field `recent_repliers`.
    pub recent_repliers: Option<Vec<crate::generated::types::Peer>>,
    /// Field `channel_id`.
    pub channel_id: Option<i64>,
    /// Field `max_id`.
    pub max_id: Option<i32>,
    /// Field `read_max_id`.
    pub read_max_id: Option<i32>,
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
        let flags_out = (self.flags & !0x0000000f) | if self.comments { 1u32 << 0 } else { 0 } | if self.recent_repliers.is_some() { 1u32 << 1 } else { 0 } | if self.channel_id.is_some() { 1u32 << 0 } else { 0 } | if self.max_id.is_some() { 1u32 << 2 } else { 0 } | if self.read_max_id.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.replies.serialize(out);
        self.replies_pts.serialize(out);
        if let Some(v) = &self.recent_repliers {
            v.serialize(out);
        }
        if let Some(v) = &self.channel_id {
            v.serialize(out);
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
        let _ = &flags;
        let comments = flags & (1u32 << 0) != 0;
        let replies = <i32>::deserialize_depth(input, depth)?;
        let replies_pts = <i32>::deserialize_depth(input, depth)?;
        let recent_repliers = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::Peer>>::deserialize_depth(input, depth)?) } else { None };
        let channel_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let max_id = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let read_max_id = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, comments, replies, replies_pts, recent_repliers, channel_id, max_id, read_max_id })
    }
}
/// `peerBlocked` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PeerBlockedConstructor {
    /// Field `peer_id`.
    pub peer_id: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct GroupCallDiscardedConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `duration`.
    pub duration: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct GroupCallConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x003ffffe) | if self.join_muted { 1u32 << 1 } else { 0 } | if self.can_change_join_muted { 1u32 << 2 } else { 0 } | if self.join_date_asc { 1u32 << 6 } else { 0 } | if self.schedule_start_subscribed { 1u32 << 8 } else { 0 } | if self.can_start_video { 1u32 << 9 } else { 0 } | if self.record_video_active { 1u32 << 11 } else { 0 } | if self.rtmp_stream { 1u32 << 12 } else { 0 } | if self.listeners_hidden { 1u32 << 13 } else { 0 } | if self.conference { 1u32 << 14 } else { 0 } | if self.creator { 1u32 << 15 } else { 0 } | if self.messages_enabled { 1u32 << 17 } else { 0 } | if self.can_change_messages_enabled { 1u32 << 18 } else { 0 } | if self.min { 1u32 << 19 } else { 0 } | if self.title.is_some() { 1u32 << 3 } else { 0 } | if self.stream_dc_id.is_some() { 1u32 << 4 } else { 0 } | if self.record_start_date.is_some() { 1u32 << 5 } else { 0 } | if self.schedule_date.is_some() { 1u32 << 7 } else { 0 } | if self.unmuted_video_count.is_some() { 1u32 << 10 } else { 0 } | if self.invite_link.is_some() { 1u32 << 16 } else { 0 } | if self.send_paid_messages_stars.is_some() { 1u32 << 20 } else { 0 } | if self.default_send_as.is_some() { 1u32 << 21 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, join_muted, can_change_join_muted, join_date_asc, schedule_start_subscribed, can_start_video, record_video_active, rtmp_stream, listeners_hidden, conference, creator, messages_enabled, can_change_messages_enabled, min, id, access_hash, participants_count, title, stream_dc_id, record_start_date, schedule_date, unmuted_video_count, unmuted_video_limit, version, invite_link, send_paid_messages_stars, default_send_as })
    }
}
/// `inputGroupCall` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputGroupCallConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputGroupCallSlugConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputGroupCallInviteMessageConstructor {
    /// Field `msg_id`.
    pub msg_id: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct GroupCallParticipantConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0001ffff) | if self.muted { 1u32 << 0 } else { 0 } | if self.left { 1u32 << 1 } else { 0 } | if self.can_self_unmute { 1u32 << 2 } else { 0 } | if self.just_joined { 1u32 << 4 } else { 0 } | if self.versioned { 1u32 << 5 } else { 0 } | if self.min { 1u32 << 8 } else { 0 } | if self.muted_by_you { 1u32 << 9 } else { 0 } | if self.volume_by_admin { 1u32 << 10 } else { 0 } | if self.self_ { 1u32 << 12 } else { 0 } | if self.video_joined { 1u32 << 15 } else { 0 } | if self.active_date.is_some() { 1u32 << 3 } else { 0 } | if self.volume.is_some() { 1u32 << 7 } else { 0 } | if self.about.is_some() { 1u32 << 11 } else { 0 } | if self.raise_hand_rating.is_some() { 1u32 << 13 } else { 0 } | if self.video.is_some() { 1u32 << 6 } else { 0 } | if self.presentation.is_some() { 1u32 << 14 } else { 0 } | if self.paid_stars_total.is_some() { 1u32 << 16 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, muted, left, can_self_unmute, just_joined, versioned, min, muted_by_you, volume_by_admin, self_, video_joined, peer, date, active_date, source, volume, about, raise_hand_rating, video, presentation, paid_stars_total })
    }
}
/// `inlineQueryPeerTypeSameBotPM` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InlineQueryPeerTypeSameBotPMConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct InlineQueryPeerTypePMConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct InlineQueryPeerTypeChatConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct InlineQueryPeerTypeMegagroupConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct InlineQueryPeerTypeBroadcastConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct InlineQueryPeerTypeBotPMConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct ChatInviteImporterConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000000f) | if self.requested { 1u32 << 0 } else { 0 } | if self.via_chatlist { 1u32 << 3 } else { 0 } | if self.about.is_some() { 1u32 << 2 } else { 0 } | if self.approved_by.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let requested = flags & (1u32 << 0) != 0;
        let via_chatlist = flags & (1u32 << 3) != 0;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let about = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let approved_by = if flags & (1u32 << 1) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, requested, via_chatlist, user_id, date, about, approved_by })
    }
}
/// `chatAdminWithInvites` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatAdminWithInvitesConstructor {
    /// Field `admin_id`.
    pub admin_id: i64,
    /// Field `invites_count`.
    pub invites_count: i32,
    /// Field `revoked_invites_count`.
    pub revoked_invites_count: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct GroupCallParticipantVideoSourceGroupConstructor {
    /// Field `semantics`.
    pub semantics: crate::ByteString,
    /// Field `sources`.
    pub sources: Vec<i32>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct GroupCallParticipantVideoConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `paused`.
    pub paused: bool,
    /// Field `endpoint`.
    pub endpoint: crate::ByteString,
    /// Field `source_groups`.
    pub source_groups: Vec<crate::generated::types::GroupCallParticipantVideoSourceGroup>,
    /// Field `audio_source`.
    pub audio_source: Option<i32>,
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
        let flags_out = (self.flags & !0x00000003) | if self.paused { 1u32 << 0 } else { 0 } | if self.audio_source.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let paused = flags & (1u32 << 0) != 0;
        let endpoint = <crate::ByteString>::deserialize_depth(input, depth)?;
        let source_groups = <Vec<crate::generated::types::GroupCallParticipantVideoSourceGroup>>::deserialize_depth(input, depth)?;
        let audio_source = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, paused, endpoint, source_groups, audio_source })
    }
}
/// `botCommandScopeDefault` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotCommandScopeDefaultConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BotCommandScopeUsersConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BotCommandScopeChatsConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BotCommandScopeChatAdminsConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BotCommandScopePeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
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
#[derive(Debug, Clone, PartialEq)]
pub struct BotCommandScopePeerAdminsConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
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
#[derive(Debug, Clone, PartialEq)]
pub struct BotCommandScopePeerUserConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `user_id`.
    pub user_id: crate::generated::types::InputUser,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ChatThemeConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ChatThemeUniqueGiftConstructor {
    /// Field `gift`.
    pub gift: crate::generated::types::StarGift,
    /// Field `theme_settings`.
    pub theme_settings: Vec<crate::generated::types::ThemeSettings>,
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
/// `sponsoredMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SponsoredMessageConstructor {
    /// Field `flags`.
    pub flags: u32,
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
    /// Field `min_display_duration`.
    pub min_display_duration: Option<i32>,
    /// Field `max_display_duration`.
    pub max_display_duration: Option<i32>,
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
        let flags_out = (self.flags & !0x0000f1e2) | if self.recommended { 1u32 << 5 } else { 0 } | if self.can_report { 1u32 << 12 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.photo.is_some() { 1u32 << 6 } else { 0 } | if self.media.is_some() { 1u32 << 14 } else { 0 } | if self.color.is_some() { 1u32 << 13 } else { 0 } | if self.sponsor_info.is_some() { 1u32 << 7 } else { 0 } | if self.additional_info.is_some() { 1u32 << 8 } else { 0 } | if self.min_display_duration.is_some() { 1u32 << 15 } else { 0 } | if self.max_display_duration.is_some() { 1u32 << 15 } else { 0 };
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
        if let Some(v) = &self.min_display_duration {
            v.serialize(out);
        }
        if let Some(v) = &self.max_display_duration {
            v.serialize(out);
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
        let _ = &flags;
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
        Ok(Self { flags, recommended, can_report, random_id, url, title, message, entities, photo, media, color, button_text, sponsor_info, additional_info, min_display_duration, max_display_duration })
    }
}
/// `searchResultsCalendarPeriod` combinator.
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub struct SearchResultPositionConstructor {
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `date`.
    pub date: i32,
    /// Field `offset`.
    pub offset: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ReactionCountConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `chosen_order`.
    pub chosen_order: Option<i32>,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
    /// Field `count`.
    pub count: i32,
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
        let flags_out = (self.flags & !0x00000001) | if self.chosen_order.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let chosen_order = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reaction = <crate::generated::types::Reaction>::deserialize_depth(input, depth)?;
        let count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, chosen_order, reaction, count })
    }
}
/// `messageReactions` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageReactionsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000001f) | if self.min { 1u32 << 0 } else { 0 } | if self.can_see_list { 1u32 << 2 } else { 0 } | if self.reactions_as_tags { 1u32 << 3 } else { 0 } | if self.recent_reactions.is_some() { 1u32 << 1 } else { 0 } | if self.top_reactors.is_some() { 1u32 << 4 } else { 0 };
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
        let _ = &flags;
        let min = flags & (1u32 << 0) != 0;
        let can_see_list = flags & (1u32 << 2) != 0;
        let reactions_as_tags = flags & (1u32 << 3) != 0;
        let results = <Vec<crate::generated::types::ReactionCount>>::deserialize_depth(input, depth)?;
        let recent_reactions = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessagePeerReaction>>::deserialize_depth(input, depth)?) } else { None };
        let top_reactors = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::MessageReactor>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, min, can_see_list, reactions_as_tags, results, recent_reactions, top_reactors })
    }
}
/// `availableReaction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct AvailableReactionConstructor {
    /// Field `flags`.
    pub flags: u32,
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
    /// Field `around_animation`.
    pub around_animation: Option<crate::generated::types::Document>,
    /// Field `center_icon`.
    pub center_icon: Option<crate::generated::types::Document>,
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
        let flags_out = (self.flags & !0x00000007) | if self.inactive { 1u32 << 0 } else { 0 } | if self.premium { 1u32 << 2 } else { 0 } | if self.around_animation.is_some() { 1u32 << 1 } else { 0 } | if self.center_icon.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.reaction.serialize(out);
        self.title.serialize(out);
        self.static_icon.serialize(out);
        self.appear_animation.serialize(out);
        self.select_animation.serialize(out);
        self.activate_animation.serialize(out);
        self.effect_animation.serialize(out);
        if let Some(v) = &self.around_animation {
            v.serialize(out);
        }
        if let Some(v) = &self.center_icon {
            v.serialize(out);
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
        let _ = &flags;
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
        Ok(Self { flags, inactive, premium, reaction, title, static_icon, appear_animation, select_animation, activate_animation, effect_animation, around_animation, center_icon })
    }
}
/// `messagePeerReaction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessagePeerReactionConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000007) | if self.big { 1u32 << 0 } else { 0 } | if self.unread { 1u32 << 1 } else { 0 } | if self.my { 1u32 << 2 } else { 0 };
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
        let _ = &flags;
        let big = flags & (1u32 << 0) != 0;
        let unread = flags & (1u32 << 1) != 0;
        let my = flags & (1u32 << 2) != 0;
        let peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let reaction = <crate::generated::types::Reaction>::deserialize_depth(input, depth)?;
        Ok(Self { flags, big, unread, my, peer_id, date, reaction })
    }
}
/// `groupCallStreamChannel` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupCallStreamChannelConstructor {
    /// Field `channel`.
    pub channel: i32,
    /// Field `scale`.
    pub scale: i32,
    /// Field `last_timestamp_ms`.
    pub last_timestamp_ms: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct AttachMenuBotIconColorConstructor {
    /// Field `name`.
    pub name: crate::ByteString,
    /// Field `color`.
    pub color: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct AttachMenuBotIconConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `name`.
    pub name: crate::ByteString,
    /// Field `icon`.
    pub icon: crate::generated::types::Document,
    /// Field `colors`.
    pub colors: Option<Vec<crate::generated::types::AttachMenuBotIconColor>>,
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
        let flags_out = (self.flags & !0x00000001) | if self.colors.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let icon = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        let colors = if flags & (1u32 << 0) != 0 { Some(<Vec<crate::generated::types::AttachMenuBotIconColor>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, name, icon, colors })
    }
}
/// `attachMenuBot` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct AttachMenuBotConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `inactive`.
    pub inactive: bool,
    /// Field `has_settings`.
    pub has_settings: bool,
    /// Field `request_write_access`.
    pub request_write_access: bool,
    /// Field `show_in_attach_menu`.
    pub show_in_attach_menu: bool,
    /// Field `show_in_side_menu`.
    pub show_in_side_menu: bool,
    /// Field `side_menu_disclaimer_needed`.
    pub side_menu_disclaimer_needed: bool,
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `short_name`.
    pub short_name: crate::ByteString,
    /// Field `peer_types`.
    pub peer_types: Option<Vec<crate::generated::types::AttachMenuPeerType>>,
    /// Field `icons`.
    pub icons: Vec<crate::generated::types::AttachMenuBotIcon>,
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
        let flags_out = (self.flags & !0x0000003f) | if self.inactive { 1u32 << 0 } else { 0 } | if self.has_settings { 1u32 << 1 } else { 0 } | if self.request_write_access { 1u32 << 2 } else { 0 } | if self.show_in_attach_menu { 1u32 << 3 } else { 0 } | if self.show_in_side_menu { 1u32 << 4 } else { 0 } | if self.side_menu_disclaimer_needed { 1u32 << 5 } else { 0 } | if self.peer_types.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.bot_id.serialize(out);
        self.short_name.serialize(out);
        if let Some(v) = &self.peer_types {
            v.serialize(out);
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
        let _ = &flags;
        let inactive = flags & (1u32 << 0) != 0;
        let has_settings = flags & (1u32 << 1) != 0;
        let request_write_access = flags & (1u32 << 2) != 0;
        let show_in_attach_menu = flags & (1u32 << 3) != 0;
        let show_in_side_menu = flags & (1u32 << 4) != 0;
        let side_menu_disclaimer_needed = flags & (1u32 << 5) != 0;
        let bot_id = <i64>::deserialize_depth(input, depth)?;
        let short_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let peer_types = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::generated::types::AttachMenuPeerType>>::deserialize_depth(input, depth)?) } else { None };
        let icons = <Vec<crate::generated::types::AttachMenuBotIcon>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, inactive, has_settings, request_write_access, show_in_attach_menu, show_in_side_menu, side_menu_disclaimer_needed, bot_id, short_name, peer_types, icons })
    }
}
/// `attachMenuBotsNotModified` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct AttachMenuBotsNotModifiedConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct AttachMenuBotsConstructor {
    /// Field `hash`.
    pub hash: i64,
    /// Field `bots`.
    pub bots: Vec<crate::generated::types::AttachMenuBot>,
    /// Field `users`.
    pub users: Vec<crate::generated::types::User>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct AttachMenuBotsBotConstructor {
    /// Field `bot`.
    pub bot: crate::generated::types::AttachMenuBot,
    /// Field `users`.
    pub users: Vec<crate::generated::types::User>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct WebViewResultUrlConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `fullsize`.
    pub fullsize: bool,
    /// Field `fullscreen`.
    pub fullscreen: bool,
    /// Field `query_id`.
    pub query_id: Option<i64>,
    /// Field `url`.
    pub url: crate::ByteString,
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
        let flags_out = (self.flags & !0x00000007) | if self.fullsize { 1u32 << 1 } else { 0 } | if self.fullscreen { 1u32 << 2 } else { 0 } | if self.query_id.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let fullsize = flags & (1u32 << 1) != 0;
        let fullscreen = flags & (1u32 << 2) != 0;
        let query_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, fullsize, fullscreen, query_id, url })
    }
}
/// `webViewMessageSent` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct WebViewMessageSentConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `msg_id`.
    pub msg_id: Option<crate::generated::types::InputBotInlineMessageID>,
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
        let flags_out = (self.flags & !0x00000001) | if self.msg_id.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let msg_id = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputBotInlineMessageID>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, msg_id })
    }
}
/// `botMenuButtonDefault` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BotMenuButtonDefaultConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BotMenuButtonCommandsConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BotMenuButtonConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct NotificationSoundDefaultConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct NotificationSoundNoneConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct NotificationSoundLocalConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `data`.
    pub data: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct NotificationSoundRingtoneConstructor {
    /// Field `id`.
    pub id: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct AttachMenuPeerTypeSameBotPMConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct AttachMenuPeerTypeBotPMConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct AttachMenuPeerTypePMConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct AttachMenuPeerTypeChatConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct AttachMenuPeerTypeBroadcastConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceMessageConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `msg_id`.
    pub msg_id: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceSlugConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoicePremiumGiftCodeConstructor {
    /// Field `purpose`.
    pub purpose: crate::generated::types::InputStorePaymentPurpose,
    /// Field `option`.
    pub option: crate::generated::types::PremiumGiftCodeOption,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceStarsConstructor {
    /// Field `purpose`.
    pub purpose: crate::generated::types::InputStorePaymentPurpose,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceChatInviteSubscriptionConstructor {
    /// Field `hash`.
    pub hash: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceStarGiftConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000007) | if self.hide_name { 1u32 << 0 } else { 0 } | if self.include_upgrade { 1u32 << 2 } else { 0 } | if self.message.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let hide_name = flags & (1u32 << 0) != 0;
        let include_upgrade = flags & (1u32 << 2) != 0;
        let peer = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        let gift_id = <i64>::deserialize_depth(input, depth)?;
        let message = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, hide_name, include_upgrade, peer, gift_id, message })
    }
}
/// `inputInvoiceStarGiftUpgrade` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceStarGiftUpgradeConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `keep_original_details`.
    pub keep_original_details: bool,
    /// Field `stargift`.
    pub stargift: crate::generated::types::InputSavedStarGift,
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
        let flags_out = (self.flags & !0x00000001) | if self.keep_original_details { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let keep_original_details = flags & (1u32 << 0) != 0;
        let stargift = <crate::generated::types::InputSavedStarGift>::deserialize_depth(input, depth)?;
        Ok(Self { flags, keep_original_details, stargift })
    }
}
/// `inputInvoiceStarGiftTransfer` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceStarGiftTransferConstructor {
    /// Field `stargift`.
    pub stargift: crate::generated::types::InputSavedStarGift,
    /// Field `to_id`.
    pub to_id: crate::generated::types::InputPeer,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoicePremiumGiftStarsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `user_id`.
    pub user_id: crate::generated::types::InputUser,
    /// Field `months`.
    pub months: i32,
    /// Field `message`.
    pub message: Option<crate::generated::types::TextWithEntities>,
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
        let flags_out = (self.flags & !0x00000001) | if self.message.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let user_id = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        let months = <i32>::deserialize_depth(input, depth)?;
        let message = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, user_id, months, message })
    }
}
/// `inputInvoiceBusinessBotTransferStars` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceBusinessBotTransferStarsConstructor {
    /// Field `bot`.
    pub bot: crate::generated::types::InputUser,
    /// Field `stars`.
    pub stars: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceStarGiftResaleConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `ton`.
    pub ton: bool,
    /// Field `slug`.
    pub slug: crate::ByteString,
    /// Field `to_id`.
    pub to_id: crate::generated::types::InputPeer,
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
        let flags_out = (self.flags & !0x00000001) | if self.ton { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let ton = flags & (1u32 << 0) != 0;
        let slug = <crate::ByteString>::deserialize_depth(input, depth)?;
        let to_id = <crate::generated::types::InputPeer>::deserialize_depth(input, depth)?;
        Ok(Self { flags, ton, slug, to_id })
    }
}
/// `inputInvoiceStarGiftPrepaidUpgrade` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceStarGiftPrepaidUpgradeConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `hash`.
    pub hash: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoicePremiumAuthCodeConstructor {
    /// Field `purpose`.
    pub purpose: crate::generated::types::InputStorePaymentPurpose,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceStarGiftDropOriginalDetailsConstructor {
    /// Field `stargift`.
    pub stargift: crate::generated::types::InputSavedStarGift,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputInvoiceStarGiftAuctionBidConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000000f) | if self.hide_name { 1u32 << 0 } else { 0 } | if self.update_bid { 1u32 << 2 } else { 0 } | if self.peer.is_some() { 1u32 << 3 } else { 0 } | if self.message.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let hide_name = flags & (1u32 << 0) != 0;
        let update_bid = flags & (1u32 << 2) != 0;
        let peer = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::InputPeer>::deserialize_depth(input, depth)?) } else { None };
        let gift_id = <i64>::deserialize_depth(input, depth)?;
        let bid_amount = <i64>::deserialize_depth(input, depth)?;
        let message = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, hide_name, update_bid, peer, gift_id, bid_amount, message })
    }
}
/// `inputStorePaymentPremiumSubscription` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStorePaymentPremiumSubscriptionConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `restore`.
    pub restore: bool,
    /// Field `upgrade`.
    pub upgrade: bool,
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
        let flags_out = (self.flags & !0x00000003) | if self.restore { 1u32 << 0 } else { 0 } | if self.upgrade { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let restore = flags & (1u32 << 0) != 0;
        let upgrade = flags & (1u32 << 1) != 0;
        Ok(Self { flags, restore, upgrade })
    }
}
/// `inputStorePaymentGiftPremium` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStorePaymentGiftPremiumConstructor {
    /// Field `user_id`.
    pub user_id: crate::generated::types::InputUser,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputStorePaymentPremiumGiftCodeConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000003) | if self.boost_peer.is_some() { 1u32 << 0 } else { 0 } | if self.message.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let users = <Vec<crate::generated::types::InputUser>>::deserialize_depth(input, depth)?;
        let boost_peer = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputPeer>::deserialize_depth(input, depth)?) } else { None };
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        let message = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, users, boost_peer, currency, amount, message })
    }
}
/// `inputStorePaymentPremiumGiveaway` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStorePaymentPremiumGiveawayConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000001f) | if self.only_new_subscribers { 1u32 << 0 } else { 0 } | if self.winners_are_visible { 1u32 << 3 } else { 0 } | if self.additional_peers.is_some() { 1u32 << 1 } else { 0 } | if self.countries_iso2.is_some() { 1u32 << 2 } else { 0 } | if self.prize_description.is_some() { 1u32 << 4 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, only_new_subscribers, winners_are_visible, boost_peer, additional_peers, countries_iso2, prize_description, random_id, until_date, currency, amount })
    }
}
/// `inputStorePaymentStarsTopup` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStorePaymentStarsTopupConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `stars`.
    pub stars: i64,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
    /// Field `spend_purpose_peer`.
    pub spend_purpose_peer: Option<crate::generated::types::InputPeer>,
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
        let flags_out = (self.flags & !0x00000001) | if self.spend_purpose_peer.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let stars = <i64>::deserialize_depth(input, depth)?;
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        let spend_purpose_peer = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputPeer>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, stars, currency, amount, spend_purpose_peer })
    }
}
/// `inputStorePaymentStarsGift` combinator.
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputStorePaymentStarsGiveawayConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000001f) | if self.only_new_subscribers { 1u32 << 0 } else { 0 } | if self.winners_are_visible { 1u32 << 3 } else { 0 } | if self.additional_peers.is_some() { 1u32 << 1 } else { 0 } | if self.countries_iso2.is_some() { 1u32 << 2 } else { 0 } | if self.prize_description.is_some() { 1u32 << 4 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, only_new_subscribers, winners_are_visible, stars, boost_peer, additional_peers, countries_iso2, prize_description, random_id, until_date, currency, amount, users })
    }
}
/// `inputStorePaymentAuthCode` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputStorePaymentAuthCodeConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000001) | if self.restore { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let restore = flags & (1u32 << 0) != 0;
        let phone_number = <crate::ByteString>::deserialize_depth(input, depth)?;
        let phone_code_hash = <crate::ByteString>::deserialize_depth(input, depth)?;
        let premium_days = <i32>::deserialize_depth(input, depth)?;
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { flags, restore, phone_number, phone_code_hash, premium_days, currency, amount })
    }
}
/// `paymentFormMethod` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PaymentFormMethodConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `title`.
    pub title: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiStatusEmptyConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiStatusConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `document_id`.
    pub document_id: i64,
    /// Field `until`.
    pub until: Option<i32>,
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
        let flags_out = (self.flags & !0x00000001) | if self.until.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let document_id = <i64>::deserialize_depth(input, depth)?;
        let until = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, document_id, until })
    }
}
/// `emojiStatusCollectible` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiStatusCollectibleConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000001) | if self.until.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, collectible_id, document_id, title, slug, pattern_document_id, center_color, edge_color, pattern_color, text_color, until })
    }
}
/// `inputEmojiStatusCollectible` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputEmojiStatusCollectibleConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `collectible_id`.
    pub collectible_id: i64,
    /// Field `until`.
    pub until: Option<i32>,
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
        let flags_out = (self.flags & !0x00000001) | if self.until.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let collectible_id = <i64>::deserialize_depth(input, depth)?;
        let until = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, collectible_id, until })
    }
}
/// `reactionEmpty` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ReactionEmptyConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct ReactionEmojiConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ReactionCustomEmojiConstructor {
    /// Field `document_id`.
    pub document_id: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ReactionPaidConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct ChatReactionsNoneConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct ChatReactionsAllConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `allow_custom`.
    pub allow_custom: bool,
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
        let flags_out = (self.flags & !0x00000001) | if self.allow_custom { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let allow_custom = flags & (1u32 << 0) != 0;
        Ok(Self { flags, allow_custom })
    }
}
/// `chatReactionsSome` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatReactionsSomeConstructor {
    /// Field `reactions`.
    pub reactions: Vec<crate::generated::types::Reaction>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmailVerifyPurposeLoginSetupConstructor {
    /// Field `phone_number`.
    pub phone_number: crate::ByteString,
    /// Field `phone_code_hash`.
    pub phone_code_hash: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmailVerifyPurposeLoginChangeConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmailVerifyPurposePassportConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmailVerificationCodeConstructor {
    /// Field `code`.
    pub code: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmailVerificationGoogleConstructor {
    /// Field `token`.
    pub token: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmailVerificationAppleConstructor {
    /// Field `token`.
    pub token: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PremiumSubscriptionOptionConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000000f) | if self.current { 1u32 << 1 } else { 0 } | if self.can_purchase_upgrade { 1u32 << 2 } else { 0 } | if self.transaction.is_some() { 1u32 << 3 } else { 0 } | if self.store_product.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let current = flags & (1u32 << 1) != 0;
        let can_purchase_upgrade = flags & (1u32 << 2) != 0;
        let transaction = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let months = <i32>::deserialize_depth(input, depth)?;
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        let bot_url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let store_product = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, current, can_purchase_upgrade, transaction, months, currency, amount, bot_url, store_product })
    }
}
/// `sendAsPeer` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SendAsPeerConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `premium_required`.
    pub premium_required: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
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
        let flags_out = (self.flags & !0x00000001) | if self.premium_required { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let premium_required = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        Ok(Self { flags, premium_required, peer })
    }
}
/// `messageExtendedMediaPreview` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageExtendedMediaPreviewConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `w`.
    pub w: Option<i32>,
    /// Field `h`.
    pub h: Option<i32>,
    /// Field `thumb`.
    pub thumb: Option<crate::generated::types::PhotoSize>,
    /// Field `video_duration`.
    pub video_duration: Option<i32>,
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
        let flags_out = (self.flags & !0x00000007) | if self.w.is_some() { 1u32 << 0 } else { 0 } | if self.h.is_some() { 1u32 << 0 } else { 0 } | if self.thumb.is_some() { 1u32 << 1 } else { 0 } | if self.video_duration.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.w {
            v.serialize(out);
        }
        if let Some(v) = &self.h {
            v.serialize(out);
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
        let _ = &flags;
        let w = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let h = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let thumb = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::PhotoSize>::deserialize_depth(input, depth)?) } else { None };
        let video_duration = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, w, h, thumb, video_duration })
    }
}
/// `messageExtendedMedia` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageExtendedMediaConstructor {
    /// Field `media`.
    pub media: crate::generated::types::MessageMedia,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StickerKeywordConstructor {
    /// Field `document_id`.
    pub document_id: i64,
    /// Field `keyword`.
    pub keyword: Vec<crate::ByteString>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct UsernameConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `editable`.
    pub editable: bool,
    /// Field `active`.
    pub active: bool,
    /// Field `username`.
    pub username: crate::ByteString,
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
        let flags_out = (self.flags & !0x00000003) | if self.editable { 1u32 << 0 } else { 0 } | if self.active { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let editable = flags & (1u32 << 0) != 0;
        let active = flags & (1u32 << 1) != 0;
        let username = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, editable, active, username })
    }
}
/// `forumTopicDeleted` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct ForumTopicDeletedConstructor {
    /// Field `id`.
    pub id: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ForumTopicConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x000000ff) | if self.my { 1u32 << 1 } else { 0 } | if self.closed { 1u32 << 2 } else { 0 } | if self.pinned { 1u32 << 3 } else { 0 } | if self.short { 1u32 << 5 } else { 0 } | if self.hidden { 1u32 << 6 } else { 0 } | if self.title_missing { 1u32 << 7 } else { 0 } | if self.icon_emoji_id.is_some() { 1u32 << 0 } else { 0 } | if self.draft.is_some() { 1u32 << 4 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, my, closed, pinned, short, hidden, title_missing, id, date, peer, title, icon_color, icon_emoji_id, top_message, read_inbox_max_id, read_outbox_max_id, unread_count, unread_mentions_count, unread_reactions_count, unread_poll_votes_count, from_id, notify_settings, draft })
    }
}
/// `defaultHistoryTTL` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct DefaultHistoryTTLConstructor {
    /// Field `period`.
    pub period: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ExportedContactTokenConstructor {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `expires`.
    pub expires: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct RequestPeerTypeUserConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `bot`.
    pub bot: Option<crate::generated::types::Bool>,
    /// Field `premium`.
    pub premium: Option<crate::generated::types::Bool>,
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
        let flags_out = (self.flags & !0x00000003) | if self.bot.is_some() { 1u32 << 0 } else { 0 } | if self.premium.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let bot = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let premium = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, bot, premium })
    }
}
/// `requestPeerTypeChat` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestPeerTypeChatConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000003f) | if self.creator { 1u32 << 0 } else { 0 } | if self.bot_participant { 1u32 << 5 } else { 0 } | if self.has_username.is_some() { 1u32 << 3 } else { 0 } | if self.forum.is_some() { 1u32 << 4 } else { 0 } | if self.user_admin_rights.is_some() { 1u32 << 1 } else { 0 } | if self.bot_admin_rights.is_some() { 1u32 << 2 } else { 0 };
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
        let _ = &flags;
        let creator = flags & (1u32 << 0) != 0;
        let bot_participant = flags & (1u32 << 5) != 0;
        let has_username = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let forum = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let user_admin_rights = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?) } else { None };
        let bot_admin_rights = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, creator, bot_participant, has_username, forum, user_admin_rights, bot_admin_rights })
    }
}
/// `requestPeerTypeBroadcast` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestPeerTypeBroadcastConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `creator`.
    pub creator: bool,
    /// Field `has_username`.
    pub has_username: Option<crate::generated::types::Bool>,
    /// Field `user_admin_rights`.
    pub user_admin_rights: Option<crate::generated::types::ChatAdminRights>,
    /// Field `bot_admin_rights`.
    pub bot_admin_rights: Option<crate::generated::types::ChatAdminRights>,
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
        let flags_out = (self.flags & !0x0000000f) | if self.creator { 1u32 << 0 } else { 0 } | if self.has_username.is_some() { 1u32 << 3 } else { 0 } | if self.user_admin_rights.is_some() { 1u32 << 1 } else { 0 } | if self.bot_admin_rights.is_some() { 1u32 << 2 } else { 0 };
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
        let _ = &flags;
        let creator = flags & (1u32 << 0) != 0;
        let has_username = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let user_admin_rights = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?) } else { None };
        let bot_admin_rights = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, creator, has_username, user_admin_rights, bot_admin_rights })
    }
}
/// `requestPeerTypeCreateBot` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestPeerTypeCreateBotConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `bot_managed`.
    pub bot_managed: bool,
    /// Field `suggested_name`.
    pub suggested_name: Option<crate::ByteString>,
    /// Field `suggested_username`.
    pub suggested_username: Option<crate::ByteString>,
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
        let flags_out = (self.flags & !0x00000007) | if self.bot_managed { 1u32 << 0 } else { 0 } | if self.suggested_name.is_some() { 1u32 << 1 } else { 0 } | if self.suggested_username.is_some() { 1u32 << 2 } else { 0 };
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
        let _ = &flags;
        let bot_managed = flags & (1u32 << 0) != 0;
        let suggested_name = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let suggested_username = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, bot_managed, suggested_name, suggested_username })
    }
}
/// `emojiListNotModified` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiListNotModifiedConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiListConstructor {
    /// Field `hash`.
    pub hash: i64,
    /// Field `document_id`.
    pub document_id: Vec<i64>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiGroupConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `icon_emoji_id`.
    pub icon_emoji_id: i64,
    /// Field `emoticons`.
    pub emoticons: Vec<crate::ByteString>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiGroupGreetingConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `icon_emoji_id`.
    pub icon_emoji_id: i64,
    /// Field `emoticons`.
    pub emoticons: Vec<crate::ByteString>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct EmojiGroupPremiumConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `icon_emoji_id`.
    pub icon_emoji_id: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct TextWithEntitiesConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `entities`.
    pub entities: Vec<crate::generated::types::MessageEntity>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct AutoSaveSettingsConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `photos`.
    pub photos: bool,
    /// Field `videos`.
    pub videos: bool,
    /// Field `video_max_size`.
    pub video_max_size: Option<i64>,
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
        let flags_out = (self.flags & !0x00000007) | if self.photos { 1u32 << 0 } else { 0 } | if self.videos { 1u32 << 1 } else { 0 } | if self.video_max_size.is_some() { 1u32 << 2 } else { 0 };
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
        let _ = &flags;
        let photos = flags & (1u32 << 0) != 0;
        let videos = flags & (1u32 << 1) != 0;
        let video_max_size = if flags & (1u32 << 2) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, photos, videos, video_max_size })
    }
}
/// `autoSaveException` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct AutoSaveExceptionConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `settings`.
    pub settings: crate::generated::types::AutoSaveSettings,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotAppIDConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputBotAppShortNameConstructor {
    /// Field `bot_id`.
    pub bot_id: crate::generated::types::InputUser,
    /// Field `short_name`.
    pub short_name: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct BotAppNotModifiedConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BotAppConstructor {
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
    /// Field `hash`.
    pub hash: i64,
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
        let _ = &flags;
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let short_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = <crate::generated::types::Photo>::deserialize_depth(input, depth)?;
        let document = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        let hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { flags, id, access_hash, short_name, title, description, photo, document, hash })
    }
}
/// `inlineBotWebView` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InlineBotWebViewConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ReadParticipantDateConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `date`.
    pub date: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputChatlistDialogFilterConstructor {
    /// Field `filter_id`.
    pub filter_id: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ExportedChatlistInviteConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `peers`.
    pub peers: Vec<crate::generated::types::Peer>,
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
        let flags_out = (self.flags & !0x00000000);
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
        let _ = &flags;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let peers = <Vec<crate::generated::types::Peer>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, title, url, peers })
    }
}
/// `messagePeerVote` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MessagePeerVoteConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `option`.
    pub option: crate::Bytes,
    /// Field `date`.
    pub date: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct MessagePeerVoteInputOptionConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct MessagePeerVoteMultipleConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `options`.
    pub options: Vec<crate::Bytes>,
    /// Field `date`.
    pub date: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StoryViewsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000001f) | if self.has_viewers { 1u32 << 1 } else { 0 } | if self.forwards_count.is_some() { 1u32 << 2 } else { 0 } | if self.reactions.is_some() { 1u32 << 3 } else { 0 } | if self.reactions_count.is_some() { 1u32 << 4 } else { 0 } | if self.recent_viewers.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let has_viewers = flags & (1u32 << 1) != 0;
        let views_count = <i32>::deserialize_depth(input, depth)?;
        let forwards_count = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reactions = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::generated::types::ReactionCount>>::deserialize_depth(input, depth)?) } else { None };
        let reactions_count = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let recent_viewers = if flags & (1u32 << 0) != 0 { Some(<Vec<i64>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, has_viewers, views_count, forwards_count, reactions, reactions_count, recent_viewers })
    }
}
/// `storyItemDeleted` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryItemDeletedConstructor {
    /// Field `id`.
    pub id: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StoryItemSkippedConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000300) | if self.close_friends { 1u32 << 8 } else { 0 } | if self.live { 1u32 << 9 } else { 0 };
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
        let _ = &flags;
        let close_friends = flags & (1u32 << 8) != 0;
        let live = flags & (1u32 << 9) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let expire_date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, close_friends, live, id, date, expire_date })
    }
}
/// `storyItem` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryItemConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x001fffaf) | if self.pinned { 1u32 << 5 } else { 0 } | if self.public { 1u32 << 7 } else { 0 } | if self.close_friends { 1u32 << 8 } else { 0 } | if self.min { 1u32 << 9 } else { 0 } | if self.noforwards { 1u32 << 10 } else { 0 } | if self.edited { 1u32 << 11 } else { 0 } | if self.contacts { 1u32 << 12 } else { 0 } | if self.selected_contacts { 1u32 << 13 } else { 0 } | if self.out { 1u32 << 16 } else { 0 } | if self.from_id.is_some() { 1u32 << 18 } else { 0 } | if self.fwd_from.is_some() { 1u32 << 17 } else { 0 } | if self.caption.is_some() { 1u32 << 0 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.media_areas.is_some() { 1u32 << 14 } else { 0 } | if self.privacy.is_some() { 1u32 << 2 } else { 0 } | if self.views.is_some() { 1u32 << 3 } else { 0 } | if self.sent_reaction.is_some() { 1u32 << 15 } else { 0 } | if self.albums.is_some() { 1u32 << 19 } else { 0 } | if self.music.is_some() { 1u32 << 20 } else { 0 };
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
        let _ = &flags;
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
        Ok(Self { flags, pinned, public, close_friends, min, noforwards, edited, contacts, selected_contacts, out, id, date, from_id, fwd_from, expire_date, caption, entities, media, media_areas, privacy, views, sent_reaction, albums, music })
    }
}
/// `storyView` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryViewConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000007) | if self.blocked { 1u32 << 0 } else { 0 } | if self.blocked_my_stories_from { 1u32 << 1 } else { 0 } | if self.reaction.is_some() { 1u32 << 2 } else { 0 };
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
        let _ = &flags;
        let blocked = flags & (1u32 << 0) != 0;
        let blocked_my_stories_from = flags & (1u32 << 1) != 0;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let reaction = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::Reaction>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, blocked, blocked_my_stories_from, user_id, date, reaction })
    }
}
/// `storyViewPublicForward` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryViewPublicForwardConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `blocked`.
    pub blocked: bool,
    /// Field `blocked_my_stories_from`.
    pub blocked_my_stories_from: bool,
    /// Field `message`.
    pub message: crate::generated::types::Message,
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
        let flags_out = (self.flags & !0x00000003) | if self.blocked { 1u32 << 0 } else { 0 } | if self.blocked_my_stories_from { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let blocked = flags & (1u32 << 0) != 0;
        let blocked_my_stories_from = flags & (1u32 << 1) != 0;
        let message = <crate::generated::types::Message>::deserialize_depth(input, depth)?;
        Ok(Self { flags, blocked, blocked_my_stories_from, message })
    }
}
/// `storyViewPublicRepost` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryViewPublicRepostConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `blocked`.
    pub blocked: bool,
    /// Field `blocked_my_stories_from`.
    pub blocked_my_stories_from: bool,
    /// Field `peer_id`.
    pub peer_id: crate::generated::types::Peer,
    /// Field `story`.
    pub story: crate::generated::types::StoryItem,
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
        let flags_out = (self.flags & !0x00000003) | if self.blocked { 1u32 << 0 } else { 0 } | if self.blocked_my_stories_from { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let blocked = flags & (1u32 << 0) != 0;
        let blocked_my_stories_from = flags & (1u32 << 1) != 0;
        let peer_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let story = <crate::generated::types::StoryItem>::deserialize_depth(input, depth)?;
        Ok(Self { flags, blocked, blocked_my_stories_from, peer_id, story })
    }
}
/// `inputReplyToMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputReplyToMessageConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x000000ff) | if self.top_msg_id.is_some() { 1u32 << 0 } else { 0 } | if self.reply_to_peer_id.is_some() { 1u32 << 1 } else { 0 } | if self.quote_text.is_some() { 1u32 << 2 } else { 0 } | if self.quote_entities.is_some() { 1u32 << 3 } else { 0 } | if self.quote_offset.is_some() { 1u32 << 4 } else { 0 } | if self.monoforum_peer_id.is_some() { 1u32 << 5 } else { 0 } | if self.todo_item_id.is_some() { 1u32 << 6 } else { 0 } | if self.poll_option.is_some() { 1u32 << 7 } else { 0 };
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
        let _ = &flags;
        let reply_to_msg_id = <i32>::deserialize_depth(input, depth)?;
        let top_msg_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reply_to_peer_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::InputPeer>::deserialize_depth(input, depth)?) } else { None };
        let quote_text = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let quote_entities = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let quote_offset = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let monoforum_peer_id = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::InputPeer>::deserialize_depth(input, depth)?) } else { None };
        let todo_item_id = if flags & (1u32 << 6) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let poll_option = if flags & (1u32 << 7) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, reply_to_msg_id, top_msg_id, reply_to_peer_id, quote_text, quote_entities, quote_offset, monoforum_peer_id, todo_item_id, poll_option })
    }
}
/// `inputReplyToStory` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputReplyToStoryConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `story_id`.
    pub story_id: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputReplyToMonoForumConstructor {
    /// Field `monoforum_peer_id`.
    pub monoforum_peer_id: crate::generated::types::InputPeer,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ExportedStoryLinkConstructor {
    /// Field `link`.
    pub link: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StoriesStealthModeConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `active_until_date`.
    pub active_until_date: Option<i32>,
    /// Field `cooldown_until_date`.
    pub cooldown_until_date: Option<i32>,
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
        let flags_out = (self.flags & !0x00000003) | if self.active_until_date.is_some() { 1u32 << 0 } else { 0 } | if self.cooldown_until_date.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let active_until_date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let cooldown_until_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, active_until_date, cooldown_until_date })
    }
}
/// `mediaAreaCoordinates` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MediaAreaCoordinatesConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000001) | if self.radius.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let x = <f64>::deserialize_depth(input, depth)?;
        let y = <f64>::deserialize_depth(input, depth)?;
        let w = <f64>::deserialize_depth(input, depth)?;
        let h = <f64>::deserialize_depth(input, depth)?;
        let rotation = <f64>::deserialize_depth(input, depth)?;
        let radius = if flags & (1u32 << 0) != 0 { Some(<f64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, x, y, w, h, rotation, radius })
    }
}
/// `mediaAreaVenue` combinator.
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputMediaAreaVenueConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `query_id`.
    pub query_id: i64,
    /// Field `result_id`.
    pub result_id: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct MediaAreaGeoPointConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `geo`.
    pub geo: crate::generated::types::GeoPoint,
    /// Field `address`.
    pub address: Option<crate::generated::types::GeoPointAddress>,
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
        let flags_out = (self.flags & !0x00000001) | if self.address.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let coordinates = <crate::generated::types::MediaAreaCoordinates>::deserialize_depth(input, depth)?;
        let geo = <crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?;
        let address = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::GeoPointAddress>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, coordinates, geo, address })
    }
}
/// `mediaAreaSuggestedReaction` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MediaAreaSuggestedReactionConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `dark`.
    pub dark: bool,
    /// Field `flipped`.
    pub flipped: bool,
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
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
        let flags_out = (self.flags & !0x00000003) | if self.dark { 1u32 << 0 } else { 0 } | if self.flipped { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let dark = flags & (1u32 << 0) != 0;
        let flipped = flags & (1u32 << 1) != 0;
        let coordinates = <crate::generated::types::MediaAreaCoordinates>::deserialize_depth(input, depth)?;
        let reaction = <crate::generated::types::Reaction>::deserialize_depth(input, depth)?;
        Ok(Self { flags, dark, flipped, coordinates, reaction })
    }
}
/// `mediaAreaChannelPost` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MediaAreaChannelPostConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `msg_id`.
    pub msg_id: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputMediaAreaChannelPostConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `channel`.
    pub channel: crate::generated::types::InputChannel,
    /// Field `msg_id`.
    pub msg_id: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct MediaAreaUrlConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `url`.
    pub url: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub struct MediaAreaStarGiftConstructor {
    /// Field `coordinates`.
    pub coordinates: crate::generated::types::MediaAreaCoordinates,
    /// Field `slug`.
    pub slug: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PeerStoriesConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `max_read_id`.
    pub max_read_id: Option<i32>,
    /// Field `stories`.
    pub stories: Vec<crate::generated::types::StoryItem>,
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
        let flags_out = (self.flags & !0x00000001) | if self.max_read_id.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let max_read_id = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let stories = <Vec<crate::generated::types::StoryItem>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, peer, max_read_id, stories })
    }
}
/// `premiumGiftCodeOption` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PremiumGiftCodeOptionConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000003) | if self.store_product.is_some() { 1u32 << 0 } else { 0 } | if self.store_quantity.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let users = <i32>::deserialize_depth(input, depth)?;
        let months = <i32>::deserialize_depth(input, depth)?;
        let store_product = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let store_quantity = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { flags, users, months, store_product, store_quantity, currency, amount })
    }
}
/// `prepaidGiveaway` combinator.
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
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
/// `boost` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BoostConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `gift`.
    pub gift: bool,
    /// Field `giveaway`.
    pub giveaway: bool,
    /// Field `unclaimed`.
    pub unclaimed: bool,
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `user_id`.
    pub user_id: Option<i64>,
    /// Field `giveaway_msg_id`.
    pub giveaway_msg_id: Option<i32>,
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
        let flags_out = (self.flags & !0x0000007f) | if self.gift { 1u32 << 1 } else { 0 } | if self.giveaway { 1u32 << 2 } else { 0 } | if self.unclaimed { 1u32 << 3 } else { 0 } | if self.user_id.is_some() { 1u32 << 0 } else { 0 } | if self.giveaway_msg_id.is_some() { 1u32 << 2 } else { 0 } | if self.used_gift_slug.is_some() { 1u32 << 4 } else { 0 } | if self.multiplier.is_some() { 1u32 << 5 } else { 0 } | if self.stars.is_some() { 1u32 << 6 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        if let Some(v) = &self.user_id {
            v.serialize(out);
        }
        if let Some(v) = &self.giveaway_msg_id {
            v.serialize(out);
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
        let _ = &flags;
        let gift = flags & (1u32 << 1) != 0;
        let giveaway = flags & (1u32 << 2) != 0;
        let unclaimed = flags & (1u32 << 3) != 0;
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let user_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let giveaway_msg_id = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let date = <i32>::deserialize_depth(input, depth)?;
        let expires = <i32>::deserialize_depth(input, depth)?;
        let used_gift_slug = if flags & (1u32 << 4) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let multiplier = if flags & (1u32 << 5) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let stars = if flags & (1u32 << 6) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, gift, giveaway, unclaimed, id, user_id, giveaway_msg_id, date, expires, used_gift_slug, multiplier, stars })
    }
}
/// `myBoost` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MyBoostConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000003) | if self.peer.is_some() { 1u32 << 0 } else { 0 } | if self.cooldown_until_date.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let slot = <i32>::deserialize_depth(input, depth)?;
        let peer = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let date = <i32>::deserialize_depth(input, depth)?;
        let expires = <i32>::deserialize_depth(input, depth)?;
        let cooldown_until_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, slot, peer, date, expires, cooldown_until_date })
    }
}
/// `storyFwdHeader` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryFwdHeaderConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `modified`.
    pub modified: bool,
    /// Field `from`.
    pub from: Option<crate::generated::types::Peer>,
    /// Field `from_name`.
    pub from_name: Option<crate::ByteString>,
    /// Field `story_id`.
    pub story_id: Option<i32>,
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
        let flags_out = (self.flags & !0x0000000f) | if self.modified { 1u32 << 3 } else { 0 } | if self.from.is_some() { 1u32 << 0 } else { 0 } | if self.from_name.is_some() { 1u32 << 1 } else { 0 } | if self.story_id.is_some() { 1u32 << 2 } else { 0 };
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
        let _ = &flags;
        let modified = flags & (1u32 << 3) != 0;
        let from = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let from_name = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let story_id = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, modified, from, from_name, story_id })
    }
}
/// `postInteractionCountersMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub struct PublicForwardMessageConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PublicForwardStoryConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `story`.
    pub story: crate::generated::types::StoryItem,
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
#[derive(Debug, Clone, PartialEq)]
pub struct PeerColorConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `color`.
    pub color: Option<i32>,
    /// Field `background_emoji_id`.
    pub background_emoji_id: Option<i64>,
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
        let flags_out = (self.flags & !0x00000003) | if self.color.is_some() { 1u32 << 0 } else { 0 } | if self.background_emoji_id.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let color = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let background_emoji_id = if flags & (1u32 << 1) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, color, background_emoji_id })
    }
}
/// `peerColorCollectible` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct PeerColorCollectibleConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x00000003) | if self.dark_accent_color.is_some() { 1u32 << 0 } else { 0 } | if self.dark_colors.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let collectible_id = <i64>::deserialize_depth(input, depth)?;
        let gift_emoji_id = <i64>::deserialize_depth(input, depth)?;
        let background_emoji_id = <i64>::deserialize_depth(input, depth)?;
        let accent_color = <i32>::deserialize_depth(input, depth)?;
        let colors = <Vec<i32>>::deserialize_depth(input, depth)?;
        let dark_accent_color = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let dark_colors = if flags & (1u32 << 1) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, collectible_id, gift_emoji_id, background_emoji_id, accent_color, colors, dark_accent_color, dark_colors })
    }
}
/// `inputPeerColorCollectible` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputPeerColorCollectibleConstructor {
    /// Field `collectible_id`.
    pub collectible_id: i64,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StoryReactionConstructor {
    /// Field `peer_id`.
    pub peer_id: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StoryReactionPublicForwardConstructor {
    /// Field `message`.
    pub message: crate::generated::types::Message,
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
#[derive(Debug, Clone, PartialEq)]
pub struct StoryReactionPublicRepostConstructor {
    /// Field `peer_id`.
    pub peer_id: crate::generated::types::Peer,
    /// Field `story`.
    pub story: crate::generated::types::StoryItem,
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
#[derive(Debug, Clone, PartialEq)]
pub struct SavedDialogConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `pinned`.
    pub pinned: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `top_message`.
    pub top_message: i32,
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
        let flags_out = (self.flags & !0x00000004) | if self.pinned { 1u32 << 2 } else { 0 };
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
        let _ = &flags;
        let pinned = flags & (1u32 << 2) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let top_message = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, pinned, peer, top_message })
    }
}
/// `monoForumDialog` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct MonoForumDialogConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000001a) | if self.unread_mark { 1u32 << 3 } else { 0 } | if self.nopaid_messages_exception { 1u32 << 4 } else { 0 } | if self.draft.is_some() { 1u32 << 1 } else { 0 };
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
        let _ = &flags;
        let unread_mark = flags & (1u32 << 3) != 0;
        let nopaid_messages_exception = flags & (1u32 << 4) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let top_message = <i32>::deserialize_depth(input, depth)?;
        let read_inbox_max_id = <i32>::deserialize_depth(input, depth)?;
        let read_outbox_max_id = <i32>::deserialize_depth(input, depth)?;
        let unread_count = <i32>::deserialize_depth(input, depth)?;
        let unread_reactions_count = <i32>::deserialize_depth(input, depth)?;
        let draft = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::DraftMessage>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, unread_mark, nopaid_messages_exception, peer, top_message, read_inbox_max_id, read_outbox_max_id, unread_count, unread_reactions_count, draft })
    }
}
/// `savedReactionTag` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedReactionTagConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `reaction`.
    pub reaction: crate::generated::types::Reaction,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `count`.
    pub count: i32,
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
        let flags_out = (self.flags & !0x00000001) | if self.title.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let reaction = <crate::generated::types::Reaction>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { flags, reaction, title, count })
    }
}
/// `outboxReadDate` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct OutboxReadDateConstructor {
    /// Field `date`.
    pub date: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct SmsJobConstructor {
    /// Field `job_id`.
    pub job_id: crate::ByteString,
    /// Field `phone_number`.
    pub phone_number: crate::ByteString,
    /// Field `text`.
    pub text: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct BusinessWeeklyOpenConstructor {
    /// Field `start_minute`.
    pub start_minute: i32,
    /// Field `end_minute`.
    pub end_minute: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct BusinessWorkHoursConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `open_now`.
    pub open_now: bool,
    /// Field `timezone_id`.
    pub timezone_id: crate::ByteString,
    /// Field `weekly_open`.
    pub weekly_open: Vec<crate::generated::types::BusinessWeeklyOpen>,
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
        let flags_out = (self.flags & !0x00000001) | if self.open_now { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let open_now = flags & (1u32 << 0) != 0;
        let timezone_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let weekly_open = <Vec<crate::generated::types::BusinessWeeklyOpen>>::deserialize_depth(input, depth)?;
        Ok(Self { flags, open_now, timezone_id, weekly_open })
    }
}
/// `businessLocation` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BusinessLocationConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `geo_point`.
    pub geo_point: Option<crate::generated::types::GeoPoint>,
    /// Field `address`.
    pub address: crate::ByteString,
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
        let flags_out = (self.flags & !0x00000001) | if self.geo_point.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let geo_point = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?) } else { None };
        let address = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { flags, geo_point, address })
    }
}
/// `inputBusinessRecipients` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBusinessRecipientsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000003f) | if self.existing_chats { 1u32 << 0 } else { 0 } | if self.new_chats { 1u32 << 1 } else { 0 } | if self.contacts { 1u32 << 2 } else { 0 } | if self.non_contacts { 1u32 << 3 } else { 0 } | if self.exclude_selected { 1u32 << 5 } else { 0 } | if self.users.is_some() { 1u32 << 4 } else { 0 };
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
        let _ = &flags;
        let existing_chats = flags & (1u32 << 0) != 0;
        let new_chats = flags & (1u32 << 1) != 0;
        let contacts = flags & (1u32 << 2) != 0;
        let non_contacts = flags & (1u32 << 3) != 0;
        let exclude_selected = flags & (1u32 << 5) != 0;
        let users = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::InputUser>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, existing_chats, new_chats, contacts, non_contacts, exclude_selected, users })
    }
}
/// `businessRecipients` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BusinessRecipientsConstructor {
    /// Field `flags`.
    pub flags: u32,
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
        let flags_out = (self.flags & !0x0000003f) | if self.existing_chats { 1u32 << 0 } else { 0 } | if self.new_chats { 1u32 << 1 } else { 0 } | if self.contacts { 1u32 << 2 } else { 0 } | if self.non_contacts { 1u32 << 3 } else { 0 } | if self.exclude_selected { 1u32 << 5 } else { 0 } | if self.users.is_some() { 1u32 << 4 } else { 0 };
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
        let _ = &flags;
        let existing_chats = flags & (1u32 << 0) != 0;
        let new_chats = flags & (1u32 << 1) != 0;
        let contacts = flags & (1u32 << 2) != 0;
        let non_contacts = flags & (1u32 << 3) != 0;
        let exclude_selected = flags & (1u32 << 5) != 0;
        let users = if flags & (1u32 << 4) != 0 { Some(<Vec<i64>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, existing_chats, new_chats, contacts, non_contacts, exclude_selected, users })
    }
}
/// `businessAwayMessageScheduleAlways` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BusinessAwayMessageScheduleAlwaysConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BusinessAwayMessageScheduleOutsideWorkHoursConstructor {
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
#[derive(Debug, Clone, PartialEq)]
pub struct BusinessAwayMessageScheduleCustomConstructor {
    /// Field `start_date`.
    pub start_date: i32,
    /// Field `end_date`.
    pub end_date: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputBusinessGreetingMessageConstructor {
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
    /// Field `recipients`.
    pub recipients: crate::generated::types::InputBusinessRecipients,
    /// Field `no_activity_days`.
    pub no_activity_days: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct BusinessGreetingMessageConstructor {
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
    /// Field `recipients`.
    pub recipients: crate::generated::types::BusinessRecipients,
    /// Field `no_activity_days`.
    pub no_activity_days: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputBusinessAwayMessageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `offline_only`.
    pub offline_only: bool,
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
    /// Field `schedule`.
    pub schedule: crate::generated::types::BusinessAwayMessageSchedule,
    /// Field `recipients`.
    pub recipients: crate::generated::types::InputBusinessRecipients,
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
        let flags_out = (self.flags & !0x00000001) | if self.offline_only { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let offline_only = flags & (1u32 << 0) != 0;
        let shortcut_id = <i32>::deserialize_depth(input, depth)?;
        let schedule = <crate::generated::types::BusinessAwayMessageSchedule>::deserialize_depth(input, depth)?;
        let recipients = <crate::generated::types::InputBusinessRecipients>::deserialize_depth(input, depth)?;
        Ok(Self { flags, offline_only, shortcut_id, schedule, recipients })
    }
}
/// `businessAwayMessage` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BusinessAwayMessageConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `offline_only`.
    pub offline_only: bool,
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
    /// Field `schedule`.
    pub schedule: crate::generated::types::BusinessAwayMessageSchedule,
    /// Field `recipients`.
    pub recipients: crate::generated::types::BusinessRecipients,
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
        let flags_out = (self.flags & !0x00000001) | if self.offline_only { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let offline_only = flags & (1u32 << 0) != 0;
        let shortcut_id = <i32>::deserialize_depth(input, depth)?;
        let schedule = <crate::generated::types::BusinessAwayMessageSchedule>::deserialize_depth(input, depth)?;
        let recipients = <crate::generated::types::BusinessRecipients>::deserialize_depth(input, depth)?;
        Ok(Self { flags, offline_only, shortcut_id, schedule, recipients })
    }
}
/// `timezone` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TimezoneConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `name`.
    pub name: crate::ByteString,
    /// Field `utc_offset`.
    pub utc_offset: i32,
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputQuickReplyShortcutConstructor {
    /// Field `shortcut`.
    pub shortcut: crate::ByteString,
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
#[derive(Debug, Clone, PartialEq)]
pub struct InputQuickReplyShortcutIdConstructor {
    /// Field `shortcut_id`.
    pub shortcut_id: i32,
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
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectedBotConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `recipients`.
    pub recipients: crate::generated::types::BusinessBotRecipients,
    /// Field `rights`.
    pub rights: crate::generated::types::BusinessBotRights,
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
        let flags_out = (self.flags & !0x00000000);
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
        let _ = &flags;
        let bot_id = <i64>::deserialize_depth(input, depth)?;
        let recipients = <crate::generated::types::BusinessBotRecipients>::deserialize_depth(input, depth)?;
        let rights = <crate::generated::types::BusinessBotRights>::deserialize_depth(input, depth)?;
        Ok(Self { flags, bot_id, recipients, rights })
    }
}
/// `birthday` combinator.
#[derive(Debug, Clone, PartialEq)]
pub struct BirthdayConstructor {
    /// Field `flags`.
    pub flags: u32,
    /// Field `day`.
    pub day: i32,
    /// Field `month`.
    pub month: i32,
    /// Field `year`.
    pub year: Option<i32>,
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
        let flags_out = (self.flags & !0x00000001) | if self.year.is_some() { 1u32 << 0 } else { 0 };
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
        let _ = &flags;
        let day = <i32>::deserialize_depth(input, depth)?;
        let month = <i32>::deserialize_depth(input, depth)?;
        let year = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { flags, day, month, year })
    }
}
