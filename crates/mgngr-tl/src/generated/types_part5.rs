/// `starsTransactionPeerPremiumBot` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionPeerPremiumBotConstructor {
}
impl std::fmt::Debug for StarsTransactionPeerPremiumBotConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionPeerPremiumBotConstructor")
            .finish()
    }
}
impl StarsTransactionPeerPremiumBotConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x250dbaf8;
}
impl crate::Serialize for StarsTransactionPeerPremiumBotConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarsTransactionPeerPremiumBotConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `starsTransactionPeerFragment` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionPeerFragmentConstructor {
}
impl std::fmt::Debug for StarsTransactionPeerFragmentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionPeerFragmentConstructor")
            .finish()
    }
}
impl StarsTransactionPeerFragmentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe92fd902;
}
impl crate::Serialize for StarsTransactionPeerFragmentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarsTransactionPeerFragmentConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `starsTransactionPeer` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
}
impl std::fmt::Debug for StarsTransactionPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionPeerConstructor")
            .field("peer", &self.peer)
            .finish()
    }
}
impl StarsTransactionPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd80da15d;
}
impl crate::Serialize for StarsTransactionPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
    }
}
impl crate::Deserialize for StarsTransactionPeerConstructor {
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
/// `starsTransactionPeerAds` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionPeerAdsConstructor {
}
impl std::fmt::Debug for StarsTransactionPeerAdsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionPeerAdsConstructor")
            .finish()
    }
}
impl StarsTransactionPeerAdsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x60682812;
}
impl crate::Serialize for StarsTransactionPeerAdsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarsTransactionPeerAdsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `starsTransactionPeerAPI` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionPeerAPIConstructor {
}
impl std::fmt::Debug for StarsTransactionPeerAPIConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionPeerAPIConstructor")
            .finish()
    }
}
impl StarsTransactionPeerAPIConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf9677aad;
}
impl crate::Serialize for StarsTransactionPeerAPIConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarsTransactionPeerAPIConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `starsTopupOption` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsTopupOptionConstructor {
    /// Field `extended`.
    pub extended: bool,
    /// Field `stars`.
    pub stars: i64,
    /// Field `store_product`.
    pub store_product: Option<crate::ByteString>,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
}
impl std::fmt::Debug for StarsTopupOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTopupOptionConstructor")
            .field("extended", &self.extended)
            .field("stars", &self.stars)
            .field("store_product", &self.store_product)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .finish()
    }
}
impl StarsTopupOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0bd915c0;
}
impl crate::Serialize for StarsTopupOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.extended { 1u32 << 1 } else { 0 } | if self.store_product.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.stars.serialize(out);
        if let Some(v) = &self.store_product {
            v.serialize(out);
        }
        self.currency.serialize(out);
        self.amount.serialize(out);
    }
}
impl crate::Deserialize for StarsTopupOptionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let extended = flags & (1u32 << 1) != 0;
        let stars = <i64>::deserialize_depth(input, depth)?;
        let store_product = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { extended, stars, store_product, currency, amount })
    }
}
/// Fields sharing bit 5 of `flags` in `starsTransaction`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionConstructorFlags5 {
    /// Field `transaction_date`.
    pub transaction_date: i32,
    /// Field `transaction_url`.
    pub transaction_url: crate::ByteString,
}
impl std::fmt::Debug for StarsTransactionConstructorFlags5 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionConstructorFlags5")
            .field("transaction_date", &self.transaction_date)
            .field("transaction_url", &self.transaction_url)
            .finish()
    }
}
/// Fields sharing bit 17 of `flags` in `starsTransaction`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionConstructorFlags17 {
    /// Field `starref_peer`.
    pub starref_peer: crate::generated::types::Peer,
    /// Field `starref_amount`.
    pub starref_amount: crate::generated::types::StarsAmount,
}
impl std::fmt::Debug for StarsTransactionConstructorFlags17 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionConstructorFlags17")
            .field("starref_peer", &self.starref_peer)
            .field("starref_amount", &self.starref_amount)
            .finish()
    }
}
/// Fields sharing bit 23 of `flags` in `starsTransaction`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionConstructorFlags23 {
    /// Field `ads_proceeds_from_date`.
    pub ads_proceeds_from_date: i32,
    /// Field `ads_proceeds_to_date`.
    pub ads_proceeds_to_date: i32,
}
impl std::fmt::Debug for StarsTransactionConstructorFlags23 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionConstructorFlags23")
            .field("ads_proceeds_from_date", &self.ads_proceeds_from_date)
            .field("ads_proceeds_to_date", &self.ads_proceeds_to_date)
            .finish()
    }
}
/// `starsTransaction` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsTransactionConstructor {
    /// Field `refund`.
    pub refund: bool,
    /// Field `pending`.
    pub pending: bool,
    /// Field `failed`.
    pub failed: bool,
    /// Field `gift`.
    pub gift: bool,
    /// Field `reaction`.
    pub reaction: bool,
    /// Field `stargift_upgrade`.
    pub stargift_upgrade: bool,
    /// Field `business_transfer`.
    pub business_transfer: bool,
    /// Field `stargift_resale`.
    pub stargift_resale: bool,
    /// Field `posts_search`.
    pub posts_search: bool,
    /// Field `stargift_prepaid_upgrade`.
    pub stargift_prepaid_upgrade: bool,
    /// Field `stargift_drop_original_details`.
    pub stargift_drop_original_details: bool,
    /// Field `phonegroup_message`.
    pub phonegroup_message: bool,
    /// Field `stargift_auction_bid`.
    pub stargift_auction_bid: bool,
    /// Field `offer`.
    pub offer: bool,
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `amount`.
    pub amount: crate::generated::types::StarsAmount,
    /// Field `date`.
    pub date: i32,
    /// Field `peer`.
    pub peer: crate::generated::types::StarsTransactionPeer,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `description`.
    pub description: Option<crate::ByteString>,
    /// Field `photo`.
    pub photo: Option<crate::generated::types::WebDocument>,
    /// Shared-bit group for bit 5 of `flags`.
    pub flags_bit5: Option<StarsTransactionConstructorFlags5>,
    /// Field `bot_payload`.
    pub bot_payload: Option<crate::Bytes>,
    /// Field `msg_id`.
    pub msg_id: Option<i32>,
    /// Field `extended_media`.
    pub extended_media: Option<Vec<crate::generated::types::MessageMedia>>,
    /// Field `subscription_period`.
    pub subscription_period: Option<i32>,
    /// Field `giveaway_post_id`.
    pub giveaway_post_id: Option<i32>,
    /// Field `stargift`.
    pub stargift: Option<crate::generated::types::StarGift>,
    /// Field `floodskip_number`.
    pub floodskip_number: Option<i32>,
    /// Field `starref_commission_permille`.
    pub starref_commission_permille: Option<i32>,
    /// Shared-bit group for bit 17 of `flags`.
    pub flags_bit17: Option<StarsTransactionConstructorFlags17>,
    /// Field `paid_messages`.
    pub paid_messages: Option<i32>,
    /// Field `premium_gift_months`.
    pub premium_gift_months: Option<i32>,
    /// Shared-bit group for bit 23 of `flags`.
    pub flags_bit23: Option<StarsTransactionConstructorFlags23>,
}
impl std::fmt::Debug for StarsTransactionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTransactionConstructor")
            .field("refund", &self.refund)
            .field("pending", &self.pending)
            .field("failed", &self.failed)
            .field("gift", &self.gift)
            .field("reaction", &self.reaction)
            .field("stargift_upgrade", &self.stargift_upgrade)
            .field("business_transfer", &self.business_transfer)
            .field("stargift_resale", &self.stargift_resale)
            .field("posts_search", &self.posts_search)
            .field("stargift_prepaid_upgrade", &self.stargift_prepaid_upgrade)
            .field("stargift_drop_original_details", &self.stargift_drop_original_details)
            .field("phonegroup_message", &self.phonegroup_message)
            .field("stargift_auction_bid", &self.stargift_auction_bid)
            .field("offer", &self.offer)
            .field("id", &self.id)
            .field("amount", &self.amount)
            .field("date", &self.date)
            .field("peer", &self.peer)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("photo", &self.photo)
            .field("flags_bit5", &self.flags_bit5)
            .field("bot_payload", &format_args!("<redacted>"))
            .field("msg_id", &self.msg_id)
            .field("extended_media", &self.extended_media)
            .field("subscription_period", &self.subscription_period)
            .field("giveaway_post_id", &self.giveaway_post_id)
            .field("stargift", &self.stargift)
            .field("floodskip_number", &self.floodskip_number)
            .field("starref_commission_permille", &self.starref_commission_permille)
            .field("flags_bit17", &self.flags_bit17)
            .field("paid_messages", &self.paid_messages)
            .field("premium_gift_months", &self.premium_gift_months)
            .field("flags_bit23", &self.flags_bit23)
            .finish()
    }
}
impl StarsTransactionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x13659eb0;
}
impl crate::Serialize for StarsTransactionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.refund { 1u32 << 3 } else { 0 } | if self.pending { 1u32 << 4 } else { 0 } | if self.failed { 1u32 << 6 } else { 0 } | if self.gift { 1u32 << 10 } else { 0 } | if self.reaction { 1u32 << 11 } else { 0 } | if self.stargift_upgrade { 1u32 << 18 } else { 0 } | if self.business_transfer { 1u32 << 21 } else { 0 } | if self.stargift_resale { 1u32 << 22 } else { 0 } | if self.posts_search { 1u32 << 24 } else { 0 } | if self.stargift_prepaid_upgrade { 1u32 << 25 } else { 0 } | if self.stargift_drop_original_details { 1u32 << 26 } else { 0 } | if self.phonegroup_message { 1u32 << 27 } else { 0 } | if self.stargift_auction_bid { 1u32 << 28 } else { 0 } | if self.offer { 1u32 << 29 } else { 0 } | if self.title.is_some() { 1u32 << 0 } else { 0 } | if self.description.is_some() { 1u32 << 1 } else { 0 } | if self.photo.is_some() { 1u32 << 2 } else { 0 } | if self.flags_bit5.is_some() { 1u32 << 5 } else { 0 } | if self.bot_payload.is_some() { 1u32 << 7 } else { 0 } | if self.msg_id.is_some() { 1u32 << 8 } else { 0 } | if self.extended_media.is_some() { 1u32 << 9 } else { 0 } | if self.subscription_period.is_some() { 1u32 << 12 } else { 0 } | if self.giveaway_post_id.is_some() { 1u32 << 13 } else { 0 } | if self.stargift.is_some() { 1u32 << 14 } else { 0 } | if self.floodskip_number.is_some() { 1u32 << 15 } else { 0 } | if self.starref_commission_permille.is_some() { 1u32 << 16 } else { 0 } | if self.flags_bit17.is_some() { 1u32 << 17 } else { 0 } | if self.paid_messages.is_some() { 1u32 << 19 } else { 0 } | if self.premium_gift_months.is_some() { 1u32 << 20 } else { 0 } | if self.flags_bit23.is_some() { 1u32 << 23 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.amount.serialize(out);
        self.date.serialize(out);
        self.peer.serialize(out);
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.description {
            v.serialize(out);
        }
        if let Some(v) = &self.photo {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit5 {
            g.transaction_date.serialize(out);
        }
        if let Some(g) = &self.flags_bit5 {
            g.transaction_url.serialize(out);
        }
        if let Some(v) = &self.bot_payload {
            v.serialize(out);
        }
        if let Some(v) = &self.msg_id {
            v.serialize(out);
        }
        if let Some(v) = &self.extended_media {
            v.serialize(out);
        }
        if let Some(v) = &self.subscription_period {
            v.serialize(out);
        }
        if let Some(v) = &self.giveaway_post_id {
            v.serialize(out);
        }
        if let Some(v) = &self.stargift {
            v.serialize(out);
        }
        if let Some(v) = &self.floodskip_number {
            v.serialize(out);
        }
        if let Some(v) = &self.starref_commission_permille {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit17 {
            g.starref_peer.serialize(out);
        }
        if let Some(g) = &self.flags_bit17 {
            g.starref_amount.serialize(out);
        }
        if let Some(v) = &self.paid_messages {
            v.serialize(out);
        }
        if let Some(v) = &self.premium_gift_months {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit23 {
            g.ads_proceeds_from_date.serialize(out);
        }
        if let Some(g) = &self.flags_bit23 {
            g.ads_proceeds_to_date.serialize(out);
        }
    }
}
impl crate::Deserialize for StarsTransactionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        if flags & !0x3fffffff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x3fffffff)); }
        let refund = flags & (1u32 << 3) != 0;
        let pending = flags & (1u32 << 4) != 0;
        let failed = flags & (1u32 << 6) != 0;
        let gift = flags & (1u32 << 10) != 0;
        let reaction = flags & (1u32 << 11) != 0;
        let stargift_upgrade = flags & (1u32 << 18) != 0;
        let business_transfer = flags & (1u32 << 21) != 0;
        let stargift_resale = flags & (1u32 << 22) != 0;
        let posts_search = flags & (1u32 << 24) != 0;
        let stargift_prepaid_upgrade = flags & (1u32 << 25) != 0;
        let stargift_drop_original_details = flags & (1u32 << 26) != 0;
        let phonegroup_message = flags & (1u32 << 27) != 0;
        let stargift_auction_bid = flags & (1u32 << 28) != 0;
        let offer = flags & (1u32 << 29) != 0;
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <crate::generated::types::StarsAmount>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let peer = <crate::generated::types::StarsTransactionPeer>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let photo = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::WebDocument>::deserialize_depth(input, depth)?) } else { None };
        let transaction_date = if flags & (1u32 << 5) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let transaction_url = if flags & (1u32 << 5) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let bot_payload = if flags & (1u32 << 7) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        let msg_id = if flags & (1u32 << 8) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let extended_media = if flags & (1u32 << 9) != 0 { Some(<Vec<crate::generated::types::MessageMedia>>::deserialize_depth(input, depth)?) } else { None };
        let subscription_period = if flags & (1u32 << 12) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let giveaway_post_id = if flags & (1u32 << 13) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let stargift = if flags & (1u32 << 14) != 0 { Some(<crate::generated::types::StarGift>::deserialize_depth(input, depth)?) } else { None };
        let floodskip_number = if flags & (1u32 << 15) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let starref_commission_permille = if flags & (1u32 << 16) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let starref_peer = if flags & (1u32 << 17) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let starref_amount = if flags & (1u32 << 17) != 0 { Some(<crate::generated::types::StarsAmount>::deserialize_depth(input, depth)?) } else { None };
        let paid_messages = if flags & (1u32 << 19) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let premium_gift_months = if flags & (1u32 << 20) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let ads_proceeds_from_date = if flags & (1u32 << 23) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let ads_proceeds_to_date = if flags & (1u32 << 23) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { refund, pending, failed, gift, reaction, stargift_upgrade, business_transfer, stargift_resale, posts_search, stargift_prepaid_upgrade, stargift_drop_original_details, phonegroup_message, stargift_auction_bid, offer, id, amount, date, peer, title, description, photo, flags_bit5: match (transaction_date, transaction_url) { (Some(transaction_date), Some(transaction_url)) => Some(StarsTransactionConstructorFlags5 { transaction_date, transaction_url }), _ => None }, bot_payload, msg_id, extended_media, subscription_period, giveaway_post_id, stargift, floodskip_number, starref_commission_permille, flags_bit17: match (starref_peer, starref_amount) { (Some(starref_peer), Some(starref_amount)) => Some(StarsTransactionConstructorFlags17 { starref_peer, starref_amount }), _ => None }, paid_messages, premium_gift_months, flags_bit23: match (ads_proceeds_from_date, ads_proceeds_to_date) { (Some(ads_proceeds_from_date), Some(ads_proceeds_to_date)) => Some(StarsTransactionConstructorFlags23 { ads_proceeds_from_date, ads_proceeds_to_date }), _ => None } })
    }
}
/// `foundStory` combinator.
#[derive(Clone, PartialEq)]
pub struct FoundStoryConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `story`.
    pub story: crate::generated::types::StoryItem,
}
impl std::fmt::Debug for FoundStoryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FoundStoryConstructor")
            .field("peer", &self.peer)
            .field("story", &self.story)
            .finish()
    }
}
impl FoundStoryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe87acbc0;
}
impl crate::Serialize for FoundStoryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.story.serialize(out);
    }
}
impl crate::Deserialize for FoundStoryConstructor {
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
/// `geoPointAddress` combinator.
#[derive(Clone, PartialEq)]
pub struct GeoPointAddressConstructor {
    /// Field `country_iso2`.
    pub country_iso2: crate::ByteString,
    /// Field `state`.
    pub state: Option<crate::ByteString>,
    /// Field `city`.
    pub city: Option<crate::ByteString>,
    /// Field `street`.
    pub street: Option<crate::ByteString>,
}
impl std::fmt::Debug for GeoPointAddressConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GeoPointAddressConstructor")
            .field("country_iso2", &self.country_iso2)
            .field("state", &self.state)
            .field("city", &self.city)
            .field("street", &self.street)
            .finish()
    }
}
impl GeoPointAddressConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xde4c5d93;
}
impl crate::Serialize for GeoPointAddressConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.state.is_some() { 1u32 << 0 } else { 0 } | if self.city.is_some() { 1u32 << 1 } else { 0 } | if self.street.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.country_iso2.serialize(out);
        if let Some(v) = &self.state {
            v.serialize(out);
        }
        if let Some(v) = &self.city {
            v.serialize(out);
        }
        if let Some(v) = &self.street {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for GeoPointAddressConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let country_iso2 = <crate::ByteString>::deserialize_depth(input, depth)?;
        let state = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let city = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let street = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { country_iso2, state, city, street })
    }
}
/// `starsRevenueStatus` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsRevenueStatusConstructor {
    /// Field `withdrawal_enabled`.
    pub withdrawal_enabled: bool,
    /// Field `current_balance`.
    pub current_balance: crate::generated::types::StarsAmount,
    /// Field `available_balance`.
    pub available_balance: crate::generated::types::StarsAmount,
    /// Field `overall_revenue`.
    pub overall_revenue: crate::generated::types::StarsAmount,
    /// Field `next_withdrawal_at`.
    pub next_withdrawal_at: Option<i32>,
}
impl std::fmt::Debug for StarsRevenueStatusConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsRevenueStatusConstructor")
            .field("withdrawal_enabled", &self.withdrawal_enabled)
            .field("current_balance", &self.current_balance)
            .field("available_balance", &self.available_balance)
            .field("overall_revenue", &self.overall_revenue)
            .field("next_withdrawal_at", &self.next_withdrawal_at)
            .finish()
    }
}
impl StarsRevenueStatusConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfebe5491;
}
impl crate::Serialize for StarsRevenueStatusConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.withdrawal_enabled { 1u32 << 0 } else { 0 } | if self.next_withdrawal_at.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.current_balance.serialize(out);
        self.available_balance.serialize(out);
        self.overall_revenue.serialize(out);
        if let Some(v) = &self.next_withdrawal_at {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StarsRevenueStatusConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let withdrawal_enabled = flags & (1u32 << 0) != 0;
        let current_balance = <crate::generated::types::StarsAmount>::deserialize_depth(input, depth)?;
        let available_balance = <crate::generated::types::StarsAmount>::deserialize_depth(input, depth)?;
        let overall_revenue = <crate::generated::types::StarsAmount>::deserialize_depth(input, depth)?;
        let next_withdrawal_at = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { withdrawal_enabled, current_balance, available_balance, overall_revenue, next_withdrawal_at })
    }
}
/// `inputStarsTransaction` combinator.
#[derive(Clone, PartialEq)]
pub struct InputStarsTransactionConstructor {
    /// Field `refund`.
    pub refund: bool,
    /// Field `id`.
    pub id: crate::ByteString,
}
impl std::fmt::Debug for InputStarsTransactionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStarsTransactionConstructor")
            .field("refund", &self.refund)
            .field("id", &self.id)
            .finish()
    }
}
impl InputStarsTransactionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x206ae6d1;
}
impl crate::Serialize for InputStarsTransactionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.refund { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
    }
}
impl crate::Deserialize for InputStarsTransactionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let refund = flags & (1u32 << 0) != 0;
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { refund, id })
    }
}
/// `starsGiftOption` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsGiftOptionConstructor {
    /// Field `extended`.
    pub extended: bool,
    /// Field `stars`.
    pub stars: i64,
    /// Field `store_product`.
    pub store_product: Option<crate::ByteString>,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
}
impl std::fmt::Debug for StarsGiftOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsGiftOptionConstructor")
            .field("extended", &self.extended)
            .field("stars", &self.stars)
            .field("store_product", &self.store_product)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .finish()
    }
}
impl StarsGiftOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x5e0589f1;
}
impl crate::Serialize for StarsGiftOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.extended { 1u32 << 1 } else { 0 } | if self.store_product.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.stars.serialize(out);
        if let Some(v) = &self.store_product {
            v.serialize(out);
        }
        self.currency.serialize(out);
        self.amount.serialize(out);
    }
}
impl crate::Deserialize for StarsGiftOptionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let extended = flags & (1u32 << 1) != 0;
        let stars = <i64>::deserialize_depth(input, depth)?;
        let store_product = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { extended, stars, store_product, currency, amount })
    }
}
/// `botPreviewMedia` combinator.
#[derive(Clone, PartialEq)]
pub struct BotPreviewMediaConstructor {
    /// Field `date`.
    pub date: i32,
    /// Field `media`.
    pub media: crate::generated::types::MessageMedia,
}
impl std::fmt::Debug for BotPreviewMediaConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotPreviewMediaConstructor")
            .field("date", &self.date)
            .field("media", &self.media)
            .finish()
    }
}
impl BotPreviewMediaConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x23e91ba3;
}
impl crate::Serialize for BotPreviewMediaConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.date.serialize(out);
        self.media.serialize(out);
    }
}
impl crate::Deserialize for BotPreviewMediaConstructor {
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
        let media = <crate::generated::types::MessageMedia>::deserialize_depth(input, depth)?;
        Ok(Self { date, media })
    }
}
/// `starsSubscriptionPricing` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsSubscriptionPricingConstructor {
    /// Field `period`.
    pub period: i32,
    /// Field `amount`.
    pub amount: i64,
}
impl std::fmt::Debug for StarsSubscriptionPricingConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsSubscriptionPricingConstructor")
            .field("period", &self.period)
            .field("amount", &self.amount)
            .finish()
    }
}
impl StarsSubscriptionPricingConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x05416d58;
}
impl crate::Serialize for StarsSubscriptionPricingConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.period.serialize(out);
        self.amount.serialize(out);
    }
}
impl crate::Deserialize for StarsSubscriptionPricingConstructor {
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
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { period, amount })
    }
}
/// `starsSubscription` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsSubscriptionConstructor {
    /// Field `canceled`.
    pub canceled: bool,
    /// Field `can_refulfill`.
    pub can_refulfill: bool,
    /// Field `missing_balance`.
    pub missing_balance: bool,
    /// Field `bot_canceled`.
    pub bot_canceled: bool,
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `until_date`.
    pub until_date: i32,
    /// Field `pricing`.
    pub pricing: crate::generated::types::StarsSubscriptionPricing,
    /// Field `chat_invite_hash`.
    pub chat_invite_hash: Option<crate::ByteString>,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `photo`.
    pub photo: Option<crate::generated::types::WebDocument>,
    /// Field `invoice_slug`.
    pub invoice_slug: Option<crate::ByteString>,
}
impl std::fmt::Debug for StarsSubscriptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsSubscriptionConstructor")
            .field("canceled", &self.canceled)
            .field("can_refulfill", &self.can_refulfill)
            .field("missing_balance", &self.missing_balance)
            .field("bot_canceled", &self.bot_canceled)
            .field("id", &self.id)
            .field("peer", &self.peer)
            .field("until_date", &self.until_date)
            .field("pricing", &self.pricing)
            .field("chat_invite_hash", &format_args!("<redacted>"))
            .field("title", &self.title)
            .field("photo", &self.photo)
            .field("invoice_slug", &self.invoice_slug)
            .finish()
    }
}
impl StarsSubscriptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2e6eab1a;
}
impl crate::Serialize for StarsSubscriptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.canceled { 1u32 << 0 } else { 0 } | if self.can_refulfill { 1u32 << 1 } else { 0 } | if self.missing_balance { 1u32 << 2 } else { 0 } | if self.bot_canceled { 1u32 << 7 } else { 0 } | if self.chat_invite_hash.is_some() { 1u32 << 3 } else { 0 } | if self.title.is_some() { 1u32 << 4 } else { 0 } | if self.photo.is_some() { 1u32 << 5 } else { 0 } | if self.invoice_slug.is_some() { 1u32 << 6 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.peer.serialize(out);
        self.until_date.serialize(out);
        self.pricing.serialize(out);
        if let Some(v) = &self.chat_invite_hash {
            v.serialize(out);
        }
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.photo {
            v.serialize(out);
        }
        if let Some(v) = &self.invoice_slug {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StarsSubscriptionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let canceled = flags & (1u32 << 0) != 0;
        let can_refulfill = flags & (1u32 << 1) != 0;
        let missing_balance = flags & (1u32 << 2) != 0;
        let bot_canceled = flags & (1u32 << 7) != 0;
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let until_date = <i32>::deserialize_depth(input, depth)?;
        let pricing = <crate::generated::types::StarsSubscriptionPricing>::deserialize_depth(input, depth)?;
        let chat_invite_hash = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let title = if flags & (1u32 << 4) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let photo = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::WebDocument>::deserialize_depth(input, depth)?) } else { None };
        let invoice_slug = if flags & (1u32 << 6) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { canceled, can_refulfill, missing_balance, bot_canceled, id, peer, until_date, pricing, chat_invite_hash, title, photo, invoice_slug })
    }
}
/// `messageReactor` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageReactorConstructor {
    /// Field `top`.
    pub top: bool,
    /// Field `my`.
    pub my: bool,
    /// Field `anonymous`.
    pub anonymous: bool,
    /// Field `peer_id`.
    pub peer_id: Option<crate::generated::types::Peer>,
    /// Field `count`.
    pub count: i32,
}
impl std::fmt::Debug for MessageReactorConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageReactorConstructor")
            .field("top", &self.top)
            .field("my", &self.my)
            .field("anonymous", &self.anonymous)
            .field("peer_id", &self.peer_id)
            .field("count", &self.count)
            .finish()
    }
}
impl MessageReactorConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4ba3a95a;
}
impl crate::Serialize for MessageReactorConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.top { 1u32 << 0 } else { 0 } | if self.my { 1u32 << 1 } else { 0 } | if self.anonymous { 1u32 << 2 } else { 0 } | if self.peer_id.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.peer_id {
            v.serialize(out);
        }
        self.count.serialize(out);
    }
}
impl crate::Deserialize for MessageReactorConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let top = flags & (1u32 << 0) != 0;
        let my = flags & (1u32 << 1) != 0;
        let anonymous = flags & (1u32 << 2) != 0;
        let peer_id = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { top, my, anonymous, peer_id, count })
    }
}
/// `starsGiveawayOption` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsGiveawayOptionConstructor {
    /// Field `extended`.
    pub extended: bool,
    /// Field `default`.
    pub default: bool,
    /// Field `stars`.
    pub stars: i64,
    /// Field `yearly_boosts`.
    pub yearly_boosts: i32,
    /// Field `store_product`.
    pub store_product: Option<crate::ByteString>,
    /// Field `currency`.
    pub currency: crate::ByteString,
    /// Field `amount`.
    pub amount: i64,
    /// Field `winners`.
    pub winners: Vec<crate::generated::types::StarsGiveawayWinnersOption>,
}
impl std::fmt::Debug for StarsGiveawayOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsGiveawayOptionConstructor")
            .field("extended", &self.extended)
            .field("default", &self.default)
            .field("stars", &self.stars)
            .field("yearly_boosts", &self.yearly_boosts)
            .field("store_product", &self.store_product)
            .field("currency", &self.currency)
            .field("amount", &self.amount)
            .field("winners", &self.winners)
            .finish()
    }
}
impl StarsGiveawayOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x94ce852a;
}
impl crate::Serialize for StarsGiveawayOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.extended { 1u32 << 0 } else { 0 } | if self.default { 1u32 << 1 } else { 0 } | if self.store_product.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.stars.serialize(out);
        self.yearly_boosts.serialize(out);
        if let Some(v) = &self.store_product {
            v.serialize(out);
        }
        self.currency.serialize(out);
        self.amount.serialize(out);
        self.winners.serialize(out);
    }
}
impl crate::Deserialize for StarsGiveawayOptionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let extended = flags & (1u32 << 0) != 0;
        let default = flags & (1u32 << 1) != 0;
        let stars = <i64>::deserialize_depth(input, depth)?;
        let yearly_boosts = <i32>::deserialize_depth(input, depth)?;
        let store_product = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        let winners = <Vec<crate::generated::types::StarsGiveawayWinnersOption>>::deserialize_depth(input, depth)?;
        Ok(Self { extended, default, stars, yearly_boosts, store_product, currency, amount, winners })
    }
}
/// `starsGiveawayWinnersOption` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsGiveawayWinnersOptionConstructor {
    /// Field `default`.
    pub default: bool,
    /// Field `users`.
    pub users: i32,
    /// Field `per_user_stars`.
    pub per_user_stars: i64,
}
impl std::fmt::Debug for StarsGiveawayWinnersOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsGiveawayWinnersOptionConstructor")
            .field("default", &self.default)
            .field("users", &self.users)
            .field("per_user_stars", &self.per_user_stars)
            .finish()
    }
}
impl StarsGiveawayWinnersOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x54236209;
}
impl crate::Serialize for StarsGiveawayWinnersOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.default { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.users.serialize(out);
        self.per_user_stars.serialize(out);
    }
}
impl crate::Deserialize for StarsGiveawayWinnersOptionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let default = flags & (1u32 << 0) != 0;
        let users = <i32>::deserialize_depth(input, depth)?;
        let per_user_stars = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { default, users, per_user_stars })
    }
}
/// Fields sharing bit 0 of `flags` in `starGift`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StarGiftConstructorFlags0 {
    /// Field `availability_remains`.
    pub availability_remains: i32,
    /// Field `availability_total`.
    pub availability_total: i32,
}
impl std::fmt::Debug for StarGiftConstructorFlags0 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftConstructorFlags0")
            .field("availability_remains", &self.availability_remains)
            .field("availability_total", &self.availability_total)
            .finish()
    }
}
/// Fields sharing bit 1 of `flags` in `starGift`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StarGiftConstructorFlags1 {
    /// Field `first_sale_date`.
    pub first_sale_date: i32,
    /// Field `last_sale_date`.
    pub last_sale_date: i32,
}
impl std::fmt::Debug for StarGiftConstructorFlags1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftConstructorFlags1")
            .field("first_sale_date", &self.first_sale_date)
            .field("last_sale_date", &self.last_sale_date)
            .finish()
    }
}
/// Fields sharing bit 4 of `flags` in `starGift`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StarGiftConstructorFlags4 {
    /// Field `availability_resale`.
    pub availability_resale: i64,
    /// Field `resell_min_stars`.
    pub resell_min_stars: i64,
}
impl std::fmt::Debug for StarGiftConstructorFlags4 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftConstructorFlags4")
            .field("availability_resale", &self.availability_resale)
            .field("resell_min_stars", &self.resell_min_stars)
            .finish()
    }
}
/// Fields sharing bit 8 of `flags` in `starGift`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StarGiftConstructorFlags8 {
    /// Field `per_user_total`.
    pub per_user_total: i32,
    /// Field `per_user_remains`.
    pub per_user_remains: i32,
}
impl std::fmt::Debug for StarGiftConstructorFlags8 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftConstructorFlags8")
            .field("per_user_total", &self.per_user_total)
            .field("per_user_remains", &self.per_user_remains)
            .finish()
    }
}
/// Fields sharing bit 11 of `flags` in `starGift`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StarGiftConstructorFlags11 {
    /// Field `auction_slug`.
    pub auction_slug: crate::ByteString,
    /// Field `gifts_per_round`.
    pub gifts_per_round: i32,
    /// Field `auction_start_date`.
    pub auction_start_date: i32,
}
impl std::fmt::Debug for StarGiftConstructorFlags11 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftConstructorFlags11")
            .field("auction_slug", &self.auction_slug)
            .field("gifts_per_round", &self.gifts_per_round)
            .field("auction_start_date", &self.auction_start_date)
            .finish()
    }
}
/// `starGift` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftConstructor {
    /// Shared-bit group for bit 0 of `flags`.
    pub limited: Option<StarGiftConstructorFlags0>,
    /// Shared-bit group for bit 1 of `flags`.
    pub sold_out: Option<StarGiftConstructorFlags1>,
    /// Field `birthday`.
    pub birthday: bool,
    /// Field `require_premium`.
    pub require_premium: bool,
    /// Shared-bit group for bit 8 of `flags`.
    pub limited_per_user: Option<StarGiftConstructorFlags8>,
    /// Field `peer_color_available`.
    pub peer_color_available: bool,
    /// Shared-bit group for bit 11 of `flags`.
    pub auction: Option<StarGiftConstructorFlags11>,
    /// Field `id`.
    pub id: i64,
    /// Field `sticker`.
    pub sticker: crate::generated::types::Document,
    /// Field `stars`.
    pub stars: i64,
    /// Shared-bit group for bit 4 of `flags`.
    pub flags_bit4: Option<StarGiftConstructorFlags4>,
    /// Field `convert_stars`.
    pub convert_stars: i64,
    /// Field `upgrade_stars`.
    pub upgrade_stars: Option<i64>,
    /// Field `title`.
    pub title: Option<crate::ByteString>,
    /// Field `released_by`.
    pub released_by: Option<crate::generated::types::Peer>,
    /// Field `locked_until_date`.
    pub locked_until_date: Option<i32>,
    /// Field `upgrade_variants`.
    pub upgrade_variants: Option<i32>,
    /// Field `background`.
    pub background: Option<crate::generated::types::StarGiftBackground>,
}
impl std::fmt::Debug for StarGiftConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftConstructor")
            .field("limited", &self.limited)
            .field("sold_out", &self.sold_out)
            .field("birthday", &self.birthday)
            .field("require_premium", &self.require_premium)
            .field("limited_per_user", &self.limited_per_user)
            .field("peer_color_available", &self.peer_color_available)
            .field("auction", &self.auction)
            .field("id", &self.id)
            .field("sticker", &self.sticker)
            .field("stars", &self.stars)
            .field("flags_bit4", &self.flags_bit4)
            .field("convert_stars", &self.convert_stars)
            .field("upgrade_stars", &self.upgrade_stars)
            .field("title", &self.title)
            .field("released_by", &self.released_by)
            .field("locked_until_date", &self.locked_until_date)
            .field("upgrade_variants", &self.upgrade_variants)
            .field("background", &self.background)
            .finish()
    }
}
impl StarGiftConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x313a9547;
}
impl crate::Serialize for StarGiftConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.limited.is_some() { 1u32 << 0 } else { 0 } | if self.sold_out.is_some() { 1u32 << 1 } else { 0 } | if self.birthday { 1u32 << 2 } else { 0 } | if self.require_premium { 1u32 << 7 } else { 0 } | if self.limited_per_user.is_some() { 1u32 << 8 } else { 0 } | if self.peer_color_available { 1u32 << 10 } else { 0 } | if self.auction.is_some() { 1u32 << 11 } else { 0 } | if self.flags_bit4.is_some() { 1u32 << 4 } else { 0 } | if self.upgrade_stars.is_some() { 1u32 << 3 } else { 0 } | if self.title.is_some() { 1u32 << 5 } else { 0 } | if self.released_by.is_some() { 1u32 << 6 } else { 0 } | if self.locked_until_date.is_some() { 1u32 << 9 } else { 0 } | if self.upgrade_variants.is_some() { 1u32 << 12 } else { 0 } | if self.background.is_some() { 1u32 << 13 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.sticker.serialize(out);
        self.stars.serialize(out);
        if let Some(g) = &self.limited {
            g.availability_remains.serialize(out);
        }
        if let Some(g) = &self.limited {
            g.availability_total.serialize(out);
        }
        if let Some(g) = &self.flags_bit4 {
            g.availability_resale.serialize(out);
        }
        self.convert_stars.serialize(out);
        if let Some(g) = &self.sold_out {
            g.first_sale_date.serialize(out);
        }
        if let Some(g) = &self.sold_out {
            g.last_sale_date.serialize(out);
        }
        if let Some(v) = &self.upgrade_stars {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit4 {
            g.resell_min_stars.serialize(out);
        }
        if let Some(v) = &self.title {
            v.serialize(out);
        }
        if let Some(v) = &self.released_by {
            v.serialize(out);
        }
        if let Some(g) = &self.limited_per_user {
            g.per_user_total.serialize(out);
        }
        if let Some(g) = &self.limited_per_user {
            g.per_user_remains.serialize(out);
        }
        if let Some(v) = &self.locked_until_date {
            v.serialize(out);
        }
        if let Some(g) = &self.auction {
            g.auction_slug.serialize(out);
        }
        if let Some(g) = &self.auction {
            g.gifts_per_round.serialize(out);
        }
        if let Some(g) = &self.auction {
            g.auction_start_date.serialize(out);
        }
        if let Some(v) = &self.upgrade_variants {
            v.serialize(out);
        }
        if let Some(v) = &self.background {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StarGiftConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let birthday = flags & (1u32 << 2) != 0;
        let require_premium = flags & (1u32 << 7) != 0;
        let peer_color_available = flags & (1u32 << 10) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let sticker = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        let stars = <i64>::deserialize_depth(input, depth)?;
        let availability_remains = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let availability_total = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let availability_resale = if flags & (1u32 << 4) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let convert_stars = <i64>::deserialize_depth(input, depth)?;
        let first_sale_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let last_sale_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let upgrade_stars = if flags & (1u32 << 3) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let resell_min_stars = if flags & (1u32 << 4) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let title = if flags & (1u32 << 5) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let released_by = if flags & (1u32 << 6) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let per_user_total = if flags & (1u32 << 8) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let per_user_remains = if flags & (1u32 << 8) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let locked_until_date = if flags & (1u32 << 9) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let auction_slug = if flags & (1u32 << 11) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let gifts_per_round = if flags & (1u32 << 11) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let auction_start_date = if flags & (1u32 << 11) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let upgrade_variants = if flags & (1u32 << 12) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let background = if flags & (1u32 << 13) != 0 { Some(<crate::generated::types::StarGiftBackground>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { limited: match (availability_remains, availability_total) { (Some(availability_remains), Some(availability_total)) => Some(StarGiftConstructorFlags0 { availability_remains, availability_total }), _ => None }, sold_out: match (first_sale_date, last_sale_date) { (Some(first_sale_date), Some(last_sale_date)) => Some(StarGiftConstructorFlags1 { first_sale_date, last_sale_date }), _ => None }, birthday, require_premium, limited_per_user: match (per_user_total, per_user_remains) { (Some(per_user_total), Some(per_user_remains)) => Some(StarGiftConstructorFlags8 { per_user_total, per_user_remains }), _ => None }, peer_color_available, auction: match (auction_slug, gifts_per_round, auction_start_date) { (Some(auction_slug), Some(gifts_per_round), Some(auction_start_date)) => Some(StarGiftConstructorFlags11 { auction_slug, gifts_per_round, auction_start_date }), _ => None }, id, sticker, stars, flags_bit4: match (availability_resale, resell_min_stars) { (Some(availability_resale), Some(resell_min_stars)) => Some(StarGiftConstructorFlags4 { availability_resale, resell_min_stars }), _ => None }, convert_stars, upgrade_stars, title, released_by, locked_until_date, upgrade_variants, background })
    }
}
/// Fields sharing bit 8 of `flags` in `starGiftUnique`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StarGiftUniqueConstructorFlags8 {
    /// Field `value_amount`.
    pub value_amount: i64,
    /// Field `value_currency`.
    pub value_currency: crate::ByteString,
    /// Field `value_usd_amount`.
    pub value_usd_amount: i64,
}
impl std::fmt::Debug for StarGiftUniqueConstructorFlags8 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftUniqueConstructorFlags8")
            .field("value_amount", &self.value_amount)
            .field("value_currency", &self.value_currency)
            .field("value_usd_amount", &self.value_usd_amount)
            .finish()
    }
}
/// `starGiftUnique` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftUniqueConstructor {
    /// Field `require_premium`.
    pub require_premium: bool,
    /// Field `resale_ton_only`.
    pub resale_ton_only: bool,
    /// Field `theme_available`.
    pub theme_available: bool,
    /// Field `burned`.
    pub burned: bool,
    /// Field `crafted`.
    pub crafted: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `gift_id`.
    pub gift_id: i64,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `slug`.
    pub slug: crate::ByteString,
    /// Field `num`.
    pub num: i32,
    /// Field `owner_id`.
    pub owner_id: Option<crate::generated::types::Peer>,
    /// Field `owner_name`.
    pub owner_name: Option<crate::ByteString>,
    /// Field `owner_address`.
    pub owner_address: Option<crate::ByteString>,
    /// Field `attributes`.
    pub attributes: Vec<crate::generated::types::StarGiftAttribute>,
    /// Field `availability_issued`.
    pub availability_issued: i32,
    /// Field `availability_total`.
    pub availability_total: i32,
    /// Field `gift_address`.
    pub gift_address: Option<crate::ByteString>,
    /// Field `resell_amount`.
    pub resell_amount: Option<Vec<crate::generated::types::StarsAmount>>,
    /// Field `released_by`.
    pub released_by: Option<crate::generated::types::Peer>,
    /// Shared-bit group for bit 8 of `flags`.
    pub flags_bit8: Option<StarGiftUniqueConstructorFlags8>,
    /// Field `theme_peer`.
    pub theme_peer: Option<crate::generated::types::Peer>,
    /// Field `peer_color`.
    pub peer_color: Option<crate::generated::types::PeerColor>,
    /// Field `host_id`.
    pub host_id: Option<crate::generated::types::Peer>,
    /// Field `offer_min_stars`.
    pub offer_min_stars: Option<i32>,
    /// Field `craft_chance_permille`.
    pub craft_chance_permille: Option<i32>,
}
impl std::fmt::Debug for StarGiftUniqueConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftUniqueConstructor")
            .field("require_premium", &self.require_premium)
            .field("resale_ton_only", &self.resale_ton_only)
            .field("theme_available", &self.theme_available)
            .field("burned", &self.burned)
            .field("crafted", &self.crafted)
            .field("id", &self.id)
            .field("gift_id", &self.gift_id)
            .field("title", &self.title)
            .field("slug", &self.slug)
            .field("num", &self.num)
            .field("owner_id", &self.owner_id)
            .field("owner_name", &self.owner_name)
            .field("owner_address", &self.owner_address)
            .field("attributes", &self.attributes)
            .field("availability_issued", &self.availability_issued)
            .field("availability_total", &self.availability_total)
            .field("gift_address", &self.gift_address)
            .field("resell_amount", &self.resell_amount)
            .field("released_by", &self.released_by)
            .field("flags_bit8", &self.flags_bit8)
            .field("theme_peer", &self.theme_peer)
            .field("peer_color", &self.peer_color)
            .field("host_id", &self.host_id)
            .field("offer_min_stars", &self.offer_min_stars)
            .field("craft_chance_permille", &self.craft_chance_permille)
            .finish()
    }
}
impl StarGiftUniqueConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x85f0a9cd;
}
impl crate::Serialize for StarGiftUniqueConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.require_premium { 1u32 << 6 } else { 0 } | if self.resale_ton_only { 1u32 << 7 } else { 0 } | if self.theme_available { 1u32 << 9 } else { 0 } | if self.burned { 1u32 << 14 } else { 0 } | if self.crafted { 1u32 << 15 } else { 0 } | if self.owner_id.is_some() { 1u32 << 0 } else { 0 } | if self.owner_name.is_some() { 1u32 << 1 } else { 0 } | if self.owner_address.is_some() { 1u32 << 2 } else { 0 } | if self.gift_address.is_some() { 1u32 << 3 } else { 0 } | if self.resell_amount.is_some() { 1u32 << 4 } else { 0 } | if self.released_by.is_some() { 1u32 << 5 } else { 0 } | if self.flags_bit8.is_some() { 1u32 << 8 } else { 0 } | if self.theme_peer.is_some() { 1u32 << 10 } else { 0 } | if self.peer_color.is_some() { 1u32 << 11 } else { 0 } | if self.host_id.is_some() { 1u32 << 12 } else { 0 } | if self.offer_min_stars.is_some() { 1u32 << 13 } else { 0 } | if self.craft_chance_permille.is_some() { 1u32 << 16 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.gift_id.serialize(out);
        self.title.serialize(out);
        self.slug.serialize(out);
        self.num.serialize(out);
        if let Some(v) = &self.owner_id {
            v.serialize(out);
        }
        if let Some(v) = &self.owner_name {
            v.serialize(out);
        }
        if let Some(v) = &self.owner_address {
            v.serialize(out);
        }
        self.attributes.serialize(out);
        self.availability_issued.serialize(out);
        self.availability_total.serialize(out);
        if let Some(v) = &self.gift_address {
            v.serialize(out);
        }
        if let Some(v) = &self.resell_amount {
            v.serialize(out);
        }
        if let Some(v) = &self.released_by {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit8 {
            g.value_amount.serialize(out);
        }
        if let Some(g) = &self.flags_bit8 {
            g.value_currency.serialize(out);
        }
        if let Some(g) = &self.flags_bit8 {
            g.value_usd_amount.serialize(out);
        }
        if let Some(v) = &self.theme_peer {
            v.serialize(out);
        }
        if let Some(v) = &self.peer_color {
            v.serialize(out);
        }
        if let Some(v) = &self.host_id {
            v.serialize(out);
        }
        if let Some(v) = &self.offer_min_stars {
            v.serialize(out);
        }
        if let Some(v) = &self.craft_chance_permille {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StarGiftUniqueConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let require_premium = flags & (1u32 << 6) != 0;
        let resale_ton_only = flags & (1u32 << 7) != 0;
        let theme_available = flags & (1u32 << 9) != 0;
        let burned = flags & (1u32 << 14) != 0;
        let crafted = flags & (1u32 << 15) != 0;
        let id = <i64>::deserialize_depth(input, depth)?;
        let gift_id = <i64>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let slug = <crate::ByteString>::deserialize_depth(input, depth)?;
        let num = <i32>::deserialize_depth(input, depth)?;
        let owner_id = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let owner_name = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let owner_address = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let attributes = <Vec<crate::generated::types::StarGiftAttribute>>::deserialize_depth(input, depth)?;
        let availability_issued = <i32>::deserialize_depth(input, depth)?;
        let availability_total = <i32>::deserialize_depth(input, depth)?;
        let gift_address = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let resell_amount = if flags & (1u32 << 4) != 0 { Some(<Vec<crate::generated::types::StarsAmount>>::deserialize_depth(input, depth)?) } else { None };
        let released_by = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let value_amount = if flags & (1u32 << 8) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let value_currency = if flags & (1u32 << 8) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let value_usd_amount = if flags & (1u32 << 8) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let theme_peer = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let peer_color = if flags & (1u32 << 11) != 0 { Some(<crate::generated::types::PeerColor>::deserialize_depth(input, depth)?) } else { None };
        let host_id = if flags & (1u32 << 12) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let offer_min_stars = if flags & (1u32 << 13) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let craft_chance_permille = if flags & (1u32 << 16) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { require_premium, resale_ton_only, theme_available, burned, crafted, id, gift_id, title, slug, num, owner_id, owner_name, owner_address, attributes, availability_issued, availability_total, gift_address, resell_amount, released_by, flags_bit8: match (value_amount, value_currency, value_usd_amount) { (Some(value_amount), Some(value_currency), Some(value_usd_amount)) => Some(StarGiftUniqueConstructorFlags8 { value_amount, value_currency, value_usd_amount }), _ => None }, theme_peer, peer_color, host_id, offer_min_stars, craft_chance_permille })
    }
}
/// `messageReportOption` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageReportOptionConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `option`.
    pub option: crate::Bytes,
}
impl std::fmt::Debug for MessageReportOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageReportOptionConstructor")
            .field("text", &self.text)
            .field("option", &format_args!("<redacted>"))
            .finish()
    }
}
impl MessageReportOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7903e3d9;
}
impl crate::Serialize for MessageReportOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.text.serialize(out);
        self.option.serialize(out);
    }
}
impl crate::Deserialize for MessageReportOptionConstructor {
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
/// `reportResultChooseOption` combinator.
#[derive(Clone, PartialEq)]
pub struct ReportResultChooseOptionConstructor {
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `options`.
    pub options: Vec<crate::generated::types::MessageReportOption>,
}
impl std::fmt::Debug for ReportResultChooseOptionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReportResultChooseOptionConstructor")
            .field("title", &self.title)
            .field("options", &self.options)
            .finish()
    }
}
impl ReportResultChooseOptionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf0e4e0b6;
}
impl crate::Serialize for ReportResultChooseOptionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.title.serialize(out);
        self.options.serialize(out);
    }
}
impl crate::Deserialize for ReportResultChooseOptionConstructor {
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
        let options = <Vec<crate::generated::types::MessageReportOption>>::deserialize_depth(input, depth)?;
        Ok(Self { title, options })
    }
}
/// `reportResultAddComment` combinator.
#[derive(Clone, PartialEq)]
pub struct ReportResultAddCommentConstructor {
    /// Field `optional`.
    pub optional: bool,
    /// Field `option`.
    pub option: crate::Bytes,
}
impl std::fmt::Debug for ReportResultAddCommentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReportResultAddCommentConstructor")
            .field("optional", &self.optional)
            .field("option", &format_args!("<redacted>"))
            .finish()
    }
}
impl ReportResultAddCommentConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x6f09ac31;
}
impl crate::Serialize for ReportResultAddCommentConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.optional { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.option.serialize(out);
    }
}
impl crate::Deserialize for ReportResultAddCommentConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let optional = flags & (1u32 << 0) != 0;
        let option = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { optional, option })
    }
}
/// `reportResultReported` combinator.
#[derive(Clone, PartialEq)]
pub struct ReportResultReportedConstructor {
}
impl std::fmt::Debug for ReportResultReportedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReportResultReportedConstructor")
            .finish()
    }
}
impl ReportResultReportedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x8db33c4b;
}
impl crate::Serialize for ReportResultReportedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ReportResultReportedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `botAppSettings` combinator.
#[derive(Clone, PartialEq)]
pub struct BotAppSettingsConstructor {
    /// Field `placeholder_path`.
    pub placeholder_path: Option<crate::Bytes>,
    /// Field `background_color`.
    pub background_color: Option<i32>,
    /// Field `background_dark_color`.
    pub background_dark_color: Option<i32>,
    /// Field `header_color`.
    pub header_color: Option<i32>,
    /// Field `header_dark_color`.
    pub header_dark_color: Option<i32>,
}
impl std::fmt::Debug for BotAppSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotAppSettingsConstructor")
            .field("placeholder_path", &format_args!("<redacted>"))
            .field("background_color", &self.background_color)
            .field("background_dark_color", &self.background_dark_color)
            .field("header_color", &self.header_color)
            .field("header_dark_color", &self.header_dark_color)
            .finish()
    }
}
impl BotAppSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc99b1950;
}
impl crate::Serialize for BotAppSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.placeholder_path.is_some() { 1u32 << 0 } else { 0 } | if self.background_color.is_some() { 1u32 << 1 } else { 0 } | if self.background_dark_color.is_some() { 1u32 << 2 } else { 0 } | if self.header_color.is_some() { 1u32 << 3 } else { 0 } | if self.header_dark_color.is_some() { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.placeholder_path {
            v.serialize(out);
        }
        if let Some(v) = &self.background_color {
            v.serialize(out);
        }
        if let Some(v) = &self.background_dark_color {
            v.serialize(out);
        }
        if let Some(v) = &self.header_color {
            v.serialize(out);
        }
        if let Some(v) = &self.header_dark_color {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BotAppSettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let placeholder_path = if flags & (1u32 << 0) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        let background_color = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let background_dark_color = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let header_color = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let header_dark_color = if flags & (1u32 << 4) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { placeholder_path, background_color, background_dark_color, header_color, header_dark_color })
    }
}
/// `starRefProgram` combinator.
#[derive(Clone, PartialEq)]
pub struct StarRefProgramConstructor {
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `commission_permille`.
    pub commission_permille: i32,
    /// Field `duration_months`.
    pub duration_months: Option<i32>,
    /// Field `end_date`.
    pub end_date: Option<i32>,
    /// Field `daily_revenue_per_user`.
    pub daily_revenue_per_user: Option<crate::generated::types::StarsAmount>,
}
impl std::fmt::Debug for StarRefProgramConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarRefProgramConstructor")
            .field("bot_id", &self.bot_id)
            .field("commission_permille", &self.commission_permille)
            .field("duration_months", &self.duration_months)
            .field("end_date", &self.end_date)
            .field("daily_revenue_per_user", &self.daily_revenue_per_user)
            .finish()
    }
}
impl StarRefProgramConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdd0c66f2;
}
impl crate::Serialize for StarRefProgramConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.duration_months.is_some() { 1u32 << 0 } else { 0 } | if self.end_date.is_some() { 1u32 << 1 } else { 0 } | if self.daily_revenue_per_user.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.bot_id.serialize(out);
        self.commission_permille.serialize(out);
        if let Some(v) = &self.duration_months {
            v.serialize(out);
        }
        if let Some(v) = &self.end_date {
            v.serialize(out);
        }
        if let Some(v) = &self.daily_revenue_per_user {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StarRefProgramConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let bot_id = <i64>::deserialize_depth(input, depth)?;
        let commission_permille = <i32>::deserialize_depth(input, depth)?;
        let duration_months = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let end_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let daily_revenue_per_user = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::StarsAmount>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { bot_id, commission_permille, duration_months, end_date, daily_revenue_per_user })
    }
}
/// `connectedBotStarRef` combinator.
#[derive(Clone, PartialEq)]
pub struct ConnectedBotStarRefConstructor {
    /// Field `revoked`.
    pub revoked: bool,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `date`.
    pub date: i32,
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `commission_permille`.
    pub commission_permille: i32,
    /// Field `duration_months`.
    pub duration_months: Option<i32>,
    /// Field `participants`.
    pub participants: i64,
    /// Field `revenue`.
    pub revenue: i64,
}
impl std::fmt::Debug for ConnectedBotStarRefConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConnectedBotStarRefConstructor")
            .field("revoked", &self.revoked)
            .field("url", &self.url)
            .field("date", &self.date)
            .field("bot_id", &self.bot_id)
            .field("commission_permille", &self.commission_permille)
            .field("duration_months", &self.duration_months)
            .field("participants", &self.participants)
            .field("revenue", &self.revenue)
            .finish()
    }
}
impl ConnectedBotStarRefConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x19a13f71;
}
impl crate::Serialize for ConnectedBotStarRefConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.revoked { 1u32 << 1 } else { 0 } | if self.duration_months.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.url.serialize(out);
        self.date.serialize(out);
        self.bot_id.serialize(out);
        self.commission_permille.serialize(out);
        if let Some(v) = &self.duration_months {
            v.serialize(out);
        }
        self.participants.serialize(out);
        self.revenue.serialize(out);
    }
}
impl crate::Deserialize for ConnectedBotStarRefConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let revoked = flags & (1u32 << 1) != 0;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let bot_id = <i64>::deserialize_depth(input, depth)?;
        let commission_permille = <i32>::deserialize_depth(input, depth)?;
        let duration_months = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let participants = <i64>::deserialize_depth(input, depth)?;
        let revenue = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { revoked, url, date, bot_id, commission_permille, duration_months, participants, revenue })
    }
}
/// `starsAmount` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsAmountConstructor {
    /// Field `amount`.
    pub amount: i64,
    /// Field `nanos`.
    pub nanos: i32,
}
impl std::fmt::Debug for StarsAmountConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsAmountConstructor")
            .field("amount", &self.amount)
            .field("nanos", &self.nanos)
            .finish()
    }
}
impl StarsAmountConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xbbb6b4a3;
}
impl crate::Serialize for StarsAmountConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.amount.serialize(out);
        self.nanos.serialize(out);
    }
}
impl crate::Deserialize for StarsAmountConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        let nanos = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { amount, nanos })
    }
}
/// `starsTonAmount` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsTonAmountConstructor {
    /// Field `amount`.
    pub amount: i64,
}
impl std::fmt::Debug for StarsTonAmountConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsTonAmountConstructor")
            .field("amount", &self.amount)
            .finish()
    }
}
impl StarsTonAmountConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x74aee3e0;
}
impl crate::Serialize for StarsTonAmountConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.amount.serialize(out);
    }
}
impl crate::Deserialize for StarsTonAmountConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { amount })
    }
}
/// `botVerifierSettings` combinator.
#[derive(Clone, PartialEq)]
pub struct BotVerifierSettingsConstructor {
    /// Field `can_modify_custom_description`.
    pub can_modify_custom_description: bool,
    /// Field `icon`.
    pub icon: i64,
    /// Field `company`.
    pub company: crate::ByteString,
    /// Field `custom_description`.
    pub custom_description: Option<crate::ByteString>,
}
impl std::fmt::Debug for BotVerifierSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotVerifierSettingsConstructor")
            .field("can_modify_custom_description", &self.can_modify_custom_description)
            .field("icon", &self.icon)
            .field("company", &self.company)
            .field("custom_description", &self.custom_description)
            .finish()
    }
}
impl BotVerifierSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb0cd6617;
}
impl crate::Serialize for BotVerifierSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.can_modify_custom_description { 1u32 << 1 } else { 0 } | if self.custom_description.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.icon.serialize(out);
        self.company.serialize(out);
        if let Some(v) = &self.custom_description {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for BotVerifierSettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let can_modify_custom_description = flags & (1u32 << 1) != 0;
        let icon = <i64>::deserialize_depth(input, depth)?;
        let company = <crate::ByteString>::deserialize_depth(input, depth)?;
        let custom_description = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { can_modify_custom_description, icon, company, custom_description })
    }
}
/// `botVerification` combinator.
#[derive(Clone, PartialEq)]
pub struct BotVerificationConstructor {
    /// Field `bot_id`.
    pub bot_id: i64,
    /// Field `icon`.
    pub icon: i64,
    /// Field `description`.
    pub description: crate::ByteString,
}
impl std::fmt::Debug for BotVerificationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotVerificationConstructor")
            .field("bot_id", &self.bot_id)
            .field("icon", &self.icon)
            .field("description", &self.description)
            .finish()
    }
}
impl BotVerificationConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf93cd45c;
}
impl crate::Serialize for BotVerificationConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.bot_id.serialize(out);
        self.icon.serialize(out);
        self.description.serialize(out);
    }
}
impl crate::Deserialize for BotVerificationConstructor {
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
        let icon = <i64>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { bot_id, icon, description })
    }
}
/// `starGiftAttributeModel` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeModelConstructor {
    /// Field `crafted`.
    pub crafted: bool,
    /// Field `name`.
    pub name: crate::ByteString,
    /// Field `document`.
    pub document: crate::generated::types::Document,
    /// Field `rarity`.
    pub rarity: crate::generated::types::StarGiftAttributeRarity,
}
impl std::fmt::Debug for StarGiftAttributeModelConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeModelConstructor")
            .field("crafted", &self.crafted)
            .field("name", &self.name)
            .field("document", &self.document)
            .field("rarity", &self.rarity)
            .finish()
    }
}
impl StarGiftAttributeModelConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x565251e2;
}
impl crate::Serialize for StarGiftAttributeModelConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.crafted { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.name.serialize(out);
        self.document.serialize(out);
        self.rarity.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAttributeModelConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let crafted = flags & (1u32 << 0) != 0;
        let name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let document = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        let rarity = <crate::generated::types::StarGiftAttributeRarity>::deserialize_depth(input, depth)?;
        Ok(Self { crafted, name, document, rarity })
    }
}
/// `starGiftAttributePattern` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributePatternConstructor {
    /// Field `name`.
    pub name: crate::ByteString,
    /// Field `document`.
    pub document: crate::generated::types::Document,
    /// Field `rarity`.
    pub rarity: crate::generated::types::StarGiftAttributeRarity,
}
impl std::fmt::Debug for StarGiftAttributePatternConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributePatternConstructor")
            .field("name", &self.name)
            .field("document", &self.document)
            .field("rarity", &self.rarity)
            .finish()
    }
}
impl StarGiftAttributePatternConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4e7085ea;
}
impl crate::Serialize for StarGiftAttributePatternConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.name.serialize(out);
        self.document.serialize(out);
        self.rarity.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAttributePatternConstructor {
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
        let document = <crate::generated::types::Document>::deserialize_depth(input, depth)?;
        let rarity = <crate::generated::types::StarGiftAttributeRarity>::deserialize_depth(input, depth)?;
        Ok(Self { name, document, rarity })
    }
}
/// `starGiftAttributeBackdrop` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeBackdropConstructor {
    /// Field `name`.
    pub name: crate::ByteString,
    /// Field `backdrop_id`.
    pub backdrop_id: i32,
    /// Field `center_color`.
    pub center_color: i32,
    /// Field `edge_color`.
    pub edge_color: i32,
    /// Field `pattern_color`.
    pub pattern_color: i32,
    /// Field `text_color`.
    pub text_color: i32,
    /// Field `rarity`.
    pub rarity: crate::generated::types::StarGiftAttributeRarity,
}
impl std::fmt::Debug for StarGiftAttributeBackdropConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeBackdropConstructor")
            .field("name", &self.name)
            .field("backdrop_id", &self.backdrop_id)
            .field("center_color", &self.center_color)
            .field("edge_color", &self.edge_color)
            .field("pattern_color", &self.pattern_color)
            .field("text_color", &self.text_color)
            .field("rarity", &self.rarity)
            .finish()
    }
}
impl StarGiftAttributeBackdropConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9f2504e4;
}
impl crate::Serialize for StarGiftAttributeBackdropConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.name.serialize(out);
        self.backdrop_id.serialize(out);
        self.center_color.serialize(out);
        self.edge_color.serialize(out);
        self.pattern_color.serialize(out);
        self.text_color.serialize(out);
        self.rarity.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAttributeBackdropConstructor {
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
        let backdrop_id = <i32>::deserialize_depth(input, depth)?;
        let center_color = <i32>::deserialize_depth(input, depth)?;
        let edge_color = <i32>::deserialize_depth(input, depth)?;
        let pattern_color = <i32>::deserialize_depth(input, depth)?;
        let text_color = <i32>::deserialize_depth(input, depth)?;
        let rarity = <crate::generated::types::StarGiftAttributeRarity>::deserialize_depth(input, depth)?;
        Ok(Self { name, backdrop_id, center_color, edge_color, pattern_color, text_color, rarity })
    }
}
/// `starGiftAttributeOriginalDetails` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeOriginalDetailsConstructor {
    /// Field `sender_id`.
    pub sender_id: Option<crate::generated::types::Peer>,
    /// Field `recipient_id`.
    pub recipient_id: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
    /// Field `message`.
    pub message: Option<crate::generated::types::TextWithEntities>,
}
impl std::fmt::Debug for StarGiftAttributeOriginalDetailsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeOriginalDetailsConstructor")
            .field("sender_id", &self.sender_id)
            .field("recipient_id", &self.recipient_id)
            .field("date", &self.date)
            .field("message", &self.message)
            .finish()
    }
}
impl StarGiftAttributeOriginalDetailsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe0bff26c;
}
impl crate::Serialize for StarGiftAttributeOriginalDetailsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.sender_id.is_some() { 1u32 << 0 } else { 0 } | if self.message.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.sender_id {
            v.serialize(out);
        }
        self.recipient_id.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.message {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StarGiftAttributeOriginalDetailsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let sender_id = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let recipient_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let message = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { sender_id, recipient_id, date, message })
    }
}
/// `savedStarGift` combinator.
#[derive(Clone, PartialEq)]
pub struct SavedStarGiftConstructor {
    /// Field `name_hidden`.
    pub name_hidden: bool,
    /// Field `unsaved`.
    pub unsaved: bool,
    /// Field `refunded`.
    pub refunded: bool,
    /// Field `can_upgrade`.
    pub can_upgrade: bool,
    /// Field `pinned_to_top`.
    pub pinned_to_top: bool,
    /// Field `upgrade_separate`.
    pub upgrade_separate: bool,
    /// Field `from_id`.
    pub from_id: Option<crate::generated::types::Peer>,
    /// Field `date`.
    pub date: i32,
    /// Field `gift`.
    pub gift: crate::generated::types::StarGift,
    /// Field `message`.
    pub message: Option<crate::generated::types::TextWithEntities>,
    /// Field `msg_id`.
    pub msg_id: Option<i32>,
    /// Field `saved_id`.
    pub saved_id: Option<i64>,
    /// Field `convert_stars`.
    pub convert_stars: Option<i64>,
    /// Field `upgrade_stars`.
    pub upgrade_stars: Option<i64>,
    /// Field `can_export_at`.
    pub can_export_at: Option<i32>,
    /// Field `transfer_stars`.
    pub transfer_stars: Option<i64>,
    /// Field `can_transfer_at`.
    pub can_transfer_at: Option<i32>,
    /// Field `can_resell_at`.
    pub can_resell_at: Option<i32>,
    /// Field `collection_id`.
    pub collection_id: Option<Vec<i32>>,
    /// Field `prepaid_upgrade_hash`.
    pub prepaid_upgrade_hash: Option<crate::ByteString>,
    /// Field `drop_original_details_stars`.
    pub drop_original_details_stars: Option<i64>,
    /// Field `gift_num`.
    pub gift_num: Option<i32>,
    /// Field `can_craft_at`.
    pub can_craft_at: Option<i32>,
}
impl std::fmt::Debug for SavedStarGiftConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SavedStarGiftConstructor")
            .field("name_hidden", &self.name_hidden)
            .field("unsaved", &self.unsaved)
            .field("refunded", &self.refunded)
            .field("can_upgrade", &self.can_upgrade)
            .field("pinned_to_top", &self.pinned_to_top)
            .field("upgrade_separate", &self.upgrade_separate)
            .field("from_id", &self.from_id)
            .field("date", &self.date)
            .field("gift", &self.gift)
            .field("message", &self.message)
            .field("msg_id", &self.msg_id)
            .field("saved_id", &self.saved_id)
            .field("convert_stars", &self.convert_stars)
            .field("upgrade_stars", &self.upgrade_stars)
            .field("can_export_at", &self.can_export_at)
            .field("transfer_stars", &self.transfer_stars)
            .field("can_transfer_at", &self.can_transfer_at)
            .field("can_resell_at", &self.can_resell_at)
            .field("collection_id", &self.collection_id)
            .field("prepaid_upgrade_hash", &format_args!("<redacted>"))
            .field("drop_original_details_stars", &self.drop_original_details_stars)
            .field("gift_num", &self.gift_num)
            .field("can_craft_at", &self.can_craft_at)
            .finish()
    }
}
impl SavedStarGiftConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x41df43fc;
}
impl crate::Serialize for SavedStarGiftConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.name_hidden { 1u32 << 0 } else { 0 } | if self.unsaved { 1u32 << 5 } else { 0 } | if self.refunded { 1u32 << 9 } else { 0 } | if self.can_upgrade { 1u32 << 10 } else { 0 } | if self.pinned_to_top { 1u32 << 12 } else { 0 } | if self.upgrade_separate { 1u32 << 17 } else { 0 } | if self.from_id.is_some() { 1u32 << 1 } else { 0 } | if self.message.is_some() { 1u32 << 2 } else { 0 } | if self.msg_id.is_some() { 1u32 << 3 } else { 0 } | if self.saved_id.is_some() { 1u32 << 11 } else { 0 } | if self.convert_stars.is_some() { 1u32 << 4 } else { 0 } | if self.upgrade_stars.is_some() { 1u32 << 6 } else { 0 } | if self.can_export_at.is_some() { 1u32 << 7 } else { 0 } | if self.transfer_stars.is_some() { 1u32 << 8 } else { 0 } | if self.can_transfer_at.is_some() { 1u32 << 13 } else { 0 } | if self.can_resell_at.is_some() { 1u32 << 14 } else { 0 } | if self.collection_id.is_some() { 1u32 << 15 } else { 0 } | if self.prepaid_upgrade_hash.is_some() { 1u32 << 16 } else { 0 } | if self.drop_original_details_stars.is_some() { 1u32 << 18 } else { 0 } | if self.gift_num.is_some() { 1u32 << 19 } else { 0 } | if self.can_craft_at.is_some() { 1u32 << 20 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.from_id {
            v.serialize(out);
        }
        self.date.serialize(out);
        self.gift.serialize(out);
        if let Some(v) = &self.message {
            v.serialize(out);
        }
        if let Some(v) = &self.msg_id {
            v.serialize(out);
        }
        if let Some(v) = &self.saved_id {
            v.serialize(out);
        }
        if let Some(v) = &self.convert_stars {
            v.serialize(out);
        }
        if let Some(v) = &self.upgrade_stars {
            v.serialize(out);
        }
        if let Some(v) = &self.can_export_at {
            v.serialize(out);
        }
        if let Some(v) = &self.transfer_stars {
            v.serialize(out);
        }
        if let Some(v) = &self.can_transfer_at {
            v.serialize(out);
        }
        if let Some(v) = &self.can_resell_at {
            v.serialize(out);
        }
        if let Some(v) = &self.collection_id {
            v.serialize(out);
        }
        if let Some(v) = &self.prepaid_upgrade_hash {
            v.serialize(out);
        }
        if let Some(v) = &self.drop_original_details_stars {
            v.serialize(out);
        }
        if let Some(v) = &self.gift_num {
            v.serialize(out);
        }
        if let Some(v) = &self.can_craft_at {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for SavedStarGiftConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        if flags & !0x001fffff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x001fffff)); }
        let name_hidden = flags & (1u32 << 0) != 0;
        let unsaved = flags & (1u32 << 5) != 0;
        let refunded = flags & (1u32 << 9) != 0;
        let can_upgrade = flags & (1u32 << 10) != 0;
        let pinned_to_top = flags & (1u32 << 12) != 0;
        let upgrade_separate = flags & (1u32 << 17) != 0;
        let from_id = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let date = <i32>::deserialize_depth(input, depth)?;
        let gift = <crate::generated::types::StarGift>::deserialize_depth(input, depth)?;
        let message = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        let msg_id = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let saved_id = if flags & (1u32 << 11) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let convert_stars = if flags & (1u32 << 4) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let upgrade_stars = if flags & (1u32 << 6) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let can_export_at = if flags & (1u32 << 7) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let transfer_stars = if flags & (1u32 << 8) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let can_transfer_at = if flags & (1u32 << 13) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let can_resell_at = if flags & (1u32 << 14) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let collection_id = if flags & (1u32 << 15) != 0 { Some(<Vec<i32>>::deserialize_depth(input, depth)?) } else { None };
        let prepaid_upgrade_hash = if flags & (1u32 << 16) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let drop_original_details_stars = if flags & (1u32 << 18) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let gift_num = if flags & (1u32 << 19) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let can_craft_at = if flags & (1u32 << 20) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { name_hidden, unsaved, refunded, can_upgrade, pinned_to_top, upgrade_separate, from_id, date, gift, message, msg_id, saved_id, convert_stars, upgrade_stars, can_export_at, transfer_stars, can_transfer_at, can_resell_at, collection_id, prepaid_upgrade_hash, drop_original_details_stars, gift_num, can_craft_at })
    }
}
/// `inputSavedStarGiftUser` combinator.
#[derive(Clone, PartialEq)]
pub struct InputSavedStarGiftUserConstructor {
    /// Field `msg_id`.
    pub msg_id: i32,
}
impl std::fmt::Debug for InputSavedStarGiftUserConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputSavedStarGiftUserConstructor")
            .field("msg_id", &self.msg_id)
            .finish()
    }
}
impl InputSavedStarGiftUserConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x69279795;
}
impl crate::Serialize for InputSavedStarGiftUserConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.msg_id.serialize(out);
    }
}
impl crate::Deserialize for InputSavedStarGiftUserConstructor {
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
/// `inputSavedStarGiftChat` combinator.
#[derive(Clone, PartialEq)]
pub struct InputSavedStarGiftChatConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `saved_id`.
    pub saved_id: i64,
}
impl std::fmt::Debug for InputSavedStarGiftChatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputSavedStarGiftChatConstructor")
            .field("peer", &self.peer)
            .field("saved_id", &self.saved_id)
            .finish()
    }
}
impl InputSavedStarGiftChatConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf101aa7f;
}
impl crate::Serialize for InputSavedStarGiftChatConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
        self.saved_id.serialize(out);
    }
}
impl crate::Deserialize for InputSavedStarGiftChatConstructor {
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
        let saved_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { peer, saved_id })
    }
}
/// `inputSavedStarGiftSlug` combinator.
#[derive(Clone, PartialEq)]
pub struct InputSavedStarGiftSlugConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
}
impl std::fmt::Debug for InputSavedStarGiftSlugConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputSavedStarGiftSlugConstructor")
            .field("slug", &self.slug)
            .finish()
    }
}
impl InputSavedStarGiftSlugConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2085c238;
}
impl crate::Serialize for InputSavedStarGiftSlugConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.slug.serialize(out);
    }
}
impl crate::Deserialize for InputSavedStarGiftSlugConstructor {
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
/// `paidReactionPrivacyDefault` combinator.
#[derive(Clone, PartialEq)]
pub struct PaidReactionPrivacyDefaultConstructor {
}
impl std::fmt::Debug for PaidReactionPrivacyDefaultConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PaidReactionPrivacyDefaultConstructor")
            .finish()
    }
}
impl PaidReactionPrivacyDefaultConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x206ad49e;
}
impl crate::Serialize for PaidReactionPrivacyDefaultConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PaidReactionPrivacyDefaultConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `paidReactionPrivacyAnonymous` combinator.
#[derive(Clone, PartialEq)]
pub struct PaidReactionPrivacyAnonymousConstructor {
}
impl std::fmt::Debug for PaidReactionPrivacyAnonymousConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PaidReactionPrivacyAnonymousConstructor")
            .finish()
    }
}
impl PaidReactionPrivacyAnonymousConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1f0c1ad9;
}
impl crate::Serialize for PaidReactionPrivacyAnonymousConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for PaidReactionPrivacyAnonymousConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `paidReactionPrivacyPeer` combinator.
#[derive(Clone, PartialEq)]
pub struct PaidReactionPrivacyPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
}
impl std::fmt::Debug for PaidReactionPrivacyPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PaidReactionPrivacyPeerConstructor")
            .field("peer", &self.peer)
            .finish()
    }
}
impl PaidReactionPrivacyPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdc6cfcf0;
}
impl crate::Serialize for PaidReactionPrivacyPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.peer.serialize(out);
    }
}
impl crate::Deserialize for PaidReactionPrivacyPeerConstructor {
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
/// `requirementToContactEmpty` combinator.
#[derive(Clone, PartialEq)]
pub struct RequirementToContactEmptyConstructor {
}
impl std::fmt::Debug for RequirementToContactEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequirementToContactEmptyConstructor")
            .finish()
    }
}
impl RequirementToContactEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x050a9839;
}
impl crate::Serialize for RequirementToContactEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for RequirementToContactEmptyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `requirementToContactPremium` combinator.
#[derive(Clone, PartialEq)]
pub struct RequirementToContactPremiumConstructor {
}
impl std::fmt::Debug for RequirementToContactPremiumConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequirementToContactPremiumConstructor")
            .finish()
    }
}
impl RequirementToContactPremiumConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe581e4e9;
}
impl crate::Serialize for RequirementToContactPremiumConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for RequirementToContactPremiumConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `requirementToContactPaidMessages` combinator.
#[derive(Clone, PartialEq)]
pub struct RequirementToContactPaidMessagesConstructor {
    /// Field `stars_amount`.
    pub stars_amount: i64,
}
impl std::fmt::Debug for RequirementToContactPaidMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequirementToContactPaidMessagesConstructor")
            .field("stars_amount", &self.stars_amount)
            .finish()
    }
}
impl RequirementToContactPaidMessagesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb4f67e93;
}
impl crate::Serialize for RequirementToContactPaidMessagesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.stars_amount.serialize(out);
    }
}
impl crate::Deserialize for RequirementToContactPaidMessagesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let stars_amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { stars_amount })
    }
}
/// `businessBotRights` combinator.
#[derive(Clone, PartialEq)]
pub struct BusinessBotRightsConstructor {
    /// Field `reply`.
    pub reply: bool,
    /// Field `read_messages`.
    pub read_messages: bool,
    /// Field `delete_sent_messages`.
    pub delete_sent_messages: bool,
    /// Field `delete_received_messages`.
    pub delete_received_messages: bool,
    /// Field `edit_name`.
    pub edit_name: bool,
    /// Field `edit_bio`.
    pub edit_bio: bool,
    /// Field `edit_profile_photo`.
    pub edit_profile_photo: bool,
    /// Field `edit_username`.
    pub edit_username: bool,
    /// Field `view_gifts`.
    pub view_gifts: bool,
    /// Field `sell_gifts`.
    pub sell_gifts: bool,
    /// Field `change_gift_settings`.
    pub change_gift_settings: bool,
    /// Field `transfer_and_upgrade_gifts`.
    pub transfer_and_upgrade_gifts: bool,
    /// Field `transfer_stars`.
    pub transfer_stars: bool,
    /// Field `manage_stories`.
    pub manage_stories: bool,
}
impl std::fmt::Debug for BusinessBotRightsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BusinessBotRightsConstructor")
            .field("reply", &self.reply)
            .field("read_messages", &self.read_messages)
            .field("delete_sent_messages", &self.delete_sent_messages)
            .field("delete_received_messages", &self.delete_received_messages)
            .field("edit_name", &self.edit_name)
            .field("edit_bio", &self.edit_bio)
            .field("edit_profile_photo", &self.edit_profile_photo)
            .field("edit_username", &self.edit_username)
            .field("view_gifts", &self.view_gifts)
            .field("sell_gifts", &self.sell_gifts)
            .field("change_gift_settings", &self.change_gift_settings)
            .field("transfer_and_upgrade_gifts", &self.transfer_and_upgrade_gifts)
            .field("transfer_stars", &self.transfer_stars)
            .field("manage_stories", &self.manage_stories)
            .finish()
    }
}
impl BusinessBotRightsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa0624cf7;
}
impl crate::Serialize for BusinessBotRightsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.reply { 1u32 << 0 } else { 0 } | if self.read_messages { 1u32 << 1 } else { 0 } | if self.delete_sent_messages { 1u32 << 2 } else { 0 } | if self.delete_received_messages { 1u32 << 3 } else { 0 } | if self.edit_name { 1u32 << 4 } else { 0 } | if self.edit_bio { 1u32 << 5 } else { 0 } | if self.edit_profile_photo { 1u32 << 6 } else { 0 } | if self.edit_username { 1u32 << 7 } else { 0 } | if self.view_gifts { 1u32 << 8 } else { 0 } | if self.sell_gifts { 1u32 << 9 } else { 0 } | if self.change_gift_settings { 1u32 << 10 } else { 0 } | if self.transfer_and_upgrade_gifts { 1u32 << 11 } else { 0 } | if self.transfer_stars { 1u32 << 12 } else { 0 } | if self.manage_stories { 1u32 << 13 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
    }
}
impl crate::Deserialize for BusinessBotRightsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let reply = flags & (1u32 << 0) != 0;
        let read_messages = flags & (1u32 << 1) != 0;
        let delete_sent_messages = flags & (1u32 << 2) != 0;
        let delete_received_messages = flags & (1u32 << 3) != 0;
        let edit_name = flags & (1u32 << 4) != 0;
        let edit_bio = flags & (1u32 << 5) != 0;
        let edit_profile_photo = flags & (1u32 << 6) != 0;
        let edit_username = flags & (1u32 << 7) != 0;
        let view_gifts = flags & (1u32 << 8) != 0;
        let sell_gifts = flags & (1u32 << 9) != 0;
        let change_gift_settings = flags & (1u32 << 10) != 0;
        let transfer_and_upgrade_gifts = flags & (1u32 << 11) != 0;
        let transfer_stars = flags & (1u32 << 12) != 0;
        let manage_stories = flags & (1u32 << 13) != 0;
        Ok(Self { reply, read_messages, delete_sent_messages, delete_received_messages, edit_name, edit_bio, edit_profile_photo, edit_username, view_gifts, sell_gifts, change_gift_settings, transfer_and_upgrade_gifts, transfer_stars, manage_stories })
    }
}
/// `disallowedGiftsSettings` combinator.
#[derive(Clone, PartialEq)]
pub struct DisallowedGiftsSettingsConstructor {
    /// Field `disallow_unlimited_stargifts`.
    pub disallow_unlimited_stargifts: bool,
    /// Field `disallow_limited_stargifts`.
    pub disallow_limited_stargifts: bool,
    /// Field `disallow_unique_stargifts`.
    pub disallow_unique_stargifts: bool,
    /// Field `disallow_premium_gifts`.
    pub disallow_premium_gifts: bool,
    /// Field `disallow_stargifts_from_channels`.
    pub disallow_stargifts_from_channels: bool,
}
impl std::fmt::Debug for DisallowedGiftsSettingsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DisallowedGiftsSettingsConstructor")
            .field("disallow_unlimited_stargifts", &self.disallow_unlimited_stargifts)
            .field("disallow_limited_stargifts", &self.disallow_limited_stargifts)
            .field("disallow_unique_stargifts", &self.disallow_unique_stargifts)
            .field("disallow_premium_gifts", &self.disallow_premium_gifts)
            .field("disallow_stargifts_from_channels", &self.disallow_stargifts_from_channels)
            .finish()
    }
}
impl DisallowedGiftsSettingsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x71f276c4;
}
impl crate::Serialize for DisallowedGiftsSettingsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.disallow_unlimited_stargifts { 1u32 << 0 } else { 0 } | if self.disallow_limited_stargifts { 1u32 << 1 } else { 0 } | if self.disallow_unique_stargifts { 1u32 << 2 } else { 0 } | if self.disallow_premium_gifts { 1u32 << 3 } else { 0 } | if self.disallow_stargifts_from_channels { 1u32 << 4 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
    }
}
impl crate::Deserialize for DisallowedGiftsSettingsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let disallow_unlimited_stargifts = flags & (1u32 << 0) != 0;
        let disallow_limited_stargifts = flags & (1u32 << 1) != 0;
        let disallow_unique_stargifts = flags & (1u32 << 2) != 0;
        let disallow_premium_gifts = flags & (1u32 << 3) != 0;
        let disallow_stargifts_from_channels = flags & (1u32 << 4) != 0;
        Ok(Self { disallow_unlimited_stargifts, disallow_limited_stargifts, disallow_unique_stargifts, disallow_premium_gifts, disallow_stargifts_from_channels })
    }
}
/// `sponsoredPeer` combinator.
#[derive(Clone, PartialEq)]
pub struct SponsoredPeerConstructor {
    /// Field `random_id`.
    pub random_id: crate::Bytes,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `sponsor_info`.
    pub sponsor_info: Option<crate::ByteString>,
    /// Field `additional_info`.
    pub additional_info: Option<crate::ByteString>,
}
impl std::fmt::Debug for SponsoredPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SponsoredPeerConstructor")
            .field("random_id", &format_args!("<redacted>"))
            .field("peer", &self.peer)
            .field("sponsor_info", &self.sponsor_info)
            .field("additional_info", &self.additional_info)
            .finish()
    }
}
impl SponsoredPeerConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc69708d3;
}
impl crate::Serialize for SponsoredPeerConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.sponsor_info.is_some() { 1u32 << 0 } else { 0 } | if self.additional_info.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.random_id.serialize(out);
        self.peer.serialize(out);
        if let Some(v) = &self.sponsor_info {
            v.serialize(out);
        }
        if let Some(v) = &self.additional_info {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for SponsoredPeerConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let random_id = <crate::Bytes>::deserialize_depth(input, depth)?;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let sponsor_info = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let additional_info = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { random_id, peer, sponsor_info, additional_info })
    }
}
/// `starGiftAttributeIdModel` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeIdModelConstructor {
    /// Field `document_id`.
    pub document_id: i64,
}
impl std::fmt::Debug for StarGiftAttributeIdModelConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeIdModelConstructor")
            .field("document_id", &self.document_id)
            .finish()
    }
}
impl StarGiftAttributeIdModelConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x48aaae3c;
}
impl crate::Serialize for StarGiftAttributeIdModelConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.document_id.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAttributeIdModelConstructor {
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
/// `starGiftAttributeIdPattern` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeIdPatternConstructor {
    /// Field `document_id`.
    pub document_id: i64,
}
impl std::fmt::Debug for StarGiftAttributeIdPatternConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeIdPatternConstructor")
            .field("document_id", &self.document_id)
            .finish()
    }
}
impl StarGiftAttributeIdPatternConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4a162433;
}
impl crate::Serialize for StarGiftAttributeIdPatternConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.document_id.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAttributeIdPatternConstructor {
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
/// `starGiftAttributeIdBackdrop` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeIdBackdropConstructor {
    /// Field `backdrop_id`.
    pub backdrop_id: i32,
}
impl std::fmt::Debug for StarGiftAttributeIdBackdropConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeIdBackdropConstructor")
            .field("backdrop_id", &self.backdrop_id)
            .finish()
    }
}
impl StarGiftAttributeIdBackdropConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1f01c757;
}
impl crate::Serialize for StarGiftAttributeIdBackdropConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.backdrop_id.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAttributeIdBackdropConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let backdrop_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { backdrop_id })
    }
}
/// `starGiftAttributeCounter` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeCounterConstructor {
    /// Field `attribute`.
    pub attribute: crate::generated::types::StarGiftAttributeId,
    /// Field `count`.
    pub count: i32,
}
impl std::fmt::Debug for StarGiftAttributeCounterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeCounterConstructor")
            .field("attribute", &self.attribute)
            .field("count", &self.count)
            .finish()
    }
}
impl StarGiftAttributeCounterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2eb1b658;
}
impl crate::Serialize for StarGiftAttributeCounterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.attribute.serialize(out);
        self.count.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAttributeCounterConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let attribute = <crate::generated::types::StarGiftAttributeId>::deserialize_depth(input, depth)?;
        let count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { attribute, count })
    }
}
/// `pendingSuggestion` combinator.
#[derive(Clone, PartialEq)]
pub struct PendingSuggestionConstructor {
    /// Field `suggestion`.
    pub suggestion: crate::ByteString,
    /// Field `title`.
    pub title: crate::generated::types::TextWithEntities,
    /// Field `description`.
    pub description: crate::generated::types::TextWithEntities,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for PendingSuggestionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PendingSuggestionConstructor")
            .field("suggestion", &self.suggestion)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("url", &self.url)
            .finish()
    }
}
impl PendingSuggestionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe7e82e12;
}
impl crate::Serialize for PendingSuggestionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.suggestion.serialize(out);
        self.title.serialize(out);
        self.description.serialize(out);
        self.url.serialize(out);
    }
}
impl crate::Deserialize for PendingSuggestionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let suggestion = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let description = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { suggestion, title, description, url })
    }
}
/// `todoItem` combinator.
#[derive(Clone, PartialEq)]
pub struct TodoItemConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `title`.
    pub title: crate::generated::types::TextWithEntities,
}
impl std::fmt::Debug for TodoItemConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TodoItemConstructor")
            .field("id", &self.id)
            .field("title", &self.title)
            .finish()
    }
}
impl TodoItemConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcba9a52f;
}
impl crate::Serialize for TodoItemConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.title.serialize(out);
    }
}
impl crate::Deserialize for TodoItemConstructor {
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
        let title = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        Ok(Self { id, title })
    }
}
/// `todoList` combinator.
#[derive(Clone, PartialEq)]
pub struct TodoListConstructor {
    /// Field `others_can_append`.
    pub others_can_append: bool,
    /// Field `others_can_complete`.
    pub others_can_complete: bool,
    /// Field `title`.
    pub title: crate::generated::types::TextWithEntities,
    /// Field `list`.
    pub list: Vec<crate::generated::types::TodoItem>,
}
impl std::fmt::Debug for TodoListConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TodoListConstructor")
            .field("others_can_append", &self.others_can_append)
            .field("others_can_complete", &self.others_can_complete)
            .field("title", &self.title)
            .field("list", &self.list)
            .finish()
    }
}
impl TodoListConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x49b92a26;
}
impl crate::Serialize for TodoListConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.others_can_append { 1u32 << 0 } else { 0 } | if self.others_can_complete { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.title.serialize(out);
        self.list.serialize(out);
    }
}
impl crate::Deserialize for TodoListConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let others_can_append = flags & (1u32 << 0) != 0;
        let others_can_complete = flags & (1u32 << 1) != 0;
        let title = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let list = <Vec<crate::generated::types::TodoItem>>::deserialize_depth(input, depth)?;
        Ok(Self { others_can_append, others_can_complete, title, list })
    }
}
/// `todoCompletion` combinator.
#[derive(Clone, PartialEq)]
pub struct TodoCompletionConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `completed_by`.
    pub completed_by: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for TodoCompletionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TodoCompletionConstructor")
            .field("id", &self.id)
            .field("completed_by", &self.completed_by)
            .field("date", &self.date)
            .finish()
    }
}
impl TodoCompletionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x221bb5e4;
}
impl crate::Serialize for TodoCompletionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.completed_by.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for TodoCompletionConstructor {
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
        let completed_by = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { id, completed_by, date })
    }
}
/// `suggestedPost` combinator.
#[derive(Clone, PartialEq)]
pub struct SuggestedPostConstructor {
    /// Field `accepted`.
    pub accepted: bool,
    /// Field `rejected`.
    pub rejected: bool,
    /// Field `price`.
    pub price: Option<crate::generated::types::StarsAmount>,
    /// Field `schedule_date`.
    pub schedule_date: Option<i32>,
}
impl std::fmt::Debug for SuggestedPostConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SuggestedPostConstructor")
            .field("accepted", &self.accepted)
            .field("rejected", &self.rejected)
            .field("price", &self.price)
            .field("schedule_date", &self.schedule_date)
            .finish()
    }
}
impl SuggestedPostConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0e8e37e5;
}
impl crate::Serialize for SuggestedPostConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.accepted { 1u32 << 1 } else { 0 } | if self.rejected { 1u32 << 2 } else { 0 } | if self.price.is_some() { 1u32 << 3 } else { 0 } | if self.schedule_date.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.price {
            v.serialize(out);
        }
        if let Some(v) = &self.schedule_date {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for SuggestedPostConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let accepted = flags & (1u32 << 1) != 0;
        let rejected = flags & (1u32 << 2) != 0;
        let price = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::StarsAmount>::deserialize_depth(input, depth)?) } else { None };
        let schedule_date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { accepted, rejected, price, schedule_date })
    }
}
/// `starsRating` combinator.
#[derive(Clone, PartialEq)]
pub struct StarsRatingConstructor {
    /// Field `level`.
    pub level: i32,
    /// Field `current_level_stars`.
    pub current_level_stars: i64,
    /// Field `stars`.
    pub stars: i64,
    /// Field `next_level_stars`.
    pub next_level_stars: Option<i64>,
}
impl std::fmt::Debug for StarsRatingConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarsRatingConstructor")
            .field("level", &self.level)
            .field("current_level_stars", &self.current_level_stars)
            .field("stars", &self.stars)
            .field("next_level_stars", &self.next_level_stars)
            .finish()
    }
}
impl StarsRatingConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1b0e4f07;
}
impl crate::Serialize for StarsRatingConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.next_level_stars.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.level.serialize(out);
        self.current_level_stars.serialize(out);
        self.stars.serialize(out);
        if let Some(v) = &self.next_level_stars {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StarsRatingConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let level = <i32>::deserialize_depth(input, depth)?;
        let current_level_stars = <i64>::deserialize_depth(input, depth)?;
        let stars = <i64>::deserialize_depth(input, depth)?;
        let next_level_stars = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { level, current_level_stars, stars, next_level_stars })
    }
}
/// `starGiftCollection` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftCollectionConstructor {
    /// Field `collection_id`.
    pub collection_id: i32,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `icon`.
    pub icon: Option<crate::generated::types::Document>,
    /// Field `gifts_count`.
    pub gifts_count: i32,
    /// Field `hash`.
    pub hash: i64,
}
impl std::fmt::Debug for StarGiftCollectionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftCollectionConstructor")
            .field("collection_id", &self.collection_id)
            .field("title", &self.title)
            .field("icon", &self.icon)
            .field("gifts_count", &self.gifts_count)
            .field("hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl StarGiftCollectionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9d6b13b0;
}
impl crate::Serialize for StarGiftCollectionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.icon.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.collection_id.serialize(out);
        self.title.serialize(out);
        if let Some(v) = &self.icon {
            v.serialize(out);
        }
        self.gifts_count.serialize(out);
        self.hash.serialize(out);
    }
}
impl crate::Deserialize for StarGiftCollectionConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let collection_id = <i32>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let icon = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        let gifts_count = <i32>::deserialize_depth(input, depth)?;
        let hash = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { collection_id, title, icon, gifts_count, hash })
    }
}
/// `storyAlbum` combinator.
#[derive(Clone, PartialEq)]
pub struct StoryAlbumConstructor {
    /// Field `album_id`.
    pub album_id: i32,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `icon_photo`.
    pub icon_photo: Option<crate::generated::types::Photo>,
    /// Field `icon_video`.
    pub icon_video: Option<crate::generated::types::Document>,
}
impl std::fmt::Debug for StoryAlbumConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoryAlbumConstructor")
            .field("album_id", &self.album_id)
            .field("title", &self.title)
            .field("icon_photo", &self.icon_photo)
            .field("icon_video", &self.icon_video)
            .finish()
    }
}
impl StoryAlbumConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9325705a;
}
impl crate::Serialize for StoryAlbumConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.icon_photo.is_some() { 1u32 << 0 } else { 0 } | if self.icon_video.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.album_id.serialize(out);
        self.title.serialize(out);
        if let Some(v) = &self.icon_photo {
            v.serialize(out);
        }
        if let Some(v) = &self.icon_video {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StoryAlbumConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let album_id = <i32>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let icon_photo = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        let icon_video = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { album_id, title, icon_photo, icon_video })
    }
}
/// `searchPostsFlood` combinator.
#[derive(Clone, PartialEq)]
pub struct SearchPostsFloodConstructor {
    /// Field `query_is_free`.
    pub query_is_free: bool,
    /// Field `total_daily`.
    pub total_daily: i32,
    /// Field `remains`.
    pub remains: i32,
    /// Field `wait_till`.
    pub wait_till: Option<i32>,
    /// Field `stars_amount`.
    pub stars_amount: i64,
}
impl std::fmt::Debug for SearchPostsFloodConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchPostsFloodConstructor")
            .field("query_is_free", &self.query_is_free)
            .field("total_daily", &self.total_daily)
            .field("remains", &self.remains)
            .field("wait_till", &self.wait_till)
            .field("stars_amount", &self.stars_amount)
            .finish()
    }
}
impl SearchPostsFloodConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3e0b5b6a;
}
impl crate::Serialize for SearchPostsFloodConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.query_is_free { 1u32 << 0 } else { 0 } | if self.wait_till.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.total_daily.serialize(out);
        self.remains.serialize(out);
        if let Some(v) = &self.wait_till {
            v.serialize(out);
        }
        self.stars_amount.serialize(out);
    }
}
impl crate::Deserialize for SearchPostsFloodConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let query_is_free = flags & (1u32 << 0) != 0;
        let total_daily = <i32>::deserialize_depth(input, depth)?;
        let remains = <i32>::deserialize_depth(input, depth)?;
        let wait_till = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let stars_amount = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { query_is_free, total_daily, remains, wait_till, stars_amount })
    }
}
/// `profileTabPosts` combinator.
#[derive(Clone, PartialEq)]
pub struct ProfileTabPostsConstructor {
}
impl std::fmt::Debug for ProfileTabPostsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProfileTabPostsConstructor")
            .finish()
    }
}
impl ProfileTabPostsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xb98cd696;
}
impl crate::Serialize for ProfileTabPostsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ProfileTabPostsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `profileTabGifts` combinator.
#[derive(Clone, PartialEq)]
pub struct ProfileTabGiftsConstructor {
}
impl std::fmt::Debug for ProfileTabGiftsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProfileTabGiftsConstructor")
            .finish()
    }
}
impl ProfileTabGiftsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4d4bd46a;
}
impl crate::Serialize for ProfileTabGiftsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ProfileTabGiftsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `profileTabMedia` combinator.
#[derive(Clone, PartialEq)]
pub struct ProfileTabMediaConstructor {
}
impl std::fmt::Debug for ProfileTabMediaConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProfileTabMediaConstructor")
            .finish()
    }
}
impl ProfileTabMediaConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x72c64955;
}
impl crate::Serialize for ProfileTabMediaConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ProfileTabMediaConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `profileTabFiles` combinator.
#[derive(Clone, PartialEq)]
pub struct ProfileTabFilesConstructor {
}
impl std::fmt::Debug for ProfileTabFilesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProfileTabFilesConstructor")
            .finish()
    }
}
impl ProfileTabFilesConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xab339c00;
}
impl crate::Serialize for ProfileTabFilesConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ProfileTabFilesConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `profileTabMusic` combinator.
#[derive(Clone, PartialEq)]
pub struct ProfileTabMusicConstructor {
}
impl std::fmt::Debug for ProfileTabMusicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProfileTabMusicConstructor")
            .finish()
    }
}
impl ProfileTabMusicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9f27d26e;
}
impl crate::Serialize for ProfileTabMusicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ProfileTabMusicConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `profileTabVoice` combinator.
#[derive(Clone, PartialEq)]
pub struct ProfileTabVoiceConstructor {
}
impl std::fmt::Debug for ProfileTabVoiceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProfileTabVoiceConstructor")
            .finish()
    }
}
impl ProfileTabVoiceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xe477092e;
}
impl crate::Serialize for ProfileTabVoiceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ProfileTabVoiceConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `profileTabLinks` combinator.
#[derive(Clone, PartialEq)]
pub struct ProfileTabLinksConstructor {
}
impl std::fmt::Debug for ProfileTabLinksConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProfileTabLinksConstructor")
            .finish()
    }
}
impl ProfileTabLinksConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd3656499;
}
impl crate::Serialize for ProfileTabLinksConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ProfileTabLinksConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `profileTabGifs` combinator.
#[derive(Clone, PartialEq)]
pub struct ProfileTabGifsConstructor {
}
impl std::fmt::Debug for ProfileTabGifsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProfileTabGifsConstructor")
            .finish()
    }
}
impl ProfileTabGifsConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xa2c0f695;
}
impl crate::Serialize for ProfileTabGifsConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for ProfileTabGifsConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputChatThemeEmpty` combinator.
#[derive(Clone, PartialEq)]
pub struct InputChatThemeEmptyConstructor {
}
impl std::fmt::Debug for InputChatThemeEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputChatThemeEmptyConstructor")
            .finish()
    }
}
impl InputChatThemeEmptyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x83268483;
}
impl crate::Serialize for InputChatThemeEmptyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for InputChatThemeEmptyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `inputChatTheme` combinator.
#[derive(Clone, PartialEq)]
pub struct InputChatThemeConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
}
impl std::fmt::Debug for InputChatThemeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputChatThemeConstructor")
            .field("emoticon", &self.emoticon)
            .finish()
    }
}
impl InputChatThemeConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc93de95c;
}
impl crate::Serialize for InputChatThemeConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.emoticon.serialize(out);
    }
}
impl crate::Deserialize for InputChatThemeConstructor {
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
/// `inputChatThemeUniqueGift` combinator.
#[derive(Clone, PartialEq)]
pub struct InputChatThemeUniqueGiftConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
}
impl std::fmt::Debug for InputChatThemeUniqueGiftConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputChatThemeUniqueGiftConstructor")
            .field("slug", &self.slug)
            .finish()
    }
}
impl InputChatThemeUniqueGiftConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x87e5dfe4;
}
impl crate::Serialize for InputChatThemeUniqueGiftConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.slug.serialize(out);
    }
}
impl crate::Deserialize for InputChatThemeUniqueGiftConstructor {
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
/// `starGiftUpgradePrice` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftUpgradePriceConstructor {
    /// Field `date`.
    pub date: i32,
    /// Field `upgrade_stars`.
    pub upgrade_stars: i64,
}
impl std::fmt::Debug for StarGiftUpgradePriceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftUpgradePriceConstructor")
            .field("date", &self.date)
            .field("upgrade_stars", &self.upgrade_stars)
            .finish()
    }
}
impl StarGiftUpgradePriceConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x99ea331d;
}
impl crate::Serialize for StarGiftUpgradePriceConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.date.serialize(out);
        self.upgrade_stars.serialize(out);
    }
}
impl crate::Deserialize for StarGiftUpgradePriceConstructor {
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
        let upgrade_stars = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { date, upgrade_stars })
    }
}
/// `groupCallMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct GroupCallMessageConstructor {
    /// Field `from_admin`.
    pub from_admin: bool,
    /// Field `id`.
    pub id: i32,
    /// Field `from_id`.
    pub from_id: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
    /// Field `message`.
    pub message: crate::generated::types::TextWithEntities,
    /// Field `paid_message_stars`.
    pub paid_message_stars: Option<i64>,
}
impl std::fmt::Debug for GroupCallMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupCallMessageConstructor")
            .field("from_admin", &self.from_admin)
            .field("id", &self.id)
            .field("from_id", &self.from_id)
            .field("date", &self.date)
            .field("message", &self.message)
            .field("paid_message_stars", &self.paid_message_stars)
            .finish()
    }
}
impl GroupCallMessageConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1a8afc7e;
}
impl crate::Serialize for GroupCallMessageConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.from_admin { 1u32 << 1 } else { 0 } | if self.paid_message_stars.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.from_id.serialize(out);
        self.date.serialize(out);
        self.message.serialize(out);
        if let Some(v) = &self.paid_message_stars {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for GroupCallMessageConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let from_admin = flags & (1u32 << 1) != 0;
        let id = <i32>::deserialize_depth(input, depth)?;
        let from_id = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let message = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let paid_message_stars = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { from_admin, id, from_id, date, message, paid_message_stars })
    }
}
/// `groupCallDonor` combinator.
#[derive(Clone, PartialEq)]
pub struct GroupCallDonorConstructor {
    /// Field `top`.
    pub top: bool,
    /// Field `my`.
    pub my: bool,
    /// Field `peer_id`.
    pub peer_id: Option<crate::generated::types::Peer>,
    /// Field `stars`.
    pub stars: i64,
}
impl std::fmt::Debug for GroupCallDonorConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupCallDonorConstructor")
            .field("top", &self.top)
            .field("my", &self.my)
            .field("peer_id", &self.peer_id)
            .field("stars", &self.stars)
            .finish()
    }
}
impl GroupCallDonorConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xee430c85;
}
impl crate::Serialize for GroupCallDonorConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.top { 1u32 << 0 } else { 0 } | if self.my { 1u32 << 1 } else { 0 } | if self.peer_id.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.peer_id {
            v.serialize(out);
        }
        self.stars.serialize(out);
    }
}
impl crate::Deserialize for GroupCallDonorConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let flags = u32::deserialize_depth(input, depth)?;
        if flags & !0x0000000b != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000b)); }
        let top = flags & (1u32 << 0) != 0;
        let my = flags & (1u32 << 1) != 0;
        let peer_id = if flags & (1u32 << 3) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let stars = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { top, my, peer_id, stars })
    }
}
/// `recentStory` combinator.
#[derive(Clone, PartialEq)]
pub struct RecentStoryConstructor {
    /// Field `live`.
    pub live: bool,
    /// Field `max_id`.
    pub max_id: Option<i32>,
}
impl std::fmt::Debug for RecentStoryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RecentStoryConstructor")
            .field("live", &self.live)
            .field("max_id", &self.max_id)
            .finish()
    }
}
impl RecentStoryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x711d692d;
}
impl crate::Serialize for RecentStoryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.live { 1u32 << 0 } else { 0 } | if self.max_id.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.max_id {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for RecentStoryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let live = flags & (1u32 << 0) != 0;
        let max_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { live, max_id })
    }
}
/// `auctionBidLevel` combinator.
#[derive(Clone, PartialEq)]
pub struct AuctionBidLevelConstructor {
    /// Field `pos`.
    pub pos: i32,
    /// Field `amount`.
    pub amount: i64,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for AuctionBidLevelConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuctionBidLevelConstructor")
            .field("pos", &self.pos)
            .field("amount", &self.amount)
            .field("date", &self.date)
            .finish()
    }
}
impl AuctionBidLevelConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x310240cc;
}
impl crate::Serialize for AuctionBidLevelConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.pos.serialize(out);
        self.amount.serialize(out);
        self.date.serialize(out);
    }
}
impl crate::Deserialize for AuctionBidLevelConstructor {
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
        let amount = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { pos, amount, date })
    }
}
/// `starGiftAuctionStateNotModified` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAuctionStateNotModifiedConstructor {
}
impl std::fmt::Debug for StarGiftAuctionStateNotModifiedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAuctionStateNotModifiedConstructor")
            .finish()
    }
}
impl StarGiftAuctionStateNotModifiedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xfe333952;
}
impl crate::Serialize for StarGiftAuctionStateNotModifiedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarGiftAuctionStateNotModifiedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `starGiftAuctionState` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAuctionStateConstructor {
    /// Field `version`.
    pub version: i32,
    /// Field `start_date`.
    pub start_date: i32,
    /// Field `end_date`.
    pub end_date: i32,
    /// Field `min_bid_amount`.
    pub min_bid_amount: i64,
    /// Field `bid_levels`.
    pub bid_levels: Vec<crate::generated::types::AuctionBidLevel>,
    /// Field `top_bidders`.
    pub top_bidders: Vec<i64>,
    /// Field `next_round_at`.
    pub next_round_at: i32,
    /// Field `last_gift_num`.
    pub last_gift_num: i32,
    /// Field `gifts_left`.
    pub gifts_left: i32,
    /// Field `current_round`.
    pub current_round: i32,
    /// Field `total_rounds`.
    pub total_rounds: i32,
    /// Field `rounds`.
    pub rounds: Vec<crate::generated::types::StarGiftAuctionRound>,
}
impl std::fmt::Debug for StarGiftAuctionStateConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAuctionStateConstructor")
            .field("version", &self.version)
            .field("start_date", &self.start_date)
            .field("end_date", &self.end_date)
            .field("min_bid_amount", &self.min_bid_amount)
            .field("bid_levels", &self.bid_levels)
            .field("top_bidders", &self.top_bidders)
            .field("next_round_at", &self.next_round_at)
            .field("last_gift_num", &self.last_gift_num)
            .field("gifts_left", &self.gifts_left)
            .field("current_round", &self.current_round)
            .field("total_rounds", &self.total_rounds)
            .field("rounds", &self.rounds)
            .finish()
    }
}
impl StarGiftAuctionStateConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x771a4e66;
}
impl crate::Serialize for StarGiftAuctionStateConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.version.serialize(out);
        self.start_date.serialize(out);
        self.end_date.serialize(out);
        self.min_bid_amount.serialize(out);
        self.bid_levels.serialize(out);
        self.top_bidders.serialize(out);
        self.next_round_at.serialize(out);
        self.last_gift_num.serialize(out);
        self.gifts_left.serialize(out);
        self.current_round.serialize(out);
        self.total_rounds.serialize(out);
        self.rounds.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAuctionStateConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let version = <i32>::deserialize_depth(input, depth)?;
        let start_date = <i32>::deserialize_depth(input, depth)?;
        let end_date = <i32>::deserialize_depth(input, depth)?;
        let min_bid_amount = <i64>::deserialize_depth(input, depth)?;
        let bid_levels = <Vec<crate::generated::types::AuctionBidLevel>>::deserialize_depth(input, depth)?;
        let top_bidders = <Vec<i64>>::deserialize_depth(input, depth)?;
        let next_round_at = <i32>::deserialize_depth(input, depth)?;
        let last_gift_num = <i32>::deserialize_depth(input, depth)?;
        let gifts_left = <i32>::deserialize_depth(input, depth)?;
        let current_round = <i32>::deserialize_depth(input, depth)?;
        let total_rounds = <i32>::deserialize_depth(input, depth)?;
        let rounds = <Vec<crate::generated::types::StarGiftAuctionRound>>::deserialize_depth(input, depth)?;
        Ok(Self { version, start_date, end_date, min_bid_amount, bid_levels, top_bidders, next_round_at, last_gift_num, gifts_left, current_round, total_rounds, rounds })
    }
}
/// Fields sharing bit 1 of `flags` in `starGiftAuctionStateFinished`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StarGiftAuctionStateFinishedConstructorFlags1 {
    /// Field `fragment_listed_count`.
    pub fragment_listed_count: i32,
    /// Field `fragment_listed_url`.
    pub fragment_listed_url: crate::ByteString,
}
impl std::fmt::Debug for StarGiftAuctionStateFinishedConstructorFlags1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAuctionStateFinishedConstructorFlags1")
            .field("fragment_listed_count", &self.fragment_listed_count)
            .field("fragment_listed_url", &self.fragment_listed_url)
            .finish()
    }
}
/// `starGiftAuctionStateFinished` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAuctionStateFinishedConstructor {
    /// Field `start_date`.
    pub start_date: i32,
    /// Field `end_date`.
    pub end_date: i32,
    /// Field `average_price`.
    pub average_price: i64,
    /// Field `listed_count`.
    pub listed_count: Option<i32>,
    /// Shared-bit group for bit 1 of `flags`.
    pub flags_bit1: Option<StarGiftAuctionStateFinishedConstructorFlags1>,
}
impl std::fmt::Debug for StarGiftAuctionStateFinishedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAuctionStateFinishedConstructor")
            .field("start_date", &self.start_date)
            .field("end_date", &self.end_date)
            .field("average_price", &self.average_price)
            .field("listed_count", &self.listed_count)
            .field("flags_bit1", &self.flags_bit1)
            .finish()
    }
}
impl StarGiftAuctionStateFinishedConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x972dabbf;
}
impl crate::Serialize for StarGiftAuctionStateFinishedConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.listed_count.is_some() { 1u32 << 0 } else { 0 } | if self.flags_bit1.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.start_date.serialize(out);
        self.end_date.serialize(out);
        self.average_price.serialize(out);
        if let Some(v) = &self.listed_count {
            v.serialize(out);
        }
        if let Some(g) = &self.flags_bit1 {
            g.fragment_listed_count.serialize(out);
        }
        if let Some(g) = &self.flags_bit1 {
            g.fragment_listed_url.serialize(out);
        }
    }
}
impl crate::Deserialize for StarGiftAuctionStateFinishedConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let start_date = <i32>::deserialize_depth(input, depth)?;
        let end_date = <i32>::deserialize_depth(input, depth)?;
        let average_price = <i64>::deserialize_depth(input, depth)?;
        let listed_count = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let fragment_listed_count = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let fragment_listed_url = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { start_date, end_date, average_price, listed_count, flags_bit1: match (fragment_listed_count, fragment_listed_url) { (Some(fragment_listed_count), Some(fragment_listed_url)) => Some(StarGiftAuctionStateFinishedConstructorFlags1 { fragment_listed_count, fragment_listed_url }), _ => None } })
    }
}
/// Fields sharing bit 0 of `flags` in `starGiftAuctionUserState`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StarGiftAuctionUserStateConstructorFlags0 {
    /// Field `bid_amount`.
    pub bid_amount: i64,
    /// Field `bid_date`.
    pub bid_date: i32,
    /// Field `min_bid_amount`.
    pub min_bid_amount: i64,
    /// Field `bid_peer`.
    pub bid_peer: crate::generated::types::Peer,
}
impl std::fmt::Debug for StarGiftAuctionUserStateConstructorFlags0 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAuctionUserStateConstructorFlags0")
            .field("bid_amount", &self.bid_amount)
            .field("bid_date", &self.bid_date)
            .field("min_bid_amount", &self.min_bid_amount)
            .field("bid_peer", &self.bid_peer)
            .finish()
    }
}
/// `starGiftAuctionUserState` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAuctionUserStateConstructor {
    /// Field `returned`.
    pub returned: bool,
    /// Shared-bit group for bit 0 of `flags`.
    pub flags_bit0: Option<StarGiftAuctionUserStateConstructorFlags0>,
    /// Field `acquired_count`.
    pub acquired_count: i32,
}
impl std::fmt::Debug for StarGiftAuctionUserStateConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAuctionUserStateConstructor")
            .field("returned", &self.returned)
            .field("flags_bit0", &self.flags_bit0)
            .field("acquired_count", &self.acquired_count)
            .finish()
    }
}
impl StarGiftAuctionUserStateConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x2eeed1c4;
}
impl crate::Serialize for StarGiftAuctionUserStateConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.returned { 1u32 << 1 } else { 0 } | if self.flags_bit0.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(g) = &self.flags_bit0 {
            g.bid_amount.serialize(out);
        }
        if let Some(g) = &self.flags_bit0 {
            g.bid_date.serialize(out);
        }
        if let Some(g) = &self.flags_bit0 {
            g.min_bid_amount.serialize(out);
        }
        if let Some(g) = &self.flags_bit0 {
            g.bid_peer.serialize(out);
        }
        self.acquired_count.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAuctionUserStateConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let returned = flags & (1u32 << 1) != 0;
        let bid_amount = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let bid_date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let min_bid_amount = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let bid_peer = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Peer>::deserialize_depth(input, depth)?) } else { None };
        let acquired_count = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { returned, flags_bit0: match (bid_amount, bid_date, min_bid_amount, bid_peer) { (Some(bid_amount), Some(bid_date), Some(min_bid_amount), Some(bid_peer)) => Some(StarGiftAuctionUserStateConstructorFlags0 { bid_amount, bid_date, min_bid_amount, bid_peer }), _ => None }, acquired_count })
    }
}
/// `starGiftAuctionAcquiredGift` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAuctionAcquiredGiftConstructor {
    /// Field `name_hidden`.
    pub name_hidden: bool,
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `date`.
    pub date: i32,
    /// Field `bid_amount`.
    pub bid_amount: i64,
    /// Field `round`.
    pub round: i32,
    /// Field `pos`.
    pub pos: i32,
    /// Field `message`.
    pub message: Option<crate::generated::types::TextWithEntities>,
    /// Field `gift_num`.
    pub gift_num: Option<i32>,
}
impl std::fmt::Debug for StarGiftAuctionAcquiredGiftConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAuctionAcquiredGiftConstructor")
            .field("name_hidden", &self.name_hidden)
            .field("peer", &self.peer)
            .field("date", &self.date)
            .field("bid_amount", &self.bid_amount)
            .field("round", &self.round)
            .field("pos", &self.pos)
            .field("message", &self.message)
            .field("gift_num", &self.gift_num)
            .finish()
    }
}
impl StarGiftAuctionAcquiredGiftConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x42b00348;
}
impl crate::Serialize for StarGiftAuctionAcquiredGiftConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.name_hidden { 1u32 << 0 } else { 0 } | if self.message.is_some() { 1u32 << 1 } else { 0 } | if self.gift_num.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.peer.serialize(out);
        self.date.serialize(out);
        self.bid_amount.serialize(out);
        self.round.serialize(out);
        self.pos.serialize(out);
        if let Some(v) = &self.message {
            v.serialize(out);
        }
        if let Some(v) = &self.gift_num {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for StarGiftAuctionAcquiredGiftConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let name_hidden = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let bid_amount = <i64>::deserialize_depth(input, depth)?;
        let round = <i32>::deserialize_depth(input, depth)?;
        let pos = <i32>::deserialize_depth(input, depth)?;
        let message = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?) } else { None };
        let gift_num = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { name_hidden, peer, date, bid_amount, round, pos, message, gift_num })
    }
}
/// `starGiftActiveAuctionState` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftActiveAuctionStateConstructor {
    /// Field `gift`.
    pub gift: crate::generated::types::StarGift,
    /// Field `state`.
    pub state: crate::generated::types::StarGiftAuctionState,
    /// Field `user_state`.
    pub user_state: crate::generated::types::StarGiftAuctionUserState,
}
impl std::fmt::Debug for StarGiftActiveAuctionStateConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftActiveAuctionStateConstructor")
            .field("gift", &self.gift)
            .field("state", &self.state)
            .field("user_state", &self.user_state)
            .finish()
    }
}
impl StarGiftActiveAuctionStateConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xd31bc45d;
}
impl crate::Serialize for StarGiftActiveAuctionStateConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.gift.serialize(out);
        self.state.serialize(out);
        self.user_state.serialize(out);
    }
}
impl crate::Deserialize for StarGiftActiveAuctionStateConstructor {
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
        let state = <crate::generated::types::StarGiftAuctionState>::deserialize_depth(input, depth)?;
        let user_state = <crate::generated::types::StarGiftAuctionUserState>::deserialize_depth(input, depth)?;
        Ok(Self { gift, state, user_state })
    }
}
/// `inputStarGiftAuction` combinator.
#[derive(Clone, PartialEq)]
pub struct InputStarGiftAuctionConstructor {
    /// Field `gift_id`.
    pub gift_id: i64,
}
impl std::fmt::Debug for InputStarGiftAuctionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStarGiftAuctionConstructor")
            .field("gift_id", &self.gift_id)
            .finish()
    }
}
impl InputStarGiftAuctionConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x02e16c98;
}
impl crate::Serialize for InputStarGiftAuctionConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.gift_id.serialize(out);
    }
}
impl crate::Deserialize for InputStarGiftAuctionConstructor {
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
        Ok(Self { gift_id })
    }
}
/// `inputStarGiftAuctionSlug` combinator.
#[derive(Clone, PartialEq)]
pub struct InputStarGiftAuctionSlugConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
}
impl std::fmt::Debug for InputStarGiftAuctionSlugConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStarGiftAuctionSlugConstructor")
            .field("slug", &self.slug)
            .finish()
    }
}
impl InputStarGiftAuctionSlugConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x7ab58308;
}
impl crate::Serialize for InputStarGiftAuctionSlugConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.slug.serialize(out);
    }
}
impl crate::Deserialize for InputStarGiftAuctionSlugConstructor {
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
/// `passkey` combinator.
#[derive(Clone, PartialEq)]
pub struct PasskeyConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `name`.
    pub name: crate::ByteString,
    /// Field `date`.
    pub date: i32,
    /// Field `software_emoji_id`.
    pub software_emoji_id: Option<i64>,
    /// Field `last_usage_date`.
    pub last_usage_date: Option<i32>,
}
impl std::fmt::Debug for PasskeyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PasskeyConstructor")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("date", &self.date)
            .field("software_emoji_id", &self.software_emoji_id)
            .field("last_usage_date", &self.last_usage_date)
            .finish()
    }
}
impl PasskeyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x98613ebf;
}
impl crate::Serialize for PasskeyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.software_emoji_id.is_some() { 1u32 << 0 } else { 0 } | if self.last_usage_date.is_some() { 1u32 << 1 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.name.serialize(out);
        self.date.serialize(out);
        if let Some(v) = &self.software_emoji_id {
            v.serialize(out);
        }
        if let Some(v) = &self.last_usage_date {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for PasskeyConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let software_emoji_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let last_usage_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { id, name, date, software_emoji_id, last_usage_date })
    }
}
/// `inputPasskeyResponseRegister` combinator.
#[derive(Clone, PartialEq)]
pub struct InputPasskeyResponseRegisterConstructor {
    /// Field `client_data`.
    pub client_data: crate::generated::types::DataJSON,
    /// Field `attestation_data`.
    pub attestation_data: crate::Bytes,
}
impl std::fmt::Debug for InputPasskeyResponseRegisterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPasskeyResponseRegisterConstructor")
            .field("client_data", &self.client_data)
            .field("attestation_data", &format_args!("<redacted>"))
            .finish()
    }
}
impl InputPasskeyResponseRegisterConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3e63935c;
}
impl crate::Serialize for InputPasskeyResponseRegisterConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.client_data.serialize(out);
        self.attestation_data.serialize(out);
    }
}
impl crate::Deserialize for InputPasskeyResponseRegisterConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let client_data = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        let attestation_data = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { client_data, attestation_data })
    }
}
/// `inputPasskeyResponseLogin` combinator.
#[derive(Clone, PartialEq)]
pub struct InputPasskeyResponseLoginConstructor {
    /// Field `client_data`.
    pub client_data: crate::generated::types::DataJSON,
    /// Field `authenticator_data`.
    pub authenticator_data: crate::Bytes,
    /// Field `signature`.
    pub signature: crate::Bytes,
    /// Field `user_handle`.
    pub user_handle: crate::ByteString,
}
impl std::fmt::Debug for InputPasskeyResponseLoginConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPasskeyResponseLoginConstructor")
            .field("client_data", &self.client_data)
            .field("authenticator_data", &format_args!("<redacted>"))
            .field("signature", &format_args!("<redacted>"))
            .field("user_handle", &self.user_handle)
            .finish()
    }
}
impl InputPasskeyResponseLoginConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xc31fc14a;
}
impl crate::Serialize for InputPasskeyResponseLoginConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.client_data.serialize(out);
        self.authenticator_data.serialize(out);
        self.signature.serialize(out);
        self.user_handle.serialize(out);
    }
}
impl crate::Deserialize for InputPasskeyResponseLoginConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let client_data = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        let authenticator_data = <crate::Bytes>::deserialize_depth(input, depth)?;
        let signature = <crate::Bytes>::deserialize_depth(input, depth)?;
        let user_handle = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { client_data, authenticator_data, signature, user_handle })
    }
}
/// `inputPasskeyCredentialPublicKey` combinator.
#[derive(Clone, PartialEq)]
pub struct InputPasskeyCredentialPublicKeyConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `raw_id`.
    pub raw_id: crate::ByteString,
    /// Field `response`.
    pub response: crate::generated::types::InputPasskeyResponse,
}
impl std::fmt::Debug for InputPasskeyCredentialPublicKeyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPasskeyCredentialPublicKeyConstructor")
            .field("id", &self.id)
            .field("raw_id", &self.raw_id)
            .field("response", &self.response)
            .finish()
    }
}
impl InputPasskeyCredentialPublicKeyConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3c27b78f;
}
impl crate::Serialize for InputPasskeyCredentialPublicKeyConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.raw_id.serialize(out);
        self.response.serialize(out);
    }
}
impl crate::Deserialize for InputPasskeyCredentialPublicKeyConstructor {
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
        let raw_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let response = <crate::generated::types::InputPasskeyResponse>::deserialize_depth(input, depth)?;
        Ok(Self { id, raw_id, response })
    }
}
/// `starGiftBackground` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftBackgroundConstructor {
    /// Field `center_color`.
    pub center_color: i32,
    /// Field `edge_color`.
    pub edge_color: i32,
    /// Field `text_color`.
    pub text_color: i32,
}
impl std::fmt::Debug for StarGiftBackgroundConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftBackgroundConstructor")
            .field("center_color", &self.center_color)
            .field("edge_color", &self.edge_color)
            .field("text_color", &self.text_color)
            .finish()
    }
}
impl StarGiftBackgroundConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xaff56398;
}
impl crate::Serialize for StarGiftBackgroundConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.center_color.serialize(out);
        self.edge_color.serialize(out);
        self.text_color.serialize(out);
    }
}
impl crate::Deserialize for StarGiftBackgroundConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let center_color = <i32>::deserialize_depth(input, depth)?;
        let edge_color = <i32>::deserialize_depth(input, depth)?;
        let text_color = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { center_color, edge_color, text_color })
    }
}
/// `starGiftAuctionRound` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAuctionRoundConstructor {
    /// Field `num`.
    pub num: i32,
    /// Field `duration`.
    pub duration: i32,
}
impl std::fmt::Debug for StarGiftAuctionRoundConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAuctionRoundConstructor")
            .field("num", &self.num)
            .field("duration", &self.duration)
            .finish()
    }
}
impl StarGiftAuctionRoundConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x3aae0528;
}
impl crate::Serialize for StarGiftAuctionRoundConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.num.serialize(out);
        self.duration.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAuctionRoundConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let num = <i32>::deserialize_depth(input, depth)?;
        let duration = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { num, duration })
    }
}
/// `starGiftAuctionRoundExtendable` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAuctionRoundExtendableConstructor {
    /// Field `num`.
    pub num: i32,
    /// Field `duration`.
    pub duration: i32,
    /// Field `extend_top`.
    pub extend_top: i32,
    /// Field `extend_window`.
    pub extend_window: i32,
}
impl std::fmt::Debug for StarGiftAuctionRoundExtendableConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAuctionRoundExtendableConstructor")
            .field("num", &self.num)
            .field("duration", &self.duration)
            .field("extend_top", &self.extend_top)
            .field("extend_window", &self.extend_window)
            .finish()
    }
}
impl StarGiftAuctionRoundExtendableConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0aa021e5;
}
impl crate::Serialize for StarGiftAuctionRoundExtendableConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.num.serialize(out);
        self.duration.serialize(out);
        self.extend_top.serialize(out);
        self.extend_window.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAuctionRoundExtendableConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let num = <i32>::deserialize_depth(input, depth)?;
        let duration = <i32>::deserialize_depth(input, depth)?;
        let extend_top = <i32>::deserialize_depth(input, depth)?;
        let extend_window = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { num, duration, extend_top, extend_window })
    }
}
/// `starGiftAttributeRarity` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeRarityConstructor {
    /// Field `permille`.
    pub permille: i32,
}
impl std::fmt::Debug for StarGiftAttributeRarityConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeRarityConstructor")
            .field("permille", &self.permille)
            .finish()
    }
}
impl StarGiftAttributeRarityConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x36437737;
}
impl crate::Serialize for StarGiftAttributeRarityConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.permille.serialize(out);
    }
}
impl crate::Deserialize for StarGiftAttributeRarityConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let permille = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { permille })
    }
}
/// `starGiftAttributeRarityUncommon` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeRarityUncommonConstructor {
}
impl std::fmt::Debug for StarGiftAttributeRarityUncommonConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeRarityUncommonConstructor")
            .finish()
    }
}
impl StarGiftAttributeRarityUncommonConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xdbce6389;
}
impl crate::Serialize for StarGiftAttributeRarityUncommonConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarGiftAttributeRarityUncommonConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `starGiftAttributeRarityRare` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeRarityRareConstructor {
}
impl std::fmt::Debug for StarGiftAttributeRarityRareConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeRarityRareConstructor")
            .finish()
    }
}
impl StarGiftAttributeRarityRareConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf08d516b;
}
impl crate::Serialize for StarGiftAttributeRarityRareConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarGiftAttributeRarityRareConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `starGiftAttributeRarityEpic` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeRarityEpicConstructor {
}
impl std::fmt::Debug for StarGiftAttributeRarityEpicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeRarityEpicConstructor")
            .finish()
    }
}
impl StarGiftAttributeRarityEpicConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x78fbf3a8;
}
impl crate::Serialize for StarGiftAttributeRarityEpicConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarGiftAttributeRarityEpicConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `starGiftAttributeRarityLegendary` combinator.
#[derive(Clone, PartialEq)]
pub struct StarGiftAttributeRarityLegendaryConstructor {
}
impl std::fmt::Debug for StarGiftAttributeRarityLegendaryConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StarGiftAttributeRarityLegendaryConstructor")
            .finish()
    }
}
impl StarGiftAttributeRarityLegendaryConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcef7e7a8;
}
impl crate::Serialize for StarGiftAttributeRarityLegendaryConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
    }
}
impl crate::Deserialize for StarGiftAttributeRarityLegendaryConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        Ok(Self {  })
    }
}
/// `keyboardButtonStyle` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonStyleConstructor {
    /// Field `bg_primary`.
    pub bg_primary: bool,
    /// Field `bg_danger`.
    pub bg_danger: bool,
    /// Field `bg_success`.
    pub bg_success: bool,
    /// Field `icon`.
    pub icon: Option<i64>,
}
impl std::fmt::Debug for KeyboardButtonStyleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonStyleConstructor")
            .field("bg_primary", &self.bg_primary)
            .field("bg_danger", &self.bg_danger)
            .field("bg_success", &self.bg_success)
            .field("icon", &self.icon)
            .finish()
    }
}
impl KeyboardButtonStyleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x4fdd3430;
}
impl crate::Serialize for KeyboardButtonStyleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.bg_primary { 1u32 << 0 } else { 0 } | if self.bg_danger { 1u32 << 1 } else { 0 } | if self.bg_success { 1u32 << 2 } else { 0 } | if self.icon.is_some() { 1u32 << 3 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.icon {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for KeyboardButtonStyleConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let bg_primary = flags & (1u32 << 0) != 0;
        let bg_danger = flags & (1u32 << 1) != 0;
        let bg_success = flags & (1u32 << 2) != 0;
        let icon = if flags & (1u32 << 3) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { bg_primary, bg_danger, bg_success, icon })
    }
}
/// `inputMessageReadMetric` combinator.
#[derive(Clone, PartialEq)]
pub struct InputMessageReadMetricConstructor {
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `view_id`.
    pub view_id: i64,
    /// Field `time_in_view_ms`.
    pub time_in_view_ms: i32,
    /// Field `active_time_in_view_ms`.
    pub active_time_in_view_ms: i32,
    /// Field `height_to_viewport_ratio_permille`.
    pub height_to_viewport_ratio_permille: i32,
    /// Field `seen_range_ratio_permille`.
    pub seen_range_ratio_permille: i32,
}
impl std::fmt::Debug for InputMessageReadMetricConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessageReadMetricConstructor")
            .field("msg_id", &self.msg_id)
            .field("view_id", &self.view_id)
            .field("time_in_view_ms", &self.time_in_view_ms)
            .field("active_time_in_view_ms", &self.active_time_in_view_ms)
            .field("height_to_viewport_ratio_permille", &self.height_to_viewport_ratio_permille)
            .field("seen_range_ratio_permille", &self.seen_range_ratio_permille)
            .finish()
    }
}
impl InputMessageReadMetricConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x402b4495;
}
impl crate::Serialize for InputMessageReadMetricConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.msg_id.serialize(out);
        self.view_id.serialize(out);
        self.time_in_view_ms.serialize(out);
        self.active_time_in_view_ms.serialize(out);
        self.height_to_viewport_ratio_permille.serialize(out);
        self.seen_range_ratio_permille.serialize(out);
    }
}
impl crate::Deserialize for InputMessageReadMetricConstructor {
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
        let view_id = <i64>::deserialize_depth(input, depth)?;
        let time_in_view_ms = <i32>::deserialize_depth(input, depth)?;
        let active_time_in_view_ms = <i32>::deserialize_depth(input, depth)?;
        let height_to_viewport_ratio_permille = <i32>::deserialize_depth(input, depth)?;
        let seen_range_ratio_permille = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { msg_id, view_id, time_in_view_ms, active_time_in_view_ms, height_to_viewport_ratio_permille, seen_range_ratio_permille })
    }
}
/// `inputAiComposeToneDefault` combinator.
#[derive(Clone, PartialEq)]
pub struct InputAiComposeToneDefaultConstructor {
    /// Field `tone`.
    pub tone: crate::ByteString,
}
impl std::fmt::Debug for InputAiComposeToneDefaultConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputAiComposeToneDefaultConstructor")
            .field("tone", &self.tone)
            .finish()
    }
}
impl InputAiComposeToneDefaultConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1fe9a9bf;
}
impl crate::Serialize for InputAiComposeToneDefaultConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.tone.serialize(out);
    }
}
impl crate::Deserialize for InputAiComposeToneDefaultConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let tone = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { tone })
    }
}
/// `inputAiComposeToneID` combinator.
#[derive(Clone, PartialEq)]
pub struct InputAiComposeToneIDConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputAiComposeToneIDConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputAiComposeToneIDConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
}
impl InputAiComposeToneIDConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x0773c080;
}
impl crate::Serialize for InputAiComposeToneIDConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.id.serialize(out);
        self.access_hash.serialize(out);
    }
}
impl crate::Deserialize for InputAiComposeToneIDConstructor {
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
/// `inputAiComposeToneSlug` combinator.
#[derive(Clone, PartialEq)]
pub struct InputAiComposeToneSlugConstructor {
    /// Field `slug`.
    pub slug: crate::ByteString,
}
impl std::fmt::Debug for InputAiComposeToneSlugConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputAiComposeToneSlugConstructor")
            .field("slug", &self.slug)
            .finish()
    }
}
impl InputAiComposeToneSlugConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x1fa01357;
}
impl crate::Serialize for InputAiComposeToneSlugConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.slug.serialize(out);
    }
}
impl crate::Deserialize for InputAiComposeToneSlugConstructor {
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
/// `aiComposeTone` combinator.
#[derive(Clone, PartialEq)]
pub struct AiComposeToneConstructor {
    /// Field `creator`.
    pub creator: bool,
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
    /// Field `slug`.
    pub slug: crate::ByteString,
    /// Field `title`.
    pub title: crate::ByteString,
    /// Field `emoji_id`.
    pub emoji_id: Option<i64>,
    /// Field `prompt`.
    pub prompt: Option<crate::ByteString>,
    /// Field `installs_count`.
    pub installs_count: Option<i32>,
    /// Field `author_id`.
    pub author_id: Option<i64>,
    /// Field `example_english`.
    pub example_english: Option<crate::generated::types::AiComposeToneExample>,
}
impl std::fmt::Debug for AiComposeToneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AiComposeToneConstructor")
            .field("creator", &self.creator)
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("slug", &self.slug)
            .field("title", &self.title)
            .field("emoji_id", &self.emoji_id)
            .field("prompt", &self.prompt)
            .field("installs_count", &self.installs_count)
            .field("author_id", &self.author_id)
            .field("example_english", &self.example_english)
            .finish()
    }
}
impl AiComposeToneConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xcff63ea9;
}
impl crate::Serialize for AiComposeToneConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        let flags_out: u32 = if self.creator { 1u32 << 0 } else { 0 } | if self.emoji_id.is_some() { 1u32 << 1 } else { 0 } | if self.prompt.is_some() { 1u32 << 4 } else { 0 } | if self.installs_count.is_some() { 1u32 << 2 } else { 0 } | if self.author_id.is_some() { 1u32 << 3 } else { 0 } | if self.example_english.is_some() { 1u32 << 5 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.slug.serialize(out);
        self.title.serialize(out);
        if let Some(v) = &self.emoji_id {
            v.serialize(out);
        }
        if let Some(v) = &self.prompt {
            v.serialize(out);
        }
        if let Some(v) = &self.installs_count {
            v.serialize(out);
        }
        if let Some(v) = &self.author_id {
            v.serialize(out);
        }
        if let Some(v) = &self.example_english {
            v.serialize(out);
        }
    }
}
impl crate::Deserialize for AiComposeToneConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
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
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let slug = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let emoji_id = if flags & (1u32 << 1) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let prompt = if flags & (1u32 << 4) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let installs_count = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let author_id = if flags & (1u32 << 3) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let example_english = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::AiComposeToneExample>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { creator, id, access_hash, slug, title, emoji_id, prompt, installs_count, author_id, example_english })
    }
}
/// `aiComposeToneDefault` combinator.
#[derive(Clone, PartialEq)]
pub struct AiComposeToneDefaultConstructor {
    /// Field `tone`.
    pub tone: crate::ByteString,
    /// Field `emoji_id`.
    pub emoji_id: i64,
    /// Field `title`.
    pub title: crate::ByteString,
}
impl std::fmt::Debug for AiComposeToneDefaultConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AiComposeToneDefaultConstructor")
            .field("tone", &self.tone)
            .field("emoji_id", &self.emoji_id)
            .field("title", &self.title)
            .finish()
    }
}
impl AiComposeToneDefaultConstructor {
    /// Combinator number.
    pub const ID: u32 = 0x9bad6414;
}
impl crate::Serialize for AiComposeToneDefaultConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.tone.serialize(out);
        self.emoji_id.serialize(out);
        self.title.serialize(out);
    }
}
impl crate::Deserialize for AiComposeToneDefaultConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let tone = <crate::ByteString>::deserialize_depth(input, depth)?;
        let emoji_id = <i64>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { tone, emoji_id, title })
    }
}
/// `aiComposeToneExample` combinator.
#[derive(Clone, PartialEq)]
pub struct AiComposeToneExampleConstructor {
    /// Field `from`.
    pub from: crate::generated::types::TextWithEntities,
    /// Field `to`.
    pub to: crate::generated::types::TextWithEntities,
}
impl std::fmt::Debug for AiComposeToneExampleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AiComposeToneExampleConstructor")
            .field("from", &self.from)
            .field("to", &self.to)
            .finish()
    }
}
impl AiComposeToneExampleConstructor {
    /// Combinator number.
    pub const ID: u32 = 0xf1d628ec;
}
impl crate::Serialize for AiComposeToneExampleConstructor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        out.extend_from_slice(&Self::ID.to_le_bytes());
        self.serialize_bare(out);
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        self.from.serialize(out);
        self.to.serialize(out);
    }
}
impl crate::Deserialize for AiComposeToneExampleConstructor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let id = crate::read_id(input)?;
        if id != Self::ID {
            return Err(crate::Error::UnknownConstructor(id));
        }
        Self::deserialize_bare(input, depth)
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let from = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        let to = <crate::generated::types::TextWithEntities>::deserialize_depth(input, depth)?;
        Ok(Self { from, to })
    }
}
/// `AccountDaysTTL` type.
#[derive(Clone, PartialEq)]
pub enum AccountDaysTTL {
    /// `accountDaysTTL`.
    AccountDaysTTL(Box<crate::generated::types::AccountDaysTTLConstructor>),
}
impl std::fmt::Debug for AccountDaysTTL {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AccountDaysTTL(v) => f.debug_tuple("AccountDaysTTL").field(v).finish(),
        }
    }
}
impl crate::Serialize for AccountDaysTTL {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AccountDaysTTL(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AccountDaysTTL(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AccountDaysTTL {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb8d0afdf => Ok(Self::AccountDaysTTL(Box::new(<crate::generated::types::AccountDaysTTLConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AccountDaysTTL(Box::new(<crate::generated::types::AccountDaysTTLConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `AiComposeTone` type.
#[derive(Clone, PartialEq)]
pub enum AiComposeTone {
    /// `aiComposeTone`.
    AiComposeTone(Box<crate::generated::types::AiComposeToneConstructor>),
    /// `aiComposeToneDefault`.
    AiComposeToneDefault(Box<crate::generated::types::AiComposeToneDefaultConstructor>),
}
impl std::fmt::Debug for AiComposeTone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AiComposeTone(v) => f.debug_tuple("AiComposeTone").field(v).finish(),
            Self::AiComposeToneDefault(v) => f.debug_tuple("AiComposeToneDefault").field(v).finish(),
        }
    }
}
impl crate::Serialize for AiComposeTone {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AiComposeTone(v) => v.serialize(out),
            Self::AiComposeToneDefault(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for AiComposeTone {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcff63ea9 => Ok(Self::AiComposeTone(Box::new(<crate::generated::types::AiComposeToneConstructor>::deserialize_depth(input, depth)?))),
            0x9bad6414 => Ok(Self::AiComposeToneDefault(Box::new(<crate::generated::types::AiComposeToneDefaultConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `AiComposeToneExample` type.
#[derive(Clone, PartialEq)]
pub enum AiComposeToneExample {
    /// `aiComposeToneExample`.
    AiComposeToneExample(Box<crate::generated::types::AiComposeToneExampleConstructor>),
}
impl std::fmt::Debug for AiComposeToneExample {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AiComposeToneExample(v) => f.debug_tuple("AiComposeToneExample").field(v).finish(),
        }
    }
}
impl crate::Serialize for AiComposeToneExample {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AiComposeToneExample(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AiComposeToneExample(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AiComposeToneExample {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xf1d628ec => Ok(Self::AiComposeToneExample(Box::new(<crate::generated::types::AiComposeToneExampleConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AiComposeToneExample(Box::new(<crate::generated::types::AiComposeToneExampleConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `AttachMenuBot` type.
#[derive(Clone, PartialEq)]
pub enum AttachMenuBot {
    /// `attachMenuBot`.
    AttachMenuBot(Box<crate::generated::types::AttachMenuBotConstructor>),
}
impl std::fmt::Debug for AttachMenuBot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AttachMenuBot(v) => f.debug_tuple("AttachMenuBot").field(v).finish(),
        }
    }
}
impl crate::Serialize for AttachMenuBot {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AttachMenuBot(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AttachMenuBot(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AttachMenuBot {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xd90d8dfe => Ok(Self::AttachMenuBot(Box::new(<crate::generated::types::AttachMenuBotConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AttachMenuBot(Box::new(<crate::generated::types::AttachMenuBotConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `AttachMenuBotIcon` type.
#[derive(Clone, PartialEq)]
pub enum AttachMenuBotIcon {
    /// `attachMenuBotIcon`.
    AttachMenuBotIcon(Box<crate::generated::types::AttachMenuBotIconConstructor>),
}
impl std::fmt::Debug for AttachMenuBotIcon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AttachMenuBotIcon(v) => f.debug_tuple("AttachMenuBotIcon").field(v).finish(),
        }
    }
}
impl crate::Serialize for AttachMenuBotIcon {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AttachMenuBotIcon(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AttachMenuBotIcon(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AttachMenuBotIcon {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb2a7386b => Ok(Self::AttachMenuBotIcon(Box::new(<crate::generated::types::AttachMenuBotIconConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AttachMenuBotIcon(Box::new(<crate::generated::types::AttachMenuBotIconConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `AttachMenuBotIconColor` type.
#[derive(Clone, PartialEq)]
pub enum AttachMenuBotIconColor {
    /// `attachMenuBotIconColor`.
    AttachMenuBotIconColor(Box<crate::generated::types::AttachMenuBotIconColorConstructor>),
}
impl std::fmt::Debug for AttachMenuBotIconColor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AttachMenuBotIconColor(v) => f.debug_tuple("AttachMenuBotIconColor").field(v).finish(),
        }
    }
}
impl crate::Serialize for AttachMenuBotIconColor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AttachMenuBotIconColor(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AttachMenuBotIconColor(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AttachMenuBotIconColor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4576f3f0 => Ok(Self::AttachMenuBotIconColor(Box::new(<crate::generated::types::AttachMenuBotIconColorConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AttachMenuBotIconColor(Box::new(<crate::generated::types::AttachMenuBotIconColorConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `AttachMenuBots` type.
#[derive(Clone, PartialEq)]
pub enum AttachMenuBots {
    /// `attachMenuBotsNotModified`.
    AttachMenuBotsNotModified(Box<crate::generated::types::AttachMenuBotsNotModifiedConstructor>),
    /// `attachMenuBots`.
    AttachMenuBots(Box<crate::generated::types::AttachMenuBotsConstructor>),
}
impl std::fmt::Debug for AttachMenuBots {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AttachMenuBotsNotModified(v) => f.debug_tuple("AttachMenuBotsNotModified").field(v).finish(),
            Self::AttachMenuBots(v) => f.debug_tuple("AttachMenuBots").field(v).finish(),
        }
    }
}
impl crate::Serialize for AttachMenuBots {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AttachMenuBotsNotModified(v) => v.serialize(out),
            Self::AttachMenuBots(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for AttachMenuBots {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xf1d88a5c => Ok(Self::AttachMenuBotsNotModified(Box::new(<crate::generated::types::AttachMenuBotsNotModifiedConstructor>::deserialize_depth(input, depth)?))),
            0x3c4301c0 => Ok(Self::AttachMenuBots(Box::new(<crate::generated::types::AttachMenuBotsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `AttachMenuBotsBot` type.
#[derive(Clone, PartialEq)]
pub enum AttachMenuBotsBot {
    /// `attachMenuBotsBot`.
    AttachMenuBotsBot(Box<crate::generated::types::AttachMenuBotsBotConstructor>),
}
impl std::fmt::Debug for AttachMenuBotsBot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AttachMenuBotsBot(v) => f.debug_tuple("AttachMenuBotsBot").field(v).finish(),
        }
    }
}
impl crate::Serialize for AttachMenuBotsBot {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AttachMenuBotsBot(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AttachMenuBotsBot(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AttachMenuBotsBot {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x93bf667f => Ok(Self::AttachMenuBotsBot(Box::new(<crate::generated::types::AttachMenuBotsBotConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AttachMenuBotsBot(Box::new(<crate::generated::types::AttachMenuBotsBotConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `AttachMenuPeerType` type.
#[derive(Clone, PartialEq)]
pub enum AttachMenuPeerType {
    /// `attachMenuPeerTypeSameBotPM`.
    AttachMenuPeerTypeSameBotPM(Box<crate::generated::types::AttachMenuPeerTypeSameBotPMConstructor>),
    /// `attachMenuPeerTypeBotPM`.
    AttachMenuPeerTypeBotPM(Box<crate::generated::types::AttachMenuPeerTypeBotPMConstructor>),
    /// `attachMenuPeerTypePM`.
    AttachMenuPeerTypePM(Box<crate::generated::types::AttachMenuPeerTypePMConstructor>),
    /// `attachMenuPeerTypeChat`.
    AttachMenuPeerTypeChat(Box<crate::generated::types::AttachMenuPeerTypeChatConstructor>),
    /// `attachMenuPeerTypeBroadcast`.
    AttachMenuPeerTypeBroadcast(Box<crate::generated::types::AttachMenuPeerTypeBroadcastConstructor>),
}
impl std::fmt::Debug for AttachMenuPeerType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AttachMenuPeerTypeSameBotPM(v) => f.debug_tuple("AttachMenuPeerTypeSameBotPM").field(v).finish(),
            Self::AttachMenuPeerTypeBotPM(v) => f.debug_tuple("AttachMenuPeerTypeBotPM").field(v).finish(),
            Self::AttachMenuPeerTypePM(v) => f.debug_tuple("AttachMenuPeerTypePM").field(v).finish(),
            Self::AttachMenuPeerTypeChat(v) => f.debug_tuple("AttachMenuPeerTypeChat").field(v).finish(),
            Self::AttachMenuPeerTypeBroadcast(v) => f.debug_tuple("AttachMenuPeerTypeBroadcast").field(v).finish(),
        }
    }
}
impl crate::Serialize for AttachMenuPeerType {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AttachMenuPeerTypeSameBotPM(v) => v.serialize(out),
            Self::AttachMenuPeerTypeBotPM(v) => v.serialize(out),
            Self::AttachMenuPeerTypePM(v) => v.serialize(out),
            Self::AttachMenuPeerTypeChat(v) => v.serialize(out),
            Self::AttachMenuPeerTypeBroadcast(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for AttachMenuPeerType {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x7d6be90e => Ok(Self::AttachMenuPeerTypeSameBotPM(Box::new(<crate::generated::types::AttachMenuPeerTypeSameBotPMConstructor>::deserialize_depth(input, depth)?))),
            0xc32bfa1a => Ok(Self::AttachMenuPeerTypeBotPM(Box::new(<crate::generated::types::AttachMenuPeerTypeBotPMConstructor>::deserialize_depth(input, depth)?))),
            0xf146d31f => Ok(Self::AttachMenuPeerTypePM(Box::new(<crate::generated::types::AttachMenuPeerTypePMConstructor>::deserialize_depth(input, depth)?))),
            0x0509113f => Ok(Self::AttachMenuPeerTypeChat(Box::new(<crate::generated::types::AttachMenuPeerTypeChatConstructor>::deserialize_depth(input, depth)?))),
            0x7bfbdefc => Ok(Self::AttachMenuPeerTypeBroadcast(Box::new(<crate::generated::types::AttachMenuPeerTypeBroadcastConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `AuctionBidLevel` type.
#[derive(Clone, PartialEq)]
pub enum AuctionBidLevel {
    /// `auctionBidLevel`.
    AuctionBidLevel(Box<crate::generated::types::AuctionBidLevelConstructor>),
}
impl std::fmt::Debug for AuctionBidLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AuctionBidLevel(v) => f.debug_tuple("AuctionBidLevel").field(v).finish(),
        }
    }
}
impl crate::Serialize for AuctionBidLevel {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AuctionBidLevel(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AuctionBidLevel(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AuctionBidLevel {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x310240cc => Ok(Self::AuctionBidLevel(Box::new(<crate::generated::types::AuctionBidLevelConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AuctionBidLevel(Box::new(<crate::generated::types::AuctionBidLevelConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Authorization` type.
#[derive(Clone, PartialEq)]
pub enum Authorization {
    /// `authorization`.
    Authorization(Box<crate::generated::types::AuthorizationConstructor>),
}
impl std::fmt::Debug for Authorization {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Authorization(v) => f.debug_tuple("Authorization").field(v).finish(),
        }
    }
}
impl crate::Serialize for Authorization {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Authorization(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Authorization(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Authorization {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xad01d61d => Ok(Self::Authorization(Box::new(<crate::generated::types::AuthorizationConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Authorization(Box::new(<crate::generated::types::AuthorizationConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `AutoDownloadSettings` type.
#[derive(Clone, PartialEq)]
pub enum AutoDownloadSettings {
    /// `autoDownloadSettings`.
    AutoDownloadSettings(Box<crate::generated::types::AutoDownloadSettingsConstructor>),
}
impl std::fmt::Debug for AutoDownloadSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AutoDownloadSettings(v) => f.debug_tuple("AutoDownloadSettings").field(v).finish(),
        }
    }
}
impl crate::Serialize for AutoDownloadSettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AutoDownloadSettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AutoDownloadSettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AutoDownloadSettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xbaa57628 => Ok(Self::AutoDownloadSettings(Box::new(<crate::generated::types::AutoDownloadSettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AutoDownloadSettings(Box::new(<crate::generated::types::AutoDownloadSettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `AutoSaveException` type.
#[derive(Clone, PartialEq)]
pub enum AutoSaveException {
    /// `autoSaveException`.
    AutoSaveException(Box<crate::generated::types::AutoSaveExceptionConstructor>),
}
impl std::fmt::Debug for AutoSaveException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AutoSaveException(v) => f.debug_tuple("AutoSaveException").field(v).finish(),
        }
    }
}
impl crate::Serialize for AutoSaveException {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AutoSaveException(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AutoSaveException(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AutoSaveException {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x81602d47 => Ok(Self::AutoSaveException(Box::new(<crate::generated::types::AutoSaveExceptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AutoSaveException(Box::new(<crate::generated::types::AutoSaveExceptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `AutoSaveSettings` type.
#[derive(Clone, PartialEq)]
pub enum AutoSaveSettings {
    /// `autoSaveSettings`.
    AutoSaveSettings(Box<crate::generated::types::AutoSaveSettingsConstructor>),
}
impl std::fmt::Debug for AutoSaveSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AutoSaveSettings(v) => f.debug_tuple("AutoSaveSettings").field(v).finish(),
        }
    }
}
impl crate::Serialize for AutoSaveSettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AutoSaveSettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AutoSaveSettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AutoSaveSettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc84834ce => Ok(Self::AutoSaveSettings(Box::new(<crate::generated::types::AutoSaveSettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AutoSaveSettings(Box::new(<crate::generated::types::AutoSaveSettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `AvailableEffect` type.
#[derive(Clone, PartialEq)]
pub enum AvailableEffect {
    /// `availableEffect`.
    AvailableEffect(Box<crate::generated::types::AvailableEffectConstructor>),
}
impl std::fmt::Debug for AvailableEffect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AvailableEffect(v) => f.debug_tuple("AvailableEffect").field(v).finish(),
        }
    }
}
impl crate::Serialize for AvailableEffect {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AvailableEffect(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AvailableEffect(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AvailableEffect {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x93c3e27e => Ok(Self::AvailableEffect(Box::new(<crate::generated::types::AvailableEffectConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AvailableEffect(Box::new(<crate::generated::types::AvailableEffectConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `AvailableReaction` type.
#[derive(Clone, PartialEq)]
pub enum AvailableReaction {
    /// `availableReaction`.
    AvailableReaction(Box<crate::generated::types::AvailableReactionConstructor>),
}
impl std::fmt::Debug for AvailableReaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AvailableReaction(v) => f.debug_tuple("AvailableReaction").field(v).finish(),
        }
    }
}
impl crate::Serialize for AvailableReaction {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::AvailableReaction(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::AvailableReaction(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for AvailableReaction {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc077ec01 => Ok(Self::AvailableReaction(Box::new(<crate::generated::types::AvailableReactionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::AvailableReaction(Box::new(<crate::generated::types::AvailableReactionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BankCardOpenUrl` type.
#[derive(Clone, PartialEq)]
pub enum BankCardOpenUrl {
    /// `bankCardOpenUrl`.
    BankCardOpenUrl(Box<crate::generated::types::BankCardOpenUrlConstructor>),
}
impl std::fmt::Debug for BankCardOpenUrl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BankCardOpenUrl(v) => f.debug_tuple("BankCardOpenUrl").field(v).finish(),
        }
    }
}
impl crate::Serialize for BankCardOpenUrl {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BankCardOpenUrl(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BankCardOpenUrl(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BankCardOpenUrl {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xf568028a => Ok(Self::BankCardOpenUrl(Box::new(<crate::generated::types::BankCardOpenUrlConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BankCardOpenUrl(Box::new(<crate::generated::types::BankCardOpenUrlConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BaseTheme` type.
#[derive(Clone, PartialEq)]
pub enum BaseTheme {
    /// `baseThemeClassic`.
    BaseThemeClassic(Box<crate::generated::types::BaseThemeClassicConstructor>),
    /// `baseThemeDay`.
    BaseThemeDay(Box<crate::generated::types::BaseThemeDayConstructor>),
    /// `baseThemeNight`.
    BaseThemeNight(Box<crate::generated::types::BaseThemeNightConstructor>),
    /// `baseThemeTinted`.
    BaseThemeTinted(Box<crate::generated::types::BaseThemeTintedConstructor>),
    /// `baseThemeArctic`.
    BaseThemeArctic(Box<crate::generated::types::BaseThemeArcticConstructor>),
}
impl std::fmt::Debug for BaseTheme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BaseThemeClassic(v) => f.debug_tuple("BaseThemeClassic").field(v).finish(),
            Self::BaseThemeDay(v) => f.debug_tuple("BaseThemeDay").field(v).finish(),
            Self::BaseThemeNight(v) => f.debug_tuple("BaseThemeNight").field(v).finish(),
            Self::BaseThemeTinted(v) => f.debug_tuple("BaseThemeTinted").field(v).finish(),
            Self::BaseThemeArctic(v) => f.debug_tuple("BaseThemeArctic").field(v).finish(),
        }
    }
}
impl crate::Serialize for BaseTheme {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BaseThemeClassic(v) => v.serialize(out),
            Self::BaseThemeDay(v) => v.serialize(out),
            Self::BaseThemeNight(v) => v.serialize(out),
            Self::BaseThemeTinted(v) => v.serialize(out),
            Self::BaseThemeArctic(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for BaseTheme {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc3a12462 => Ok(Self::BaseThemeClassic(Box::new(<crate::generated::types::BaseThemeClassicConstructor>::deserialize_depth(input, depth)?))),
            0xfbd81688 => Ok(Self::BaseThemeDay(Box::new(<crate::generated::types::BaseThemeDayConstructor>::deserialize_depth(input, depth)?))),
            0xb7b31ea8 => Ok(Self::BaseThemeNight(Box::new(<crate::generated::types::BaseThemeNightConstructor>::deserialize_depth(input, depth)?))),
            0x6d5f77ee => Ok(Self::BaseThemeTinted(Box::new(<crate::generated::types::BaseThemeTintedConstructor>::deserialize_depth(input, depth)?))),
            0x5b11125a => Ok(Self::BaseThemeArctic(Box::new(<crate::generated::types::BaseThemeArcticConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `Birthday` type.
#[derive(Clone, PartialEq)]
pub enum Birthday {
    /// `birthday`.
    Birthday(Box<crate::generated::types::BirthdayConstructor>),
}
impl std::fmt::Debug for Birthday {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Birthday(v) => f.debug_tuple("Birthday").field(v).finish(),
        }
    }
}
impl crate::Serialize for Birthday {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Birthday(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Birthday(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Birthday {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x6c8e1e06 => Ok(Self::Birthday(Box::new(<crate::generated::types::BirthdayConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Birthday(Box::new(<crate::generated::types::BirthdayConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Bool` type.
#[derive(Clone, PartialEq)]
pub enum Bool {
    /// `boolFalse`.
    BoolFalse(Box<crate::generated::types::BoolFalseConstructor>),
    /// `boolTrue`.
    BoolTrue(Box<crate::generated::types::BoolTrueConstructor>),
}
impl std::fmt::Debug for Bool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BoolFalse(v) => f.debug_tuple("BoolFalse").field(v).finish(),
            Self::BoolTrue(v) => f.debug_tuple("BoolTrue").field(v).finish(),
        }
    }
}
impl crate::Serialize for Bool {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BoolFalse(v) => v.serialize(out),
            Self::BoolTrue(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for Bool {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xbc799737 => Ok(Self::BoolFalse(Box::new(<crate::generated::types::BoolFalseConstructor>::deserialize_depth(input, depth)?))),
            0x997275b5 => Ok(Self::BoolTrue(Box::new(<crate::generated::types::BoolTrueConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `Boost` type.
#[derive(Clone, PartialEq)]
pub enum Boost {
    /// `boost`.
    Boost(Box<crate::generated::types::BoostConstructor>),
}
impl std::fmt::Debug for Boost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Boost(v) => f.debug_tuple("Boost").field(v).finish(),
        }
    }
}
impl crate::Serialize for Boost {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Boost(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Boost(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Boost {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4b3e14d6 => Ok(Self::Boost(Box::new(<crate::generated::types::BoostConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Boost(Box::new(<crate::generated::types::BoostConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BotApp` type.
#[derive(Clone, PartialEq)]
pub enum BotApp {
    /// `botAppNotModified`.
    BotAppNotModified(Box<crate::generated::types::BotAppNotModifiedConstructor>),
    /// `botApp`.
    BotApp(Box<crate::generated::types::BotAppConstructor>),
}
impl std::fmt::Debug for BotApp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotAppNotModified(v) => f.debug_tuple("BotAppNotModified").field(v).finish(),
            Self::BotApp(v) => f.debug_tuple("BotApp").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotApp {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotAppNotModified(v) => v.serialize(out),
            Self::BotApp(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for BotApp {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5da674b7 => Ok(Self::BotAppNotModified(Box::new(<crate::generated::types::BotAppNotModifiedConstructor>::deserialize_depth(input, depth)?))),
            0x95fcd1d6 => Ok(Self::BotApp(Box::new(<crate::generated::types::BotAppConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `BotAppSettings` type.
#[derive(Clone, PartialEq)]
pub enum BotAppSettings {
    /// `botAppSettings`.
    BotAppSettings(Box<crate::generated::types::BotAppSettingsConstructor>),
}
impl std::fmt::Debug for BotAppSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotAppSettings(v) => f.debug_tuple("BotAppSettings").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotAppSettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotAppSettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BotAppSettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BotAppSettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc99b1950 => Ok(Self::BotAppSettings(Box::new(<crate::generated::types::BotAppSettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BotAppSettings(Box::new(<crate::generated::types::BotAppSettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BotBusinessConnection` type.
#[derive(Clone, PartialEq)]
pub enum BotBusinessConnection {
    /// `botBusinessConnection`.
    BotBusinessConnection(Box<crate::generated::types::BotBusinessConnectionConstructor>),
}
impl std::fmt::Debug for BotBusinessConnection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotBusinessConnection(v) => f.debug_tuple("BotBusinessConnection").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotBusinessConnection {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotBusinessConnection(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BotBusinessConnection(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BotBusinessConnection {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x8f34b2f5 => Ok(Self::BotBusinessConnection(Box::new(<crate::generated::types::BotBusinessConnectionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BotBusinessConnection(Box::new(<crate::generated::types::BotBusinessConnectionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BotCommand` type.
#[derive(Clone, PartialEq)]
pub enum BotCommand {
    /// `botCommand`.
    BotCommand(Box<crate::generated::types::BotCommandConstructor>),
}
impl std::fmt::Debug for BotCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotCommand(v) => f.debug_tuple("BotCommand").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotCommand {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotCommand(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BotCommand(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BotCommand {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc27ac8c7 => Ok(Self::BotCommand(Box::new(<crate::generated::types::BotCommandConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BotCommand(Box::new(<crate::generated::types::BotCommandConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BotCommandScope` type.
#[derive(Clone, PartialEq)]
pub enum BotCommandScope {
    /// `botCommandScopeDefault`.
    BotCommandScopeDefault(Box<crate::generated::types::BotCommandScopeDefaultConstructor>),
    /// `botCommandScopeUsers`.
    BotCommandScopeUsers(Box<crate::generated::types::BotCommandScopeUsersConstructor>),
    /// `botCommandScopeChats`.
    BotCommandScopeChats(Box<crate::generated::types::BotCommandScopeChatsConstructor>),
    /// `botCommandScopeChatAdmins`.
    BotCommandScopeChatAdmins(Box<crate::generated::types::BotCommandScopeChatAdminsConstructor>),
    /// `botCommandScopePeer`.
    BotCommandScopePeer(Box<crate::generated::types::BotCommandScopePeerConstructor>),
    /// `botCommandScopePeerAdmins`.
    BotCommandScopePeerAdmins(Box<crate::generated::types::BotCommandScopePeerAdminsConstructor>),
    /// `botCommandScopePeerUser`.
    BotCommandScopePeerUser(Box<crate::generated::types::BotCommandScopePeerUserConstructor>),
}
impl std::fmt::Debug for BotCommandScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotCommandScopeDefault(v) => f.debug_tuple("BotCommandScopeDefault").field(v).finish(),
            Self::BotCommandScopeUsers(v) => f.debug_tuple("BotCommandScopeUsers").field(v).finish(),
            Self::BotCommandScopeChats(v) => f.debug_tuple("BotCommandScopeChats").field(v).finish(),
            Self::BotCommandScopeChatAdmins(v) => f.debug_tuple("BotCommandScopeChatAdmins").field(v).finish(),
            Self::BotCommandScopePeer(v) => f.debug_tuple("BotCommandScopePeer").field(v).finish(),
            Self::BotCommandScopePeerAdmins(v) => f.debug_tuple("BotCommandScopePeerAdmins").field(v).finish(),
            Self::BotCommandScopePeerUser(v) => f.debug_tuple("BotCommandScopePeerUser").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotCommandScope {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotCommandScopeDefault(v) => v.serialize(out),
            Self::BotCommandScopeUsers(v) => v.serialize(out),
            Self::BotCommandScopeChats(v) => v.serialize(out),
            Self::BotCommandScopeChatAdmins(v) => v.serialize(out),
            Self::BotCommandScopePeer(v) => v.serialize(out),
            Self::BotCommandScopePeerAdmins(v) => v.serialize(out),
            Self::BotCommandScopePeerUser(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for BotCommandScope {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x2f6cb2ab => Ok(Self::BotCommandScopeDefault(Box::new(<crate::generated::types::BotCommandScopeDefaultConstructor>::deserialize_depth(input, depth)?))),
            0x3c4f04d8 => Ok(Self::BotCommandScopeUsers(Box::new(<crate::generated::types::BotCommandScopeUsersConstructor>::deserialize_depth(input, depth)?))),
            0x6fe1a881 => Ok(Self::BotCommandScopeChats(Box::new(<crate::generated::types::BotCommandScopeChatsConstructor>::deserialize_depth(input, depth)?))),
            0xb9aa606a => Ok(Self::BotCommandScopeChatAdmins(Box::new(<crate::generated::types::BotCommandScopeChatAdminsConstructor>::deserialize_depth(input, depth)?))),
            0xdb9d897d => Ok(Self::BotCommandScopePeer(Box::new(<crate::generated::types::BotCommandScopePeerConstructor>::deserialize_depth(input, depth)?))),
            0x3fd863d1 => Ok(Self::BotCommandScopePeerAdmins(Box::new(<crate::generated::types::BotCommandScopePeerAdminsConstructor>::deserialize_depth(input, depth)?))),
            0x0a1321f3 => Ok(Self::BotCommandScopePeerUser(Box::new(<crate::generated::types::BotCommandScopePeerUserConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `BotInfo` type.
#[derive(Clone, PartialEq)]
pub enum BotInfo {
    /// `botInfo`.
    BotInfo(Box<crate::generated::types::BotInfoConstructor>),
}
impl std::fmt::Debug for BotInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotInfo(v) => f.debug_tuple("BotInfo").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotInfo {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotInfo(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BotInfo(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BotInfo {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4d8a0299 => Ok(Self::BotInfo(Box::new(<crate::generated::types::BotInfoConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BotInfo(Box::new(<crate::generated::types::BotInfoConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BotInlineMessage` type.
#[derive(Clone, PartialEq)]
pub enum BotInlineMessage {
    /// `botInlineMessageMediaAuto`.
    BotInlineMessageMediaAuto(Box<crate::generated::types::BotInlineMessageMediaAutoConstructor>),
    /// `botInlineMessageText`.
    BotInlineMessageText(Box<crate::generated::types::BotInlineMessageTextConstructor>),
    /// `botInlineMessageMediaGeo`.
    BotInlineMessageMediaGeo(Box<crate::generated::types::BotInlineMessageMediaGeoConstructor>),
    /// `botInlineMessageMediaVenue`.
    BotInlineMessageMediaVenue(Box<crate::generated::types::BotInlineMessageMediaVenueConstructor>),
    /// `botInlineMessageMediaContact`.
    BotInlineMessageMediaContact(Box<crate::generated::types::BotInlineMessageMediaContactConstructor>),
    /// `botInlineMessageMediaInvoice`.
    BotInlineMessageMediaInvoice(Box<crate::generated::types::BotInlineMessageMediaInvoiceConstructor>),
    /// `botInlineMessageMediaWebPage`.
    BotInlineMessageMediaWebPage(Box<crate::generated::types::BotInlineMessageMediaWebPageConstructor>),
}
impl std::fmt::Debug for BotInlineMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotInlineMessageMediaAuto(v) => f.debug_tuple("BotInlineMessageMediaAuto").field(v).finish(),
            Self::BotInlineMessageText(v) => f.debug_tuple("BotInlineMessageText").field(v).finish(),
            Self::BotInlineMessageMediaGeo(v) => f.debug_tuple("BotInlineMessageMediaGeo").field(v).finish(),
            Self::BotInlineMessageMediaVenue(v) => f.debug_tuple("BotInlineMessageMediaVenue").field(v).finish(),
            Self::BotInlineMessageMediaContact(v) => f.debug_tuple("BotInlineMessageMediaContact").field(v).finish(),
            Self::BotInlineMessageMediaInvoice(v) => f.debug_tuple("BotInlineMessageMediaInvoice").field(v).finish(),
            Self::BotInlineMessageMediaWebPage(v) => f.debug_tuple("BotInlineMessageMediaWebPage").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotInlineMessage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotInlineMessageMediaAuto(v) => v.serialize(out),
            Self::BotInlineMessageText(v) => v.serialize(out),
            Self::BotInlineMessageMediaGeo(v) => v.serialize(out),
            Self::BotInlineMessageMediaVenue(v) => v.serialize(out),
            Self::BotInlineMessageMediaContact(v) => v.serialize(out),
            Self::BotInlineMessageMediaInvoice(v) => v.serialize(out),
            Self::BotInlineMessageMediaWebPage(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for BotInlineMessage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x764cf810 => Ok(Self::BotInlineMessageMediaAuto(Box::new(<crate::generated::types::BotInlineMessageMediaAutoConstructor>::deserialize_depth(input, depth)?))),
            0x8c7f65e2 => Ok(Self::BotInlineMessageText(Box::new(<crate::generated::types::BotInlineMessageTextConstructor>::deserialize_depth(input, depth)?))),
            0x051846fd => Ok(Self::BotInlineMessageMediaGeo(Box::new(<crate::generated::types::BotInlineMessageMediaGeoConstructor>::deserialize_depth(input, depth)?))),
            0x8a86659c => Ok(Self::BotInlineMessageMediaVenue(Box::new(<crate::generated::types::BotInlineMessageMediaVenueConstructor>::deserialize_depth(input, depth)?))),
            0x18d1cdc2 => Ok(Self::BotInlineMessageMediaContact(Box::new(<crate::generated::types::BotInlineMessageMediaContactConstructor>::deserialize_depth(input, depth)?))),
            0x354a9b09 => Ok(Self::BotInlineMessageMediaInvoice(Box::new(<crate::generated::types::BotInlineMessageMediaInvoiceConstructor>::deserialize_depth(input, depth)?))),
            0x809ad9a6 => Ok(Self::BotInlineMessageMediaWebPage(Box::new(<crate::generated::types::BotInlineMessageMediaWebPageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `BotInlineResult` type.
#[derive(Clone, PartialEq)]
pub enum BotInlineResult {
    /// `botInlineResult`.
    BotInlineResult(Box<crate::generated::types::BotInlineResultConstructor>),
    /// `botInlineMediaResult`.
    BotInlineMediaResult(Box<crate::generated::types::BotInlineMediaResultConstructor>),
}
impl std::fmt::Debug for BotInlineResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotInlineResult(v) => f.debug_tuple("BotInlineResult").field(v).finish(),
            Self::BotInlineMediaResult(v) => f.debug_tuple("BotInlineMediaResult").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotInlineResult {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotInlineResult(v) => v.serialize(out),
            Self::BotInlineMediaResult(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for BotInlineResult {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x11965f3a => Ok(Self::BotInlineResult(Box::new(<crate::generated::types::BotInlineResultConstructor>::deserialize_depth(input, depth)?))),
            0x17db940b => Ok(Self::BotInlineMediaResult(Box::new(<crate::generated::types::BotInlineMediaResultConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `BotMenuButton` type.
#[derive(Clone, PartialEq)]
pub enum BotMenuButton {
    /// `botMenuButtonDefault`.
    BotMenuButtonDefault(Box<crate::generated::types::BotMenuButtonDefaultConstructor>),
    /// `botMenuButtonCommands`.
    BotMenuButtonCommands(Box<crate::generated::types::BotMenuButtonCommandsConstructor>),
    /// `botMenuButton`.
    BotMenuButton(Box<crate::generated::types::BotMenuButtonConstructor>),
}
impl std::fmt::Debug for BotMenuButton {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotMenuButtonDefault(v) => f.debug_tuple("BotMenuButtonDefault").field(v).finish(),
            Self::BotMenuButtonCommands(v) => f.debug_tuple("BotMenuButtonCommands").field(v).finish(),
            Self::BotMenuButton(v) => f.debug_tuple("BotMenuButton").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotMenuButton {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotMenuButtonDefault(v) => v.serialize(out),
            Self::BotMenuButtonCommands(v) => v.serialize(out),
            Self::BotMenuButton(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for BotMenuButton {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x7533a588 => Ok(Self::BotMenuButtonDefault(Box::new(<crate::generated::types::BotMenuButtonDefaultConstructor>::deserialize_depth(input, depth)?))),
            0x4258c205 => Ok(Self::BotMenuButtonCommands(Box::new(<crate::generated::types::BotMenuButtonCommandsConstructor>::deserialize_depth(input, depth)?))),
            0xc7b57ce6 => Ok(Self::BotMenuButton(Box::new(<crate::generated::types::BotMenuButtonConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `BotPreviewMedia` type.
#[derive(Clone, PartialEq)]
pub enum BotPreviewMedia {
    /// `botPreviewMedia`.
    BotPreviewMedia(Box<crate::generated::types::BotPreviewMediaConstructor>),
}
impl std::fmt::Debug for BotPreviewMedia {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotPreviewMedia(v) => f.debug_tuple("BotPreviewMedia").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotPreviewMedia {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotPreviewMedia(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BotPreviewMedia(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BotPreviewMedia {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x23e91ba3 => Ok(Self::BotPreviewMedia(Box::new(<crate::generated::types::BotPreviewMediaConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BotPreviewMedia(Box::new(<crate::generated::types::BotPreviewMediaConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BotVerification` type.
#[derive(Clone, PartialEq)]
pub enum BotVerification {
    /// `botVerification`.
    BotVerification(Box<crate::generated::types::BotVerificationConstructor>),
}
impl std::fmt::Debug for BotVerification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotVerification(v) => f.debug_tuple("BotVerification").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotVerification {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotVerification(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BotVerification(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BotVerification {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xf93cd45c => Ok(Self::BotVerification(Box::new(<crate::generated::types::BotVerificationConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BotVerification(Box::new(<crate::generated::types::BotVerificationConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BotVerifierSettings` type.
#[derive(Clone, PartialEq)]
pub enum BotVerifierSettings {
    /// `botVerifierSettings`.
    BotVerifierSettings(Box<crate::generated::types::BotVerifierSettingsConstructor>),
}
impl std::fmt::Debug for BotVerifierSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BotVerifierSettings(v) => f.debug_tuple("BotVerifierSettings").field(v).finish(),
        }
    }
}
impl crate::Serialize for BotVerifierSettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BotVerifierSettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BotVerifierSettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BotVerifierSettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb0cd6617 => Ok(Self::BotVerifierSettings(Box::new(<crate::generated::types::BotVerifierSettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BotVerifierSettings(Box::new(<crate::generated::types::BotVerifierSettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BusinessAwayMessage` type.
#[derive(Clone, PartialEq)]
pub enum BusinessAwayMessage {
    /// `businessAwayMessage`.
    BusinessAwayMessage(Box<crate::generated::types::BusinessAwayMessageConstructor>),
}
impl std::fmt::Debug for BusinessAwayMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BusinessAwayMessage(v) => f.debug_tuple("BusinessAwayMessage").field(v).finish(),
        }
    }
}
impl crate::Serialize for BusinessAwayMessage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BusinessAwayMessage(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BusinessAwayMessage(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BusinessAwayMessage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xef156a5c => Ok(Self::BusinessAwayMessage(Box::new(<crate::generated::types::BusinessAwayMessageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BusinessAwayMessage(Box::new(<crate::generated::types::BusinessAwayMessageConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BusinessAwayMessageSchedule` type.
#[derive(Clone, PartialEq)]
pub enum BusinessAwayMessageSchedule {
    /// `businessAwayMessageScheduleAlways`.
    BusinessAwayMessageScheduleAlways(Box<crate::generated::types::BusinessAwayMessageScheduleAlwaysConstructor>),
    /// `businessAwayMessageScheduleOutsideWorkHours`.
    BusinessAwayMessageScheduleOutsideWorkHours(Box<crate::generated::types::BusinessAwayMessageScheduleOutsideWorkHoursConstructor>),
    /// `businessAwayMessageScheduleCustom`.
    BusinessAwayMessageScheduleCustom(Box<crate::generated::types::BusinessAwayMessageScheduleCustomConstructor>),
}
impl std::fmt::Debug for BusinessAwayMessageSchedule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BusinessAwayMessageScheduleAlways(v) => f.debug_tuple("BusinessAwayMessageScheduleAlways").field(v).finish(),
            Self::BusinessAwayMessageScheduleOutsideWorkHours(v) => f.debug_tuple("BusinessAwayMessageScheduleOutsideWorkHours").field(v).finish(),
            Self::BusinessAwayMessageScheduleCustom(v) => f.debug_tuple("BusinessAwayMessageScheduleCustom").field(v).finish(),
        }
    }
}
impl crate::Serialize for BusinessAwayMessageSchedule {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BusinessAwayMessageScheduleAlways(v) => v.serialize(out),
            Self::BusinessAwayMessageScheduleOutsideWorkHours(v) => v.serialize(out),
            Self::BusinessAwayMessageScheduleCustom(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for BusinessAwayMessageSchedule {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc9b9e2b9 => Ok(Self::BusinessAwayMessageScheduleAlways(Box::new(<crate::generated::types::BusinessAwayMessageScheduleAlwaysConstructor>::deserialize_depth(input, depth)?))),
            0xc3f2f501 => Ok(Self::BusinessAwayMessageScheduleOutsideWorkHours(Box::new(<crate::generated::types::BusinessAwayMessageScheduleOutsideWorkHoursConstructor>::deserialize_depth(input, depth)?))),
            0xcc4d9ecc => Ok(Self::BusinessAwayMessageScheduleCustom(Box::new(<crate::generated::types::BusinessAwayMessageScheduleCustomConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `BusinessBotRecipients` type.
#[derive(Clone, PartialEq)]
pub enum BusinessBotRecipients {
    /// `businessBotRecipients`.
    BusinessBotRecipients(Box<crate::generated::types::BusinessBotRecipientsConstructor>),
}
impl std::fmt::Debug for BusinessBotRecipients {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BusinessBotRecipients(v) => f.debug_tuple("BusinessBotRecipients").field(v).finish(),
        }
    }
}
impl crate::Serialize for BusinessBotRecipients {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BusinessBotRecipients(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BusinessBotRecipients(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BusinessBotRecipients {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb88cf373 => Ok(Self::BusinessBotRecipients(Box::new(<crate::generated::types::BusinessBotRecipientsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BusinessBotRecipients(Box::new(<crate::generated::types::BusinessBotRecipientsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BusinessBotRights` type.
#[derive(Clone, PartialEq)]
pub enum BusinessBotRights {
    /// `businessBotRights`.
    BusinessBotRights(Box<crate::generated::types::BusinessBotRightsConstructor>),
}
impl std::fmt::Debug for BusinessBotRights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BusinessBotRights(v) => f.debug_tuple("BusinessBotRights").field(v).finish(),
        }
    }
}
impl crate::Serialize for BusinessBotRights {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BusinessBotRights(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BusinessBotRights(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BusinessBotRights {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xa0624cf7 => Ok(Self::BusinessBotRights(Box::new(<crate::generated::types::BusinessBotRightsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BusinessBotRights(Box::new(<crate::generated::types::BusinessBotRightsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BusinessChatLink` type.
#[derive(Clone, PartialEq)]
pub enum BusinessChatLink {
    /// `businessChatLink`.
    BusinessChatLink(Box<crate::generated::types::BusinessChatLinkConstructor>),
}
impl std::fmt::Debug for BusinessChatLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BusinessChatLink(v) => f.debug_tuple("BusinessChatLink").field(v).finish(),
        }
    }
}
impl crate::Serialize for BusinessChatLink {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BusinessChatLink(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BusinessChatLink(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BusinessChatLink {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb4ae666f => Ok(Self::BusinessChatLink(Box::new(<crate::generated::types::BusinessChatLinkConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BusinessChatLink(Box::new(<crate::generated::types::BusinessChatLinkConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BusinessGreetingMessage` type.
#[derive(Clone, PartialEq)]
pub enum BusinessGreetingMessage {
    /// `businessGreetingMessage`.
    BusinessGreetingMessage(Box<crate::generated::types::BusinessGreetingMessageConstructor>),
}
impl std::fmt::Debug for BusinessGreetingMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BusinessGreetingMessage(v) => f.debug_tuple("BusinessGreetingMessage").field(v).finish(),
        }
    }
}
impl crate::Serialize for BusinessGreetingMessage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BusinessGreetingMessage(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BusinessGreetingMessage(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BusinessGreetingMessage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe519abab => Ok(Self::BusinessGreetingMessage(Box::new(<crate::generated::types::BusinessGreetingMessageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BusinessGreetingMessage(Box::new(<crate::generated::types::BusinessGreetingMessageConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BusinessIntro` type.
#[derive(Clone, PartialEq)]
pub enum BusinessIntro {
    /// `businessIntro`.
    BusinessIntro(Box<crate::generated::types::BusinessIntroConstructor>),
}
impl std::fmt::Debug for BusinessIntro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BusinessIntro(v) => f.debug_tuple("BusinessIntro").field(v).finish(),
        }
    }
}
impl crate::Serialize for BusinessIntro {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BusinessIntro(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BusinessIntro(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BusinessIntro {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5a0a066d => Ok(Self::BusinessIntro(Box::new(<crate::generated::types::BusinessIntroConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BusinessIntro(Box::new(<crate::generated::types::BusinessIntroConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BusinessLocation` type.
#[derive(Clone, PartialEq)]
pub enum BusinessLocation {
    /// `businessLocation`.
    BusinessLocation(Box<crate::generated::types::BusinessLocationConstructor>),
}
impl std::fmt::Debug for BusinessLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BusinessLocation(v) => f.debug_tuple("BusinessLocation").field(v).finish(),
        }
    }
}
impl crate::Serialize for BusinessLocation {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BusinessLocation(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BusinessLocation(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BusinessLocation {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xac5c1af7 => Ok(Self::BusinessLocation(Box::new(<crate::generated::types::BusinessLocationConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BusinessLocation(Box::new(<crate::generated::types::BusinessLocationConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BusinessRecipients` type.
#[derive(Clone, PartialEq)]
pub enum BusinessRecipients {
    /// `businessRecipients`.
    BusinessRecipients(Box<crate::generated::types::BusinessRecipientsConstructor>),
}
impl std::fmt::Debug for BusinessRecipients {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BusinessRecipients(v) => f.debug_tuple("BusinessRecipients").field(v).finish(),
        }
    }
}
impl crate::Serialize for BusinessRecipients {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BusinessRecipients(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BusinessRecipients(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BusinessRecipients {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x21108ff7 => Ok(Self::BusinessRecipients(Box::new(<crate::generated::types::BusinessRecipientsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BusinessRecipients(Box::new(<crate::generated::types::BusinessRecipientsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BusinessWeeklyOpen` type.
#[derive(Clone, PartialEq)]
pub enum BusinessWeeklyOpen {
    /// `businessWeeklyOpen`.
    BusinessWeeklyOpen(Box<crate::generated::types::BusinessWeeklyOpenConstructor>),
}
impl std::fmt::Debug for BusinessWeeklyOpen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BusinessWeeklyOpen(v) => f.debug_tuple("BusinessWeeklyOpen").field(v).finish(),
        }
    }
}
impl crate::Serialize for BusinessWeeklyOpen {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BusinessWeeklyOpen(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BusinessWeeklyOpen(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BusinessWeeklyOpen {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x120b1ab9 => Ok(Self::BusinessWeeklyOpen(Box::new(<crate::generated::types::BusinessWeeklyOpenConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BusinessWeeklyOpen(Box::new(<crate::generated::types::BusinessWeeklyOpenConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `BusinessWorkHours` type.
#[derive(Clone, PartialEq)]
pub enum BusinessWorkHours {
    /// `businessWorkHours`.
    BusinessWorkHours(Box<crate::generated::types::BusinessWorkHoursConstructor>),
}
impl std::fmt::Debug for BusinessWorkHours {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BusinessWorkHours(v) => f.debug_tuple("BusinessWorkHours").field(v).finish(),
        }
    }
}
impl crate::Serialize for BusinessWorkHours {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::BusinessWorkHours(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::BusinessWorkHours(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for BusinessWorkHours {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x8c92b098 => Ok(Self::BusinessWorkHours(Box::new(<crate::generated::types::BusinessWorkHoursConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::BusinessWorkHours(Box::new(<crate::generated::types::BusinessWorkHoursConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `CdnConfig` type.
#[derive(Clone, PartialEq)]
pub enum CdnConfig {
    /// `cdnConfig`.
    CdnConfig(Box<crate::generated::types::CdnConfigConstructor>),
}
impl std::fmt::Debug for CdnConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CdnConfig(v) => f.debug_tuple("CdnConfig").field(v).finish(),
        }
    }
}
impl crate::Serialize for CdnConfig {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::CdnConfig(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::CdnConfig(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for CdnConfig {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5725e40a => Ok(Self::CdnConfig(Box::new(<crate::generated::types::CdnConfigConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::CdnConfig(Box::new(<crate::generated::types::CdnConfigConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `CdnPublicKey` type.
#[derive(Clone, PartialEq)]
pub enum CdnPublicKey {
    /// `cdnPublicKey`.
    CdnPublicKey(Box<crate::generated::types::CdnPublicKeyConstructor>),
}
impl std::fmt::Debug for CdnPublicKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CdnPublicKey(v) => f.debug_tuple("CdnPublicKey").field(v).finish(),
        }
    }
}
impl crate::Serialize for CdnPublicKey {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::CdnPublicKey(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::CdnPublicKey(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for CdnPublicKey {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc982eaba => Ok(Self::CdnPublicKey(Box::new(<crate::generated::types::CdnPublicKeyConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::CdnPublicKey(Box::new(<crate::generated::types::CdnPublicKeyConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ChannelAdminLogEvent` type.
#[derive(Clone, PartialEq)]
pub enum ChannelAdminLogEvent {
    /// `channelAdminLogEvent`.
    ChannelAdminLogEvent(Box<crate::generated::types::ChannelAdminLogEventConstructor>),
}
impl std::fmt::Debug for ChannelAdminLogEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChannelAdminLogEvent(v) => f.debug_tuple("ChannelAdminLogEvent").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChannelAdminLogEvent {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChannelAdminLogEvent(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ChannelAdminLogEvent(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ChannelAdminLogEvent {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1fad68cd => Ok(Self::ChannelAdminLogEvent(Box::new(<crate::generated::types::ChannelAdminLogEventConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ChannelAdminLogEvent(Box::new(<crate::generated::types::ChannelAdminLogEventConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ChannelAdminLogEventAction` type.
#[derive(Clone, PartialEq)]
pub enum ChannelAdminLogEventAction {
    /// `channelAdminLogEventActionChangeTitle`.
    ChannelAdminLogEventActionChangeTitle(Box<crate::generated::types::ChannelAdminLogEventActionChangeTitleConstructor>),
    /// `channelAdminLogEventActionChangeAbout`.
    ChannelAdminLogEventActionChangeAbout(Box<crate::generated::types::ChannelAdminLogEventActionChangeAboutConstructor>),
    /// `channelAdminLogEventActionChangeUsername`.
    ChannelAdminLogEventActionChangeUsername(Box<crate::generated::types::ChannelAdminLogEventActionChangeUsernameConstructor>),
    /// `channelAdminLogEventActionChangePhoto`.
    ChannelAdminLogEventActionChangePhoto(Box<crate::generated::types::ChannelAdminLogEventActionChangePhotoConstructor>),
    /// `channelAdminLogEventActionToggleInvites`.
    ChannelAdminLogEventActionToggleInvites(Box<crate::generated::types::ChannelAdminLogEventActionToggleInvitesConstructor>),
    /// `channelAdminLogEventActionToggleSignatures`.
    ChannelAdminLogEventActionToggleSignatures(Box<crate::generated::types::ChannelAdminLogEventActionToggleSignaturesConstructor>),
    /// `channelAdminLogEventActionUpdatePinned`.
    ChannelAdminLogEventActionUpdatePinned(Box<crate::generated::types::ChannelAdminLogEventActionUpdatePinnedConstructor>),
    /// `channelAdminLogEventActionEditMessage`.
    ChannelAdminLogEventActionEditMessage(Box<crate::generated::types::ChannelAdminLogEventActionEditMessageConstructor>),
    /// `channelAdminLogEventActionDeleteMessage`.
    ChannelAdminLogEventActionDeleteMessage(Box<crate::generated::types::ChannelAdminLogEventActionDeleteMessageConstructor>),
    /// `channelAdminLogEventActionParticipantJoin`.
    ChannelAdminLogEventActionParticipantJoin(Box<crate::generated::types::ChannelAdminLogEventActionParticipantJoinConstructor>),
    /// `channelAdminLogEventActionParticipantLeave`.
    ChannelAdminLogEventActionParticipantLeave(Box<crate::generated::types::ChannelAdminLogEventActionParticipantLeaveConstructor>),
    /// `channelAdminLogEventActionParticipantInvite`.
    ChannelAdminLogEventActionParticipantInvite(Box<crate::generated::types::ChannelAdminLogEventActionParticipantInviteConstructor>),
    /// `channelAdminLogEventActionParticipantToggleBan`.
    ChannelAdminLogEventActionParticipantToggleBan(Box<crate::generated::types::ChannelAdminLogEventActionParticipantToggleBanConstructor>),
    /// `channelAdminLogEventActionParticipantToggleAdmin`.
    ChannelAdminLogEventActionParticipantToggleAdmin(Box<crate::generated::types::ChannelAdminLogEventActionParticipantToggleAdminConstructor>),
    /// `channelAdminLogEventActionChangeStickerSet`.
    ChannelAdminLogEventActionChangeStickerSet(Box<crate::generated::types::ChannelAdminLogEventActionChangeStickerSetConstructor>),
    /// `channelAdminLogEventActionTogglePreHistoryHidden`.
    ChannelAdminLogEventActionTogglePreHistoryHidden(Box<crate::generated::types::ChannelAdminLogEventActionTogglePreHistoryHiddenConstructor>),
    /// `channelAdminLogEventActionDefaultBannedRights`.
    ChannelAdminLogEventActionDefaultBannedRights(Box<crate::generated::types::ChannelAdminLogEventActionDefaultBannedRightsConstructor>),
    /// `channelAdminLogEventActionStopPoll`.
    ChannelAdminLogEventActionStopPoll(Box<crate::generated::types::ChannelAdminLogEventActionStopPollConstructor>),
    /// `channelAdminLogEventActionChangeLinkedChat`.
    ChannelAdminLogEventActionChangeLinkedChat(Box<crate::generated::types::ChannelAdminLogEventActionChangeLinkedChatConstructor>),
    /// `channelAdminLogEventActionChangeLocation`.
    ChannelAdminLogEventActionChangeLocation(Box<crate::generated::types::ChannelAdminLogEventActionChangeLocationConstructor>),
    /// `channelAdminLogEventActionToggleSlowMode`.
    ChannelAdminLogEventActionToggleSlowMode(Box<crate::generated::types::ChannelAdminLogEventActionToggleSlowModeConstructor>),
    /// `channelAdminLogEventActionStartGroupCall`.
    ChannelAdminLogEventActionStartGroupCall(Box<crate::generated::types::ChannelAdminLogEventActionStartGroupCallConstructor>),
    /// `channelAdminLogEventActionDiscardGroupCall`.
    ChannelAdminLogEventActionDiscardGroupCall(Box<crate::generated::types::ChannelAdminLogEventActionDiscardGroupCallConstructor>),
    /// `channelAdminLogEventActionParticipantMute`.
    ChannelAdminLogEventActionParticipantMute(Box<crate::generated::types::ChannelAdminLogEventActionParticipantMuteConstructor>),
    /// `channelAdminLogEventActionParticipantUnmute`.
    ChannelAdminLogEventActionParticipantUnmute(Box<crate::generated::types::ChannelAdminLogEventActionParticipantUnmuteConstructor>),
    /// `channelAdminLogEventActionToggleGroupCallSetting`.
    ChannelAdminLogEventActionToggleGroupCallSetting(Box<crate::generated::types::ChannelAdminLogEventActionToggleGroupCallSettingConstructor>),
    /// `channelAdminLogEventActionParticipantJoinByInvite`.
    ChannelAdminLogEventActionParticipantJoinByInvite(Box<crate::generated::types::ChannelAdminLogEventActionParticipantJoinByInviteConstructor>),
    /// `channelAdminLogEventActionExportedInviteDelete`.
    ChannelAdminLogEventActionExportedInviteDelete(Box<crate::generated::types::ChannelAdminLogEventActionExportedInviteDeleteConstructor>),
    /// `channelAdminLogEventActionExportedInviteRevoke`.
    ChannelAdminLogEventActionExportedInviteRevoke(Box<crate::generated::types::ChannelAdminLogEventActionExportedInviteRevokeConstructor>),
    /// `channelAdminLogEventActionExportedInviteEdit`.
    ChannelAdminLogEventActionExportedInviteEdit(Box<crate::generated::types::ChannelAdminLogEventActionExportedInviteEditConstructor>),
    /// `channelAdminLogEventActionParticipantVolume`.
    ChannelAdminLogEventActionParticipantVolume(Box<crate::generated::types::ChannelAdminLogEventActionParticipantVolumeConstructor>),
    /// `channelAdminLogEventActionChangeHistoryTTL`.
    ChannelAdminLogEventActionChangeHistoryTTL(Box<crate::generated::types::ChannelAdminLogEventActionChangeHistoryTTLConstructor>),
    /// `channelAdminLogEventActionParticipantJoinByRequest`.
    ChannelAdminLogEventActionParticipantJoinByRequest(Box<crate::generated::types::ChannelAdminLogEventActionParticipantJoinByRequestConstructor>),
    /// `channelAdminLogEventActionToggleNoForwards`.
    ChannelAdminLogEventActionToggleNoForwards(Box<crate::generated::types::ChannelAdminLogEventActionToggleNoForwardsConstructor>),
    /// `channelAdminLogEventActionSendMessage`.
    ChannelAdminLogEventActionSendMessage(Box<crate::generated::types::ChannelAdminLogEventActionSendMessageConstructor>),
    /// `channelAdminLogEventActionChangeAvailableReactions`.
    ChannelAdminLogEventActionChangeAvailableReactions(Box<crate::generated::types::ChannelAdminLogEventActionChangeAvailableReactionsConstructor>),
    /// `channelAdminLogEventActionChangeUsernames`.
    ChannelAdminLogEventActionChangeUsernames(Box<crate::generated::types::ChannelAdminLogEventActionChangeUsernamesConstructor>),
    /// `channelAdminLogEventActionToggleForum`.
    ChannelAdminLogEventActionToggleForum(Box<crate::generated::types::ChannelAdminLogEventActionToggleForumConstructor>),
    /// `channelAdminLogEventActionCreateTopic`.
    ChannelAdminLogEventActionCreateTopic(Box<crate::generated::types::ChannelAdminLogEventActionCreateTopicConstructor>),
    /// `channelAdminLogEventActionEditTopic`.
    ChannelAdminLogEventActionEditTopic(Box<crate::generated::types::ChannelAdminLogEventActionEditTopicConstructor>),
    /// `channelAdminLogEventActionDeleteTopic`.
    ChannelAdminLogEventActionDeleteTopic(Box<crate::generated::types::ChannelAdminLogEventActionDeleteTopicConstructor>),
    /// `channelAdminLogEventActionPinTopic`.
    ChannelAdminLogEventActionPinTopic(Box<crate::generated::types::ChannelAdminLogEventActionPinTopicConstructor>),
    /// `channelAdminLogEventActionToggleAntiSpam`.
    ChannelAdminLogEventActionToggleAntiSpam(Box<crate::generated::types::ChannelAdminLogEventActionToggleAntiSpamConstructor>),
    /// `channelAdminLogEventActionChangePeerColor`.
    ChannelAdminLogEventActionChangePeerColor(Box<crate::generated::types::ChannelAdminLogEventActionChangePeerColorConstructor>),
    /// `channelAdminLogEventActionChangeProfilePeerColor`.
    ChannelAdminLogEventActionChangeProfilePeerColor(Box<crate::generated::types::ChannelAdminLogEventActionChangeProfilePeerColorConstructor>),
    /// `channelAdminLogEventActionChangeWallpaper`.
    ChannelAdminLogEventActionChangeWallpaper(Box<crate::generated::types::ChannelAdminLogEventActionChangeWallpaperConstructor>),
    /// `channelAdminLogEventActionChangeEmojiStatus`.
    ChannelAdminLogEventActionChangeEmojiStatus(Box<crate::generated::types::ChannelAdminLogEventActionChangeEmojiStatusConstructor>),
    /// `channelAdminLogEventActionChangeEmojiStickerSet`.
    ChannelAdminLogEventActionChangeEmojiStickerSet(Box<crate::generated::types::ChannelAdminLogEventActionChangeEmojiStickerSetConstructor>),
    /// `channelAdminLogEventActionToggleSignatureProfiles`.
    ChannelAdminLogEventActionToggleSignatureProfiles(Box<crate::generated::types::ChannelAdminLogEventActionToggleSignatureProfilesConstructor>),
    /// `channelAdminLogEventActionParticipantSubExtend`.
    ChannelAdminLogEventActionParticipantSubExtend(Box<crate::generated::types::ChannelAdminLogEventActionParticipantSubExtendConstructor>),
    /// `channelAdminLogEventActionToggleAutotranslation`.
    ChannelAdminLogEventActionToggleAutotranslation(Box<crate::generated::types::ChannelAdminLogEventActionToggleAutotranslationConstructor>),
    /// `channelAdminLogEventActionParticipantEditRank`.
    ChannelAdminLogEventActionParticipantEditRank(Box<crate::generated::types::ChannelAdminLogEventActionParticipantEditRankConstructor>),
}
impl std::fmt::Debug for ChannelAdminLogEventAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChannelAdminLogEventActionChangeTitle(v) => f.debug_tuple("ChannelAdminLogEventActionChangeTitle").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeAbout(v) => f.debug_tuple("ChannelAdminLogEventActionChangeAbout").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeUsername(v) => f.debug_tuple("ChannelAdminLogEventActionChangeUsername").field(v).finish(),
            Self::ChannelAdminLogEventActionChangePhoto(v) => f.debug_tuple("ChannelAdminLogEventActionChangePhoto").field(v).finish(),
            Self::ChannelAdminLogEventActionToggleInvites(v) => f.debug_tuple("ChannelAdminLogEventActionToggleInvites").field(v).finish(),
            Self::ChannelAdminLogEventActionToggleSignatures(v) => f.debug_tuple("ChannelAdminLogEventActionToggleSignatures").field(v).finish(),
            Self::ChannelAdminLogEventActionUpdatePinned(v) => f.debug_tuple("ChannelAdminLogEventActionUpdatePinned").field(v).finish(),
            Self::ChannelAdminLogEventActionEditMessage(v) => f.debug_tuple("ChannelAdminLogEventActionEditMessage").field(v).finish(),
            Self::ChannelAdminLogEventActionDeleteMessage(v) => f.debug_tuple("ChannelAdminLogEventActionDeleteMessage").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantJoin(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantJoin").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantLeave(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantLeave").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantInvite(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantInvite").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantToggleBan(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantToggleBan").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantToggleAdmin(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantToggleAdmin").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeStickerSet(v) => f.debug_tuple("ChannelAdminLogEventActionChangeStickerSet").field(v).finish(),
            Self::ChannelAdminLogEventActionTogglePreHistoryHidden(v) => f.debug_tuple("ChannelAdminLogEventActionTogglePreHistoryHidden").field(v).finish(),
            Self::ChannelAdminLogEventActionDefaultBannedRights(v) => f.debug_tuple("ChannelAdminLogEventActionDefaultBannedRights").field(v).finish(),
            Self::ChannelAdminLogEventActionStopPoll(v) => f.debug_tuple("ChannelAdminLogEventActionStopPoll").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeLinkedChat(v) => f.debug_tuple("ChannelAdminLogEventActionChangeLinkedChat").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeLocation(v) => f.debug_tuple("ChannelAdminLogEventActionChangeLocation").field(v).finish(),
            Self::ChannelAdminLogEventActionToggleSlowMode(v) => f.debug_tuple("ChannelAdminLogEventActionToggleSlowMode").field(v).finish(),
            Self::ChannelAdminLogEventActionStartGroupCall(v) => f.debug_tuple("ChannelAdminLogEventActionStartGroupCall").field(v).finish(),
            Self::ChannelAdminLogEventActionDiscardGroupCall(v) => f.debug_tuple("ChannelAdminLogEventActionDiscardGroupCall").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantMute(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantMute").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantUnmute(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantUnmute").field(v).finish(),
            Self::ChannelAdminLogEventActionToggleGroupCallSetting(v) => f.debug_tuple("ChannelAdminLogEventActionToggleGroupCallSetting").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantJoinByInvite(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantJoinByInvite").field(v).finish(),
            Self::ChannelAdminLogEventActionExportedInviteDelete(v) => f.debug_tuple("ChannelAdminLogEventActionExportedInviteDelete").field(v).finish(),
            Self::ChannelAdminLogEventActionExportedInviteRevoke(v) => f.debug_tuple("ChannelAdminLogEventActionExportedInviteRevoke").field(v).finish(),
            Self::ChannelAdminLogEventActionExportedInviteEdit(v) => f.debug_tuple("ChannelAdminLogEventActionExportedInviteEdit").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantVolume(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantVolume").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeHistoryTTL(v) => f.debug_tuple("ChannelAdminLogEventActionChangeHistoryTTL").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantJoinByRequest(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantJoinByRequest").field(v).finish(),
            Self::ChannelAdminLogEventActionToggleNoForwards(v) => f.debug_tuple("ChannelAdminLogEventActionToggleNoForwards").field(v).finish(),
            Self::ChannelAdminLogEventActionSendMessage(v) => f.debug_tuple("ChannelAdminLogEventActionSendMessage").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeAvailableReactions(v) => f.debug_tuple("ChannelAdminLogEventActionChangeAvailableReactions").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeUsernames(v) => f.debug_tuple("ChannelAdminLogEventActionChangeUsernames").field(v).finish(),
            Self::ChannelAdminLogEventActionToggleForum(v) => f.debug_tuple("ChannelAdminLogEventActionToggleForum").field(v).finish(),
            Self::ChannelAdminLogEventActionCreateTopic(v) => f.debug_tuple("ChannelAdminLogEventActionCreateTopic").field(v).finish(),
            Self::ChannelAdminLogEventActionEditTopic(v) => f.debug_tuple("ChannelAdminLogEventActionEditTopic").field(v).finish(),
            Self::ChannelAdminLogEventActionDeleteTopic(v) => f.debug_tuple("ChannelAdminLogEventActionDeleteTopic").field(v).finish(),
            Self::ChannelAdminLogEventActionPinTopic(v) => f.debug_tuple("ChannelAdminLogEventActionPinTopic").field(v).finish(),
            Self::ChannelAdminLogEventActionToggleAntiSpam(v) => f.debug_tuple("ChannelAdminLogEventActionToggleAntiSpam").field(v).finish(),
            Self::ChannelAdminLogEventActionChangePeerColor(v) => f.debug_tuple("ChannelAdminLogEventActionChangePeerColor").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeProfilePeerColor(v) => f.debug_tuple("ChannelAdminLogEventActionChangeProfilePeerColor").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeWallpaper(v) => f.debug_tuple("ChannelAdminLogEventActionChangeWallpaper").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeEmojiStatus(v) => f.debug_tuple("ChannelAdminLogEventActionChangeEmojiStatus").field(v).finish(),
            Self::ChannelAdminLogEventActionChangeEmojiStickerSet(v) => f.debug_tuple("ChannelAdminLogEventActionChangeEmojiStickerSet").field(v).finish(),
            Self::ChannelAdminLogEventActionToggleSignatureProfiles(v) => f.debug_tuple("ChannelAdminLogEventActionToggleSignatureProfiles").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantSubExtend(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantSubExtend").field(v).finish(),
            Self::ChannelAdminLogEventActionToggleAutotranslation(v) => f.debug_tuple("ChannelAdminLogEventActionToggleAutotranslation").field(v).finish(),
            Self::ChannelAdminLogEventActionParticipantEditRank(v) => f.debug_tuple("ChannelAdminLogEventActionParticipantEditRank").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChannelAdminLogEventAction {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChannelAdminLogEventActionChangeTitle(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeAbout(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeUsername(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangePhoto(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionToggleInvites(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionToggleSignatures(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionUpdatePinned(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionEditMessage(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionDeleteMessage(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantJoin(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantLeave(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantInvite(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantToggleBan(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantToggleAdmin(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeStickerSet(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionTogglePreHistoryHidden(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionDefaultBannedRights(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionStopPoll(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeLinkedChat(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeLocation(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionToggleSlowMode(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionStartGroupCall(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionDiscardGroupCall(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantMute(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantUnmute(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionToggleGroupCallSetting(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantJoinByInvite(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionExportedInviteDelete(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionExportedInviteRevoke(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionExportedInviteEdit(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantVolume(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeHistoryTTL(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantJoinByRequest(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionToggleNoForwards(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionSendMessage(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeAvailableReactions(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeUsernames(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionToggleForum(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionCreateTopic(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionEditTopic(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionDeleteTopic(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionPinTopic(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionToggleAntiSpam(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangePeerColor(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeProfilePeerColor(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeWallpaper(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeEmojiStatus(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionChangeEmojiStickerSet(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionToggleSignatureProfiles(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantSubExtend(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionToggleAutotranslation(v) => v.serialize(out),
            Self::ChannelAdminLogEventActionParticipantEditRank(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChannelAdminLogEventAction {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe6dfb825 => Ok(Self::ChannelAdminLogEventActionChangeTitle(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeTitleConstructor>::deserialize_depth(input, depth)?))),
            0x55188a2e => Ok(Self::ChannelAdminLogEventActionChangeAbout(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeAboutConstructor>::deserialize_depth(input, depth)?))),
            0x6a4afc38 => Ok(Self::ChannelAdminLogEventActionChangeUsername(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeUsernameConstructor>::deserialize_depth(input, depth)?))),
            0x434bd2af => Ok(Self::ChannelAdminLogEventActionChangePhoto(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangePhotoConstructor>::deserialize_depth(input, depth)?))),
            0x1b7907ae => Ok(Self::ChannelAdminLogEventActionToggleInvites(Box::new(<crate::generated::types::ChannelAdminLogEventActionToggleInvitesConstructor>::deserialize_depth(input, depth)?))),
            0x26ae0971 => Ok(Self::ChannelAdminLogEventActionToggleSignatures(Box::new(<crate::generated::types::ChannelAdminLogEventActionToggleSignaturesConstructor>::deserialize_depth(input, depth)?))),
            0xe9e82c18 => Ok(Self::ChannelAdminLogEventActionUpdatePinned(Box::new(<crate::generated::types::ChannelAdminLogEventActionUpdatePinnedConstructor>::deserialize_depth(input, depth)?))),
            0x709b2405 => Ok(Self::ChannelAdminLogEventActionEditMessage(Box::new(<crate::generated::types::ChannelAdminLogEventActionEditMessageConstructor>::deserialize_depth(input, depth)?))),
            0x42e047bb => Ok(Self::ChannelAdminLogEventActionDeleteMessage(Box::new(<crate::generated::types::ChannelAdminLogEventActionDeleteMessageConstructor>::deserialize_depth(input, depth)?))),
            0x183040d3 => Ok(Self::ChannelAdminLogEventActionParticipantJoin(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantJoinConstructor>::deserialize_depth(input, depth)?))),
            0xf89777f2 => Ok(Self::ChannelAdminLogEventActionParticipantLeave(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantLeaveConstructor>::deserialize_depth(input, depth)?))),
            0xe31c34d8 => Ok(Self::ChannelAdminLogEventActionParticipantInvite(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantInviteConstructor>::deserialize_depth(input, depth)?))),
            0xe6d83d7e => Ok(Self::ChannelAdminLogEventActionParticipantToggleBan(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantToggleBanConstructor>::deserialize_depth(input, depth)?))),
            0xd5676710 => Ok(Self::ChannelAdminLogEventActionParticipantToggleAdmin(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantToggleAdminConstructor>::deserialize_depth(input, depth)?))),
            0xb1c3caa7 => Ok(Self::ChannelAdminLogEventActionChangeStickerSet(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeStickerSetConstructor>::deserialize_depth(input, depth)?))),
            0x5f5c95f1 => Ok(Self::ChannelAdminLogEventActionTogglePreHistoryHidden(Box::new(<crate::generated::types::ChannelAdminLogEventActionTogglePreHistoryHiddenConstructor>::deserialize_depth(input, depth)?))),
            0x2df5fc0a => Ok(Self::ChannelAdminLogEventActionDefaultBannedRights(Box::new(<crate::generated::types::ChannelAdminLogEventActionDefaultBannedRightsConstructor>::deserialize_depth(input, depth)?))),
            0x8f079643 => Ok(Self::ChannelAdminLogEventActionStopPoll(Box::new(<crate::generated::types::ChannelAdminLogEventActionStopPollConstructor>::deserialize_depth(input, depth)?))),
            0x050c7ac8 => Ok(Self::ChannelAdminLogEventActionChangeLinkedChat(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeLinkedChatConstructor>::deserialize_depth(input, depth)?))),
            0x0e6b76ae => Ok(Self::ChannelAdminLogEventActionChangeLocation(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeLocationConstructor>::deserialize_depth(input, depth)?))),
            0x53909779 => Ok(Self::ChannelAdminLogEventActionToggleSlowMode(Box::new(<crate::generated::types::ChannelAdminLogEventActionToggleSlowModeConstructor>::deserialize_depth(input, depth)?))),
            0x23209745 => Ok(Self::ChannelAdminLogEventActionStartGroupCall(Box::new(<crate::generated::types::ChannelAdminLogEventActionStartGroupCallConstructor>::deserialize_depth(input, depth)?))),
            0xdb9f9140 => Ok(Self::ChannelAdminLogEventActionDiscardGroupCall(Box::new(<crate::generated::types::ChannelAdminLogEventActionDiscardGroupCallConstructor>::deserialize_depth(input, depth)?))),
            0xf92424d2 => Ok(Self::ChannelAdminLogEventActionParticipantMute(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantMuteConstructor>::deserialize_depth(input, depth)?))),
            0xe64429c0 => Ok(Self::ChannelAdminLogEventActionParticipantUnmute(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantUnmuteConstructor>::deserialize_depth(input, depth)?))),
            0x56d6a247 => Ok(Self::ChannelAdminLogEventActionToggleGroupCallSetting(Box::new(<crate::generated::types::ChannelAdminLogEventActionToggleGroupCallSettingConstructor>::deserialize_depth(input, depth)?))),
            0xfe9fc158 => Ok(Self::ChannelAdminLogEventActionParticipantJoinByInvite(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantJoinByInviteConstructor>::deserialize_depth(input, depth)?))),
            0x5a50fca4 => Ok(Self::ChannelAdminLogEventActionExportedInviteDelete(Box::new(<crate::generated::types::ChannelAdminLogEventActionExportedInviteDeleteConstructor>::deserialize_depth(input, depth)?))),
            0x410a134e => Ok(Self::ChannelAdminLogEventActionExportedInviteRevoke(Box::new(<crate::generated::types::ChannelAdminLogEventActionExportedInviteRevokeConstructor>::deserialize_depth(input, depth)?))),
            0xe90ebb59 => Ok(Self::ChannelAdminLogEventActionExportedInviteEdit(Box::new(<crate::generated::types::ChannelAdminLogEventActionExportedInviteEditConstructor>::deserialize_depth(input, depth)?))),
            0x3e7f6847 => Ok(Self::ChannelAdminLogEventActionParticipantVolume(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantVolumeConstructor>::deserialize_depth(input, depth)?))),
            0x6e941a38 => Ok(Self::ChannelAdminLogEventActionChangeHistoryTTL(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeHistoryTTLConstructor>::deserialize_depth(input, depth)?))),
            0xafb6144a => Ok(Self::ChannelAdminLogEventActionParticipantJoinByRequest(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantJoinByRequestConstructor>::deserialize_depth(input, depth)?))),
            0xcb2ac766 => Ok(Self::ChannelAdminLogEventActionToggleNoForwards(Box::new(<crate::generated::types::ChannelAdminLogEventActionToggleNoForwardsConstructor>::deserialize_depth(input, depth)?))),
            0x278f2868 => Ok(Self::ChannelAdminLogEventActionSendMessage(Box::new(<crate::generated::types::ChannelAdminLogEventActionSendMessageConstructor>::deserialize_depth(input, depth)?))),
            0xbe4e0ef8 => Ok(Self::ChannelAdminLogEventActionChangeAvailableReactions(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeAvailableReactionsConstructor>::deserialize_depth(input, depth)?))),
            0xf04fb3a9 => Ok(Self::ChannelAdminLogEventActionChangeUsernames(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeUsernamesConstructor>::deserialize_depth(input, depth)?))),
            0x02cc6383 => Ok(Self::ChannelAdminLogEventActionToggleForum(Box::new(<crate::generated::types::ChannelAdminLogEventActionToggleForumConstructor>::deserialize_depth(input, depth)?))),
            0x58707d28 => Ok(Self::ChannelAdminLogEventActionCreateTopic(Box::new(<crate::generated::types::ChannelAdminLogEventActionCreateTopicConstructor>::deserialize_depth(input, depth)?))),
            0xf06fe208 => Ok(Self::ChannelAdminLogEventActionEditTopic(Box::new(<crate::generated::types::ChannelAdminLogEventActionEditTopicConstructor>::deserialize_depth(input, depth)?))),
            0xae168909 => Ok(Self::ChannelAdminLogEventActionDeleteTopic(Box::new(<crate::generated::types::ChannelAdminLogEventActionDeleteTopicConstructor>::deserialize_depth(input, depth)?))),
            0x5d8d353b => Ok(Self::ChannelAdminLogEventActionPinTopic(Box::new(<crate::generated::types::ChannelAdminLogEventActionPinTopicConstructor>::deserialize_depth(input, depth)?))),
            0x64f36dfc => Ok(Self::ChannelAdminLogEventActionToggleAntiSpam(Box::new(<crate::generated::types::ChannelAdminLogEventActionToggleAntiSpamConstructor>::deserialize_depth(input, depth)?))),
            0x5796e780 => Ok(Self::ChannelAdminLogEventActionChangePeerColor(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangePeerColorConstructor>::deserialize_depth(input, depth)?))),
            0x5e477b25 => Ok(Self::ChannelAdminLogEventActionChangeProfilePeerColor(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeProfilePeerColorConstructor>::deserialize_depth(input, depth)?))),
            0x31bb5d52 => Ok(Self::ChannelAdminLogEventActionChangeWallpaper(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeWallpaperConstructor>::deserialize_depth(input, depth)?))),
            0x3ea9feb1 => Ok(Self::ChannelAdminLogEventActionChangeEmojiStatus(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeEmojiStatusConstructor>::deserialize_depth(input, depth)?))),
            0x46d840ab => Ok(Self::ChannelAdminLogEventActionChangeEmojiStickerSet(Box::new(<crate::generated::types::ChannelAdminLogEventActionChangeEmojiStickerSetConstructor>::deserialize_depth(input, depth)?))),
            0x60a79c79 => Ok(Self::ChannelAdminLogEventActionToggleSignatureProfiles(Box::new(<crate::generated::types::ChannelAdminLogEventActionToggleSignatureProfilesConstructor>::deserialize_depth(input, depth)?))),
            0x64642db3 => Ok(Self::ChannelAdminLogEventActionParticipantSubExtend(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantSubExtendConstructor>::deserialize_depth(input, depth)?))),
            0xc517f77e => Ok(Self::ChannelAdminLogEventActionToggleAutotranslation(Box::new(<crate::generated::types::ChannelAdminLogEventActionToggleAutotranslationConstructor>::deserialize_depth(input, depth)?))),
            0x5806b4ec => Ok(Self::ChannelAdminLogEventActionParticipantEditRank(Box::new(<crate::generated::types::ChannelAdminLogEventActionParticipantEditRankConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ChannelAdminLogEventsFilter` type.
#[derive(Clone, PartialEq)]
pub enum ChannelAdminLogEventsFilter {
    /// `channelAdminLogEventsFilter`.
    ChannelAdminLogEventsFilter(Box<crate::generated::types::ChannelAdminLogEventsFilterConstructor>),
}
impl std::fmt::Debug for ChannelAdminLogEventsFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChannelAdminLogEventsFilter(v) => f.debug_tuple("ChannelAdminLogEventsFilter").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChannelAdminLogEventsFilter {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChannelAdminLogEventsFilter(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ChannelAdminLogEventsFilter(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ChannelAdminLogEventsFilter {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xea107ae4 => Ok(Self::ChannelAdminLogEventsFilter(Box::new(<crate::generated::types::ChannelAdminLogEventsFilterConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ChannelAdminLogEventsFilter(Box::new(<crate::generated::types::ChannelAdminLogEventsFilterConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ChannelLocation` type.
#[derive(Clone, PartialEq)]
pub enum ChannelLocation {
    /// `channelLocationEmpty`.
    ChannelLocationEmpty(Box<crate::generated::types::ChannelLocationEmptyConstructor>),
    /// `channelLocation`.
    ChannelLocation(Box<crate::generated::types::ChannelLocationConstructor>),
}
impl std::fmt::Debug for ChannelLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChannelLocationEmpty(v) => f.debug_tuple("ChannelLocationEmpty").field(v).finish(),
            Self::ChannelLocation(v) => f.debug_tuple("ChannelLocation").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChannelLocation {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChannelLocationEmpty(v) => v.serialize(out),
            Self::ChannelLocation(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChannelLocation {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xbfb5ad8b => Ok(Self::ChannelLocationEmpty(Box::new(<crate::generated::types::ChannelLocationEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x209b82db => Ok(Self::ChannelLocation(Box::new(<crate::generated::types::ChannelLocationConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ChannelMessagesFilter` type.
#[derive(Clone, PartialEq)]
pub enum ChannelMessagesFilter {
    /// `channelMessagesFilterEmpty`.
    ChannelMessagesFilterEmpty(Box<crate::generated::types::ChannelMessagesFilterEmptyConstructor>),
    /// `channelMessagesFilter`.
    ChannelMessagesFilter(Box<crate::generated::types::ChannelMessagesFilterConstructor>),
}
impl std::fmt::Debug for ChannelMessagesFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChannelMessagesFilterEmpty(v) => f.debug_tuple("ChannelMessagesFilterEmpty").field(v).finish(),
            Self::ChannelMessagesFilter(v) => f.debug_tuple("ChannelMessagesFilter").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChannelMessagesFilter {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChannelMessagesFilterEmpty(v) => v.serialize(out),
            Self::ChannelMessagesFilter(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChannelMessagesFilter {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x94d42ee7 => Ok(Self::ChannelMessagesFilterEmpty(Box::new(<crate::generated::types::ChannelMessagesFilterEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xcd77d957 => Ok(Self::ChannelMessagesFilter(Box::new(<crate::generated::types::ChannelMessagesFilterConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ChannelParticipant` type.
#[derive(Clone, PartialEq)]
pub enum ChannelParticipant {
    /// `channelParticipant`.
    ChannelParticipant(Box<crate::generated::types::ChannelParticipantConstructor>),
    /// `channelParticipantSelf`.
    ChannelParticipantSelf(Box<crate::generated::types::ChannelParticipantSelfConstructor>),
    /// `channelParticipantCreator`.
    ChannelParticipantCreator(Box<crate::generated::types::ChannelParticipantCreatorConstructor>),
    /// `channelParticipantAdmin`.
    ChannelParticipantAdmin(Box<crate::generated::types::ChannelParticipantAdminConstructor>),
    /// `channelParticipantBanned`.
    ChannelParticipantBanned(Box<crate::generated::types::ChannelParticipantBannedConstructor>),
    /// `channelParticipantLeft`.
    ChannelParticipantLeft(Box<crate::generated::types::ChannelParticipantLeftConstructor>),
}
impl std::fmt::Debug for ChannelParticipant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChannelParticipant(v) => f.debug_tuple("ChannelParticipant").field(v).finish(),
            Self::ChannelParticipantSelf(v) => f.debug_tuple("ChannelParticipantSelf").field(v).finish(),
            Self::ChannelParticipantCreator(v) => f.debug_tuple("ChannelParticipantCreator").field(v).finish(),
            Self::ChannelParticipantAdmin(v) => f.debug_tuple("ChannelParticipantAdmin").field(v).finish(),
            Self::ChannelParticipantBanned(v) => f.debug_tuple("ChannelParticipantBanned").field(v).finish(),
            Self::ChannelParticipantLeft(v) => f.debug_tuple("ChannelParticipantLeft").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChannelParticipant {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChannelParticipant(v) => v.serialize(out),
            Self::ChannelParticipantSelf(v) => v.serialize(out),
            Self::ChannelParticipantCreator(v) => v.serialize(out),
            Self::ChannelParticipantAdmin(v) => v.serialize(out),
            Self::ChannelParticipantBanned(v) => v.serialize(out),
            Self::ChannelParticipantLeft(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChannelParticipant {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1bd54456 => Ok(Self::ChannelParticipant(Box::new(<crate::generated::types::ChannelParticipantConstructor>::deserialize_depth(input, depth)?))),
            0xa9478a1a => Ok(Self::ChannelParticipantSelf(Box::new(<crate::generated::types::ChannelParticipantSelfConstructor>::deserialize_depth(input, depth)?))),
            0x2fe601d3 => Ok(Self::ChannelParticipantCreator(Box::new(<crate::generated::types::ChannelParticipantCreatorConstructor>::deserialize_depth(input, depth)?))),
            0x34c3bb53 => Ok(Self::ChannelParticipantAdmin(Box::new(<crate::generated::types::ChannelParticipantAdminConstructor>::deserialize_depth(input, depth)?))),
            0xd5f0ad91 => Ok(Self::ChannelParticipantBanned(Box::new(<crate::generated::types::ChannelParticipantBannedConstructor>::deserialize_depth(input, depth)?))),
            0x1b03f006 => Ok(Self::ChannelParticipantLeft(Box::new(<crate::generated::types::ChannelParticipantLeftConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ChannelParticipantsFilter` type.
#[derive(Clone, PartialEq)]
pub enum ChannelParticipantsFilter {
    /// `channelParticipantsRecent`.
    ChannelParticipantsRecent(Box<crate::generated::types::ChannelParticipantsRecentConstructor>),
    /// `channelParticipantsAdmins`.
    ChannelParticipantsAdmins(Box<crate::generated::types::ChannelParticipantsAdminsConstructor>),
    /// `channelParticipantsKicked`.
    ChannelParticipantsKicked(Box<crate::generated::types::ChannelParticipantsKickedConstructor>),
    /// `channelParticipantsBots`.
    ChannelParticipantsBots(Box<crate::generated::types::ChannelParticipantsBotsConstructor>),
    /// `channelParticipantsBanned`.
    ChannelParticipantsBanned(Box<crate::generated::types::ChannelParticipantsBannedConstructor>),
    /// `channelParticipantsSearch`.
    ChannelParticipantsSearch(Box<crate::generated::types::ChannelParticipantsSearchConstructor>),
    /// `channelParticipantsContacts`.
    ChannelParticipantsContacts(Box<crate::generated::types::ChannelParticipantsContactsConstructor>),
    /// `channelParticipantsMentions`.
    ChannelParticipantsMentions(Box<crate::generated::types::ChannelParticipantsMentionsConstructor>),
}
impl std::fmt::Debug for ChannelParticipantsFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChannelParticipantsRecent(v) => f.debug_tuple("ChannelParticipantsRecent").field(v).finish(),
            Self::ChannelParticipantsAdmins(v) => f.debug_tuple("ChannelParticipantsAdmins").field(v).finish(),
            Self::ChannelParticipantsKicked(v) => f.debug_tuple("ChannelParticipantsKicked").field(v).finish(),
            Self::ChannelParticipantsBots(v) => f.debug_tuple("ChannelParticipantsBots").field(v).finish(),
            Self::ChannelParticipantsBanned(v) => f.debug_tuple("ChannelParticipantsBanned").field(v).finish(),
            Self::ChannelParticipantsSearch(v) => f.debug_tuple("ChannelParticipantsSearch").field(v).finish(),
            Self::ChannelParticipantsContacts(v) => f.debug_tuple("ChannelParticipantsContacts").field(v).finish(),
            Self::ChannelParticipantsMentions(v) => f.debug_tuple("ChannelParticipantsMentions").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChannelParticipantsFilter {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChannelParticipantsRecent(v) => v.serialize(out),
            Self::ChannelParticipantsAdmins(v) => v.serialize(out),
            Self::ChannelParticipantsKicked(v) => v.serialize(out),
            Self::ChannelParticipantsBots(v) => v.serialize(out),
            Self::ChannelParticipantsBanned(v) => v.serialize(out),
            Self::ChannelParticipantsSearch(v) => v.serialize(out),
            Self::ChannelParticipantsContacts(v) => v.serialize(out),
            Self::ChannelParticipantsMentions(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChannelParticipantsFilter {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xde3f3c79 => Ok(Self::ChannelParticipantsRecent(Box::new(<crate::generated::types::ChannelParticipantsRecentConstructor>::deserialize_depth(input, depth)?))),
            0xb4608969 => Ok(Self::ChannelParticipantsAdmins(Box::new(<crate::generated::types::ChannelParticipantsAdminsConstructor>::deserialize_depth(input, depth)?))),
            0xa3b54985 => Ok(Self::ChannelParticipantsKicked(Box::new(<crate::generated::types::ChannelParticipantsKickedConstructor>::deserialize_depth(input, depth)?))),
            0xb0d1865b => Ok(Self::ChannelParticipantsBots(Box::new(<crate::generated::types::ChannelParticipantsBotsConstructor>::deserialize_depth(input, depth)?))),
            0x1427a5e1 => Ok(Self::ChannelParticipantsBanned(Box::new(<crate::generated::types::ChannelParticipantsBannedConstructor>::deserialize_depth(input, depth)?))),
            0x0656ac4b => Ok(Self::ChannelParticipantsSearch(Box::new(<crate::generated::types::ChannelParticipantsSearchConstructor>::deserialize_depth(input, depth)?))),
            0xbb6ae88d => Ok(Self::ChannelParticipantsContacts(Box::new(<crate::generated::types::ChannelParticipantsContactsConstructor>::deserialize_depth(input, depth)?))),
            0xe04b5ceb => Ok(Self::ChannelParticipantsMentions(Box::new(<crate::generated::types::ChannelParticipantsMentionsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `Chat` type.
#[derive(Clone, PartialEq)]
pub enum Chat {
    /// `chatEmpty`.
    ChatEmpty(Box<crate::generated::types::ChatEmptyConstructor>),
    /// `chat`.
    Chat(Box<crate::generated::types::ChatConstructor>),
    /// `chatForbidden`.
    ChatForbidden(Box<crate::generated::types::ChatForbiddenConstructor>),
    /// `channel`.
    Channel(Box<crate::generated::types::ChannelConstructor>),
    /// `channelForbidden`.
    ChannelForbidden(Box<crate::generated::types::ChannelForbiddenConstructor>),
}
impl std::fmt::Debug for Chat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatEmpty(v) => f.debug_tuple("ChatEmpty").field(v).finish(),
            Self::Chat(v) => f.debug_tuple("Chat").field(v).finish(),
            Self::ChatForbidden(v) => f.debug_tuple("ChatForbidden").field(v).finish(),
            Self::Channel(v) => f.debug_tuple("Channel").field(v).finish(),
            Self::ChannelForbidden(v) => f.debug_tuple("ChannelForbidden").field(v).finish(),
        }
    }
}
impl crate::Serialize for Chat {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatEmpty(v) => v.serialize(out),
            Self::Chat(v) => v.serialize(out),
            Self::ChatForbidden(v) => v.serialize(out),
            Self::Channel(v) => v.serialize(out),
            Self::ChannelForbidden(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for Chat {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x29562865 => Ok(Self::ChatEmpty(Box::new(<crate::generated::types::ChatEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x41cbf256 => Ok(Self::Chat(Box::new(<crate::generated::types::ChatConstructor>::deserialize_depth(input, depth)?))),
            0x6592a1a7 => Ok(Self::ChatForbidden(Box::new(<crate::generated::types::ChatForbiddenConstructor>::deserialize_depth(input, depth)?))),
            0x1c32b11c => Ok(Self::Channel(Box::new(<crate::generated::types::ChannelConstructor>::deserialize_depth(input, depth)?))),
            0x17d493d5 => Ok(Self::ChannelForbidden(Box::new(<crate::generated::types::ChannelForbiddenConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ChatAdminRights` type.
#[derive(Clone, PartialEq)]
pub enum ChatAdminRights {
    /// `chatAdminRights`.
    ChatAdminRights(Box<crate::generated::types::ChatAdminRightsConstructor>),
}
impl std::fmt::Debug for ChatAdminRights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatAdminRights(v) => f.debug_tuple("ChatAdminRights").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatAdminRights {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatAdminRights(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ChatAdminRights(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ChatAdminRights {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5fb224d5 => Ok(Self::ChatAdminRights(Box::new(<crate::generated::types::ChatAdminRightsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ChatAdminRights(Box::new(<crate::generated::types::ChatAdminRightsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ChatAdminWithInvites` type.
#[derive(Clone, PartialEq)]
pub enum ChatAdminWithInvites {
    /// `chatAdminWithInvites`.
    ChatAdminWithInvites(Box<crate::generated::types::ChatAdminWithInvitesConstructor>),
}
impl std::fmt::Debug for ChatAdminWithInvites {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatAdminWithInvites(v) => f.debug_tuple("ChatAdminWithInvites").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatAdminWithInvites {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatAdminWithInvites(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ChatAdminWithInvites(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ChatAdminWithInvites {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xf2ecef23 => Ok(Self::ChatAdminWithInvites(Box::new(<crate::generated::types::ChatAdminWithInvitesConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ChatAdminWithInvites(Box::new(<crate::generated::types::ChatAdminWithInvitesConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ChatBannedRights` type.
#[derive(Clone, PartialEq)]
pub enum ChatBannedRights {
    /// `chatBannedRights`.
    ChatBannedRights(Box<crate::generated::types::ChatBannedRightsConstructor>),
}
impl std::fmt::Debug for ChatBannedRights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatBannedRights(v) => f.debug_tuple("ChatBannedRights").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatBannedRights {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatBannedRights(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ChatBannedRights(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ChatBannedRights {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x9f120418 => Ok(Self::ChatBannedRights(Box::new(<crate::generated::types::ChatBannedRightsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ChatBannedRights(Box::new(<crate::generated::types::ChatBannedRightsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ChatFull` type.
#[derive(Clone, PartialEq)]
pub enum ChatFull {
    /// `chatFull`.
    ChatFull(Box<crate::generated::types::ChatFullConstructor>),
    /// `channelFull`.
    ChannelFull(Box<crate::generated::types::ChannelFullConstructor>),
}
impl std::fmt::Debug for ChatFull {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatFull(v) => f.debug_tuple("ChatFull").field(v).finish(),
            Self::ChannelFull(v) => f.debug_tuple("ChannelFull").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatFull {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatFull(v) => v.serialize(out),
            Self::ChannelFull(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChatFull {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x2633421b => Ok(Self::ChatFull(Box::new(<crate::generated::types::ChatFullConstructor>::deserialize_depth(input, depth)?))),
            0xe4e0b29d => Ok(Self::ChannelFull(Box::new(<crate::generated::types::ChannelFullConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ChatInvite` type.
#[derive(Clone, PartialEq)]
pub enum ChatInvite {
    /// `chatInviteAlready`.
    ChatInviteAlready(Box<crate::generated::types::ChatInviteAlreadyConstructor>),
    /// `chatInvite`.
    ChatInvite(Box<crate::generated::types::ChatInviteConstructor>),
    /// `chatInvitePeek`.
    ChatInvitePeek(Box<crate::generated::types::ChatInvitePeekConstructor>),
}
impl std::fmt::Debug for ChatInvite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatInviteAlready(v) => f.debug_tuple("ChatInviteAlready").field(v).finish(),
            Self::ChatInvite(v) => f.debug_tuple("ChatInvite").field(v).finish(),
            Self::ChatInvitePeek(v) => f.debug_tuple("ChatInvitePeek").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatInvite {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatInviteAlready(v) => v.serialize(out),
            Self::ChatInvite(v) => v.serialize(out),
            Self::ChatInvitePeek(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChatInvite {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5a686d7c => Ok(Self::ChatInviteAlready(Box::new(<crate::generated::types::ChatInviteAlreadyConstructor>::deserialize_depth(input, depth)?))),
            0x5c9d3702 => Ok(Self::ChatInvite(Box::new(<crate::generated::types::ChatInviteConstructor>::deserialize_depth(input, depth)?))),
            0x61695cb0 => Ok(Self::ChatInvitePeek(Box::new(<crate::generated::types::ChatInvitePeekConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ChatInviteImporter` type.
#[derive(Clone, PartialEq)]
pub enum ChatInviteImporter {
    /// `chatInviteImporter`.
    ChatInviteImporter(Box<crate::generated::types::ChatInviteImporterConstructor>),
}
impl std::fmt::Debug for ChatInviteImporter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatInviteImporter(v) => f.debug_tuple("ChatInviteImporter").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatInviteImporter {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatInviteImporter(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ChatInviteImporter(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ChatInviteImporter {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x8c5adfd9 => Ok(Self::ChatInviteImporter(Box::new(<crate::generated::types::ChatInviteImporterConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ChatInviteImporter(Box::new(<crate::generated::types::ChatInviteImporterConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ChatOnlines` type.
#[derive(Clone, PartialEq)]
pub enum ChatOnlines {
    /// `chatOnlines`.
    ChatOnlines(Box<crate::generated::types::ChatOnlinesConstructor>),
}
impl std::fmt::Debug for ChatOnlines {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatOnlines(v) => f.debug_tuple("ChatOnlines").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatOnlines {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatOnlines(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ChatOnlines(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ChatOnlines {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xf041e250 => Ok(Self::ChatOnlines(Box::new(<crate::generated::types::ChatOnlinesConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ChatOnlines(Box::new(<crate::generated::types::ChatOnlinesConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ChatParticipant` type.
#[derive(Clone, PartialEq)]
pub enum ChatParticipant {
    /// `chatParticipant`.
    ChatParticipant(Box<crate::generated::types::ChatParticipantConstructor>),
    /// `chatParticipantCreator`.
    ChatParticipantCreator(Box<crate::generated::types::ChatParticipantCreatorConstructor>),
    /// `chatParticipantAdmin`.
    ChatParticipantAdmin(Box<crate::generated::types::ChatParticipantAdminConstructor>),
}
impl std::fmt::Debug for ChatParticipant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatParticipant(v) => f.debug_tuple("ChatParticipant").field(v).finish(),
            Self::ChatParticipantCreator(v) => f.debug_tuple("ChatParticipantCreator").field(v).finish(),
            Self::ChatParticipantAdmin(v) => f.debug_tuple("ChatParticipantAdmin").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatParticipant {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatParticipant(v) => v.serialize(out),
            Self::ChatParticipantCreator(v) => v.serialize(out),
            Self::ChatParticipantAdmin(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChatParticipant {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x38e79fde => Ok(Self::ChatParticipant(Box::new(<crate::generated::types::ChatParticipantConstructor>::deserialize_depth(input, depth)?))),
            0xe1f867b8 => Ok(Self::ChatParticipantCreator(Box::new(<crate::generated::types::ChatParticipantCreatorConstructor>::deserialize_depth(input, depth)?))),
            0x0360d5d2 => Ok(Self::ChatParticipantAdmin(Box::new(<crate::generated::types::ChatParticipantAdminConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ChatParticipants` type.
#[derive(Clone, PartialEq)]
pub enum ChatParticipants {
    /// `chatParticipantsForbidden`.
    ChatParticipantsForbidden(Box<crate::generated::types::ChatParticipantsForbiddenConstructor>),
    /// `chatParticipants`.
    ChatParticipants(Box<crate::generated::types::ChatParticipantsConstructor>),
}
impl std::fmt::Debug for ChatParticipants {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatParticipantsForbidden(v) => f.debug_tuple("ChatParticipantsForbidden").field(v).finish(),
            Self::ChatParticipants(v) => f.debug_tuple("ChatParticipants").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatParticipants {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatParticipantsForbidden(v) => v.serialize(out),
            Self::ChatParticipants(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChatParticipants {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x8763d3e1 => Ok(Self::ChatParticipantsForbidden(Box::new(<crate::generated::types::ChatParticipantsForbiddenConstructor>::deserialize_depth(input, depth)?))),
            0x3cbc93f8 => Ok(Self::ChatParticipants(Box::new(<crate::generated::types::ChatParticipantsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ChatPhoto` type.
#[derive(Clone, PartialEq)]
pub enum ChatPhoto {
    /// `chatPhotoEmpty`.
    ChatPhotoEmpty(Box<crate::generated::types::ChatPhotoEmptyConstructor>),
    /// `chatPhoto`.
    ChatPhoto(Box<crate::generated::types::ChatPhotoConstructor>),
}
impl std::fmt::Debug for ChatPhoto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatPhotoEmpty(v) => f.debug_tuple("ChatPhotoEmpty").field(v).finish(),
            Self::ChatPhoto(v) => f.debug_tuple("ChatPhoto").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatPhoto {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatPhotoEmpty(v) => v.serialize(out),
            Self::ChatPhoto(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChatPhoto {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x37c1011c => Ok(Self::ChatPhotoEmpty(Box::new(<crate::generated::types::ChatPhotoEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x1c6e1c11 => Ok(Self::ChatPhoto(Box::new(<crate::generated::types::ChatPhotoConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ChatReactions` type.
#[derive(Clone, PartialEq)]
pub enum ChatReactions {
    /// `chatReactionsNone`.
    ChatReactionsNone(Box<crate::generated::types::ChatReactionsNoneConstructor>),
    /// `chatReactionsAll`.
    ChatReactionsAll(Box<crate::generated::types::ChatReactionsAllConstructor>),
    /// `chatReactionsSome`.
    ChatReactionsSome(Box<crate::generated::types::ChatReactionsSomeConstructor>),
}
impl std::fmt::Debug for ChatReactions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatReactionsNone(v) => f.debug_tuple("ChatReactionsNone").field(v).finish(),
            Self::ChatReactionsAll(v) => f.debug_tuple("ChatReactionsAll").field(v).finish(),
            Self::ChatReactionsSome(v) => f.debug_tuple("ChatReactionsSome").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatReactions {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatReactionsNone(v) => v.serialize(out),
            Self::ChatReactionsAll(v) => v.serialize(out),
            Self::ChatReactionsSome(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChatReactions {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xeafc32bc => Ok(Self::ChatReactionsNone(Box::new(<crate::generated::types::ChatReactionsNoneConstructor>::deserialize_depth(input, depth)?))),
            0x52928bca => Ok(Self::ChatReactionsAll(Box::new(<crate::generated::types::ChatReactionsAllConstructor>::deserialize_depth(input, depth)?))),
            0x661d4037 => Ok(Self::ChatReactionsSome(Box::new(<crate::generated::types::ChatReactionsSomeConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ChatTheme` type.
#[derive(Clone, PartialEq)]
pub enum ChatTheme {
    /// `chatTheme`.
    ChatTheme(Box<crate::generated::types::ChatThemeConstructor>),
    /// `chatThemeUniqueGift`.
    ChatThemeUniqueGift(Box<crate::generated::types::ChatThemeUniqueGiftConstructor>),
}
impl std::fmt::Debug for ChatTheme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatTheme(v) => f.debug_tuple("ChatTheme").field(v).finish(),
            Self::ChatThemeUniqueGift(v) => f.debug_tuple("ChatThemeUniqueGift").field(v).finish(),
        }
    }
}
impl crate::Serialize for ChatTheme {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatTheme(v) => v.serialize(out),
            Self::ChatThemeUniqueGift(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ChatTheme {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc3dffc04 => Ok(Self::ChatTheme(Box::new(<crate::generated::types::ChatThemeConstructor>::deserialize_depth(input, depth)?))),
            0x3458f9c8 => Ok(Self::ChatThemeUniqueGift(Box::new(<crate::generated::types::ChatThemeUniqueGiftConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `CodeSettings` type.
#[derive(Clone, PartialEq)]
pub enum CodeSettings {
    /// `codeSettings`.
    CodeSettings(Box<crate::generated::types::CodeSettingsConstructor>),
}
impl std::fmt::Debug for CodeSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CodeSettings(v) => f.debug_tuple("CodeSettings").field(v).finish(),
        }
    }
}
impl crate::Serialize for CodeSettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::CodeSettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::CodeSettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for CodeSettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xad253d78 => Ok(Self::CodeSettings(Box::new(<crate::generated::types::CodeSettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::CodeSettings(Box::new(<crate::generated::types::CodeSettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Config` type.
#[derive(Clone, PartialEq)]
pub enum Config {
    /// `config`.
    Config(Box<crate::generated::types::ConfigConstructor>),
}
impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Config(v) => f.debug_tuple("Config").field(v).finish(),
        }
    }
}
impl crate::Serialize for Config {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Config(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Config(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Config {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcc1a241e => Ok(Self::Config(Box::new(<crate::generated::types::ConfigConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Config(Box::new(<crate::generated::types::ConfigConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ConnectedBot` type.
#[derive(Clone, PartialEq)]
pub enum ConnectedBot {
    /// `connectedBot`.
    ConnectedBot(Box<crate::generated::types::ConnectedBotConstructor>),
}
impl std::fmt::Debug for ConnectedBot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConnectedBot(v) => f.debug_tuple("ConnectedBot").field(v).finish(),
        }
    }
}
impl crate::Serialize for ConnectedBot {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ConnectedBot(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ConnectedBot(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ConnectedBot {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcd64636c => Ok(Self::ConnectedBot(Box::new(<crate::generated::types::ConnectedBotConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ConnectedBot(Box::new(<crate::generated::types::ConnectedBotConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ConnectedBotStarRef` type.
#[derive(Clone, PartialEq)]
pub enum ConnectedBotStarRef {
    /// `connectedBotStarRef`.
    ConnectedBotStarRef(Box<crate::generated::types::ConnectedBotStarRefConstructor>),
}
impl std::fmt::Debug for ConnectedBotStarRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConnectedBotStarRef(v) => f.debug_tuple("ConnectedBotStarRef").field(v).finish(),
        }
    }
}
impl crate::Serialize for ConnectedBotStarRef {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ConnectedBotStarRef(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ConnectedBotStarRef(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ConnectedBotStarRef {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x19a13f71 => Ok(Self::ConnectedBotStarRef(Box::new(<crate::generated::types::ConnectedBotStarRefConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ConnectedBotStarRef(Box::new(<crate::generated::types::ConnectedBotStarRefConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Contact` type.
#[derive(Clone, PartialEq)]
pub enum Contact {
    /// `contact`.
    Contact(Box<crate::generated::types::ContactConstructor>),
}
impl std::fmt::Debug for Contact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Contact(v) => f.debug_tuple("Contact").field(v).finish(),
        }
    }
}
impl crate::Serialize for Contact {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Contact(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Contact(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Contact {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x145ade0b => Ok(Self::Contact(Box::new(<crate::generated::types::ContactConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Contact(Box::new(<crate::generated::types::ContactConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ContactBirthday` type.
#[derive(Clone, PartialEq)]
pub enum ContactBirthday {
    /// `contactBirthday`.
    ContactBirthday(Box<crate::generated::types::ContactBirthdayConstructor>),
}
impl std::fmt::Debug for ContactBirthday {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ContactBirthday(v) => f.debug_tuple("ContactBirthday").field(v).finish(),
        }
    }
}
impl crate::Serialize for ContactBirthday {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ContactBirthday(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ContactBirthday(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ContactBirthday {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1d998733 => Ok(Self::ContactBirthday(Box::new(<crate::generated::types::ContactBirthdayConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ContactBirthday(Box::new(<crate::generated::types::ContactBirthdayConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ContactStatus` type.
#[derive(Clone, PartialEq)]
pub enum ContactStatus {
    /// `contactStatus`.
    ContactStatus(Box<crate::generated::types::ContactStatusConstructor>),
}
impl std::fmt::Debug for ContactStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ContactStatus(v) => f.debug_tuple("ContactStatus").field(v).finish(),
        }
    }
}
impl crate::Serialize for ContactStatus {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ContactStatus(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ContactStatus(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ContactStatus {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x16d9703b => Ok(Self::ContactStatus(Box::new(<crate::generated::types::ContactStatusConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ContactStatus(Box::new(<crate::generated::types::ContactStatusConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `DataJSON` type.
#[derive(Clone, PartialEq)]
pub enum DataJSON {
    /// `dataJSON`.
    DataJSON(Box<crate::generated::types::DataJSONConstructor>),
}
impl std::fmt::Debug for DataJSON {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DataJSON(v) => f.debug_tuple("DataJSON").field(v).finish(),
        }
    }
}
impl crate::Serialize for DataJSON {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::DataJSON(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::DataJSON(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for DataJSON {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x7d748d04 => Ok(Self::DataJSON(Box::new(<crate::generated::types::DataJSONConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::DataJSON(Box::new(<crate::generated::types::DataJSONConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `DcOption` type.
#[derive(Clone, PartialEq)]
pub enum DcOption {
    /// `dcOption`.
    DcOption(Box<crate::generated::types::DcOptionConstructor>),
}
impl std::fmt::Debug for DcOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DcOption(v) => f.debug_tuple("DcOption").field(v).finish(),
        }
    }
}
impl crate::Serialize for DcOption {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::DcOption(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::DcOption(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for DcOption {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x18b7a10d => Ok(Self::DcOption(Box::new(<crate::generated::types::DcOptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::DcOption(Box::new(<crate::generated::types::DcOptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `DefaultHistoryTTL` type.
#[derive(Clone, PartialEq)]
pub enum DefaultHistoryTTL {
    /// `defaultHistoryTTL`.
    DefaultHistoryTTL(Box<crate::generated::types::DefaultHistoryTTLConstructor>),
}
impl std::fmt::Debug for DefaultHistoryTTL {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DefaultHistoryTTL(v) => f.debug_tuple("DefaultHistoryTTL").field(v).finish(),
        }
    }
}
impl crate::Serialize for DefaultHistoryTTL {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::DefaultHistoryTTL(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::DefaultHistoryTTL(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for DefaultHistoryTTL {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x43b46b20 => Ok(Self::DefaultHistoryTTL(Box::new(<crate::generated::types::DefaultHistoryTTLConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::DefaultHistoryTTL(Box::new(<crate::generated::types::DefaultHistoryTTLConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Dialog` type.
#[derive(Clone, PartialEq)]
pub enum Dialog {
    /// `dialog`.
    Dialog(Box<crate::generated::types::DialogConstructor>),
    /// `dialogFolder`.
    DialogFolder(Box<crate::generated::types::DialogFolderConstructor>),
}
impl std::fmt::Debug for Dialog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Dialog(v) => f.debug_tuple("Dialog").field(v).finish(),
            Self::DialogFolder(v) => f.debug_tuple("DialogFolder").field(v).finish(),
        }
    }
}
impl crate::Serialize for Dialog {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Dialog(v) => v.serialize(out),
            Self::DialogFolder(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for Dialog {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xfc89f7f3 => Ok(Self::Dialog(Box::new(<crate::generated::types::DialogConstructor>::deserialize_depth(input, depth)?))),
            0x71bd134c => Ok(Self::DialogFolder(Box::new(<crate::generated::types::DialogFolderConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `DialogFilter` type.
#[derive(Clone, PartialEq)]
pub enum DialogFilter {
    /// `dialogFilter`.
    DialogFilter(Box<crate::generated::types::DialogFilterConstructor>),
    /// `dialogFilterDefault`.
    DialogFilterDefault(Box<crate::generated::types::DialogFilterDefaultConstructor>),
    /// `dialogFilterChatlist`.
    DialogFilterChatlist(Box<crate::generated::types::DialogFilterChatlistConstructor>),
}
impl std::fmt::Debug for DialogFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DialogFilter(v) => f.debug_tuple("DialogFilter").field(v).finish(),
            Self::DialogFilterDefault(v) => f.debug_tuple("DialogFilterDefault").field(v).finish(),
            Self::DialogFilterChatlist(v) => f.debug_tuple("DialogFilterChatlist").field(v).finish(),
        }
    }
}
impl crate::Serialize for DialogFilter {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::DialogFilter(v) => v.serialize(out),
            Self::DialogFilterDefault(v) => v.serialize(out),
            Self::DialogFilterChatlist(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for DialogFilter {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xaa472651 => Ok(Self::DialogFilter(Box::new(<crate::generated::types::DialogFilterConstructor>::deserialize_depth(input, depth)?))),
            0x363293ae => Ok(Self::DialogFilterDefault(Box::new(<crate::generated::types::DialogFilterDefaultConstructor>::deserialize_depth(input, depth)?))),
            0x96537bd7 => Ok(Self::DialogFilterChatlist(Box::new(<crate::generated::types::DialogFilterChatlistConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `DialogFilterSuggested` type.
#[derive(Clone, PartialEq)]
pub enum DialogFilterSuggested {
    /// `dialogFilterSuggested`.
    DialogFilterSuggested(Box<crate::generated::types::DialogFilterSuggestedConstructor>),
}
impl std::fmt::Debug for DialogFilterSuggested {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DialogFilterSuggested(v) => f.debug_tuple("DialogFilterSuggested").field(v).finish(),
        }
    }
}
impl crate::Serialize for DialogFilterSuggested {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::DialogFilterSuggested(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::DialogFilterSuggested(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for DialogFilterSuggested {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x77744d4a => Ok(Self::DialogFilterSuggested(Box::new(<crate::generated::types::DialogFilterSuggestedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::DialogFilterSuggested(Box::new(<crate::generated::types::DialogFilterSuggestedConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `DialogPeer` type.
#[derive(Clone, PartialEq)]
pub enum DialogPeer {
    /// `dialogPeer`.
    DialogPeer(Box<crate::generated::types::DialogPeerConstructor>),
    /// `dialogPeerFolder`.
    DialogPeerFolder(Box<crate::generated::types::DialogPeerFolderConstructor>),
}
impl std::fmt::Debug for DialogPeer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DialogPeer(v) => f.debug_tuple("DialogPeer").field(v).finish(),
            Self::DialogPeerFolder(v) => f.debug_tuple("DialogPeerFolder").field(v).finish(),
        }
    }
}
impl crate::Serialize for DialogPeer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::DialogPeer(v) => v.serialize(out),
            Self::DialogPeerFolder(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for DialogPeer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe56dbf05 => Ok(Self::DialogPeer(Box::new(<crate::generated::types::DialogPeerConstructor>::deserialize_depth(input, depth)?))),
            0x514519e2 => Ok(Self::DialogPeerFolder(Box::new(<crate::generated::types::DialogPeerFolderConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `DisallowedGiftsSettings` type.
#[derive(Clone, PartialEq)]
pub enum DisallowedGiftsSettings {
    /// `disallowedGiftsSettings`.
    DisallowedGiftsSettings(Box<crate::generated::types::DisallowedGiftsSettingsConstructor>),
}
impl std::fmt::Debug for DisallowedGiftsSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DisallowedGiftsSettings(v) => f.debug_tuple("DisallowedGiftsSettings").field(v).finish(),
        }
    }
}
impl crate::Serialize for DisallowedGiftsSettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::DisallowedGiftsSettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::DisallowedGiftsSettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for DisallowedGiftsSettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x71f276c4 => Ok(Self::DisallowedGiftsSettings(Box::new(<crate::generated::types::DisallowedGiftsSettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::DisallowedGiftsSettings(Box::new(<crate::generated::types::DisallowedGiftsSettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Document` type.
#[derive(Clone, PartialEq)]
pub enum Document {
    /// `documentEmpty`.
    DocumentEmpty(Box<crate::generated::types::DocumentEmptyConstructor>),
    /// `document`.
    Document(Box<crate::generated::types::DocumentConstructor>),
}
impl std::fmt::Debug for Document {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DocumentEmpty(v) => f.debug_tuple("DocumentEmpty").field(v).finish(),
            Self::Document(v) => f.debug_tuple("Document").field(v).finish(),
        }
    }
}
impl crate::Serialize for Document {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::DocumentEmpty(v) => v.serialize(out),
            Self::Document(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for Document {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x36f8c871 => Ok(Self::DocumentEmpty(Box::new(<crate::generated::types::DocumentEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x8fd4c4d8 => Ok(Self::Document(Box::new(<crate::generated::types::DocumentConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `DocumentAttribute` type.
#[derive(Clone, PartialEq)]
pub enum DocumentAttribute {
    /// `documentAttributeImageSize`.
    DocumentAttributeImageSize(Box<crate::generated::types::DocumentAttributeImageSizeConstructor>),
    /// `documentAttributeAnimated`.
    DocumentAttributeAnimated(Box<crate::generated::types::DocumentAttributeAnimatedConstructor>),
    /// `documentAttributeSticker`.
    DocumentAttributeSticker(Box<crate::generated::types::DocumentAttributeStickerConstructor>),
    /// `documentAttributeVideo`.
    DocumentAttributeVideo(Box<crate::generated::types::DocumentAttributeVideoConstructor>),
    /// `documentAttributeAudio`.
    DocumentAttributeAudio(Box<crate::generated::types::DocumentAttributeAudioConstructor>),
    /// `documentAttributeFilename`.
    DocumentAttributeFilename(Box<crate::generated::types::DocumentAttributeFilenameConstructor>),
    /// `documentAttributeHasStickers`.
    DocumentAttributeHasStickers(Box<crate::generated::types::DocumentAttributeHasStickersConstructor>),
    /// `documentAttributeCustomEmoji`.
    DocumentAttributeCustomEmoji(Box<crate::generated::types::DocumentAttributeCustomEmojiConstructor>),
}
impl std::fmt::Debug for DocumentAttribute {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DocumentAttributeImageSize(v) => f.debug_tuple("DocumentAttributeImageSize").field(v).finish(),
            Self::DocumentAttributeAnimated(v) => f.debug_tuple("DocumentAttributeAnimated").field(v).finish(),
            Self::DocumentAttributeSticker(v) => f.debug_tuple("DocumentAttributeSticker").field(v).finish(),
            Self::DocumentAttributeVideo(v) => f.debug_tuple("DocumentAttributeVideo").field(v).finish(),
            Self::DocumentAttributeAudio(v) => f.debug_tuple("DocumentAttributeAudio").field(v).finish(),
            Self::DocumentAttributeFilename(v) => f.debug_tuple("DocumentAttributeFilename").field(v).finish(),
            Self::DocumentAttributeHasStickers(v) => f.debug_tuple("DocumentAttributeHasStickers").field(v).finish(),
            Self::DocumentAttributeCustomEmoji(v) => f.debug_tuple("DocumentAttributeCustomEmoji").field(v).finish(),
        }
    }
}
impl crate::Serialize for DocumentAttribute {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::DocumentAttributeImageSize(v) => v.serialize(out),
            Self::DocumentAttributeAnimated(v) => v.serialize(out),
            Self::DocumentAttributeSticker(v) => v.serialize(out),
            Self::DocumentAttributeVideo(v) => v.serialize(out),
            Self::DocumentAttributeAudio(v) => v.serialize(out),
            Self::DocumentAttributeFilename(v) => v.serialize(out),
            Self::DocumentAttributeHasStickers(v) => v.serialize(out),
            Self::DocumentAttributeCustomEmoji(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for DocumentAttribute {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x6c37c15c => Ok(Self::DocumentAttributeImageSize(Box::new(<crate::generated::types::DocumentAttributeImageSizeConstructor>::deserialize_depth(input, depth)?))),
            0x11b58939 => Ok(Self::DocumentAttributeAnimated(Box::new(<crate::generated::types::DocumentAttributeAnimatedConstructor>::deserialize_depth(input, depth)?))),
            0x6319d612 => Ok(Self::DocumentAttributeSticker(Box::new(<crate::generated::types::DocumentAttributeStickerConstructor>::deserialize_depth(input, depth)?))),
            0x43c57c48 => Ok(Self::DocumentAttributeVideo(Box::new(<crate::generated::types::DocumentAttributeVideoConstructor>::deserialize_depth(input, depth)?))),
            0x9852f9c6 => Ok(Self::DocumentAttributeAudio(Box::new(<crate::generated::types::DocumentAttributeAudioConstructor>::deserialize_depth(input, depth)?))),
            0x15590068 => Ok(Self::DocumentAttributeFilename(Box::new(<crate::generated::types::DocumentAttributeFilenameConstructor>::deserialize_depth(input, depth)?))),
            0x9801d2f7 => Ok(Self::DocumentAttributeHasStickers(Box::new(<crate::generated::types::DocumentAttributeHasStickersConstructor>::deserialize_depth(input, depth)?))),
            0xfd149899 => Ok(Self::DocumentAttributeCustomEmoji(Box::new(<crate::generated::types::DocumentAttributeCustomEmojiConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `DraftMessage` type.
#[derive(Clone, PartialEq)]
pub enum DraftMessage {
    /// `draftMessageEmpty`.
    DraftMessageEmpty(Box<crate::generated::types::DraftMessageEmptyConstructor>),
    /// `draftMessage`.
    DraftMessage(Box<crate::generated::types::DraftMessageConstructor>),
}
impl std::fmt::Debug for DraftMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DraftMessageEmpty(v) => f.debug_tuple("DraftMessageEmpty").field(v).finish(),
            Self::DraftMessage(v) => f.debug_tuple("DraftMessage").field(v).finish(),
        }
    }
}
impl crate::Serialize for DraftMessage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::DraftMessageEmpty(v) => v.serialize(out),
            Self::DraftMessage(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for DraftMessage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1b0c841a => Ok(Self::DraftMessageEmpty(Box::new(<crate::generated::types::DraftMessageEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x96eaa5eb => Ok(Self::DraftMessage(Box::new(<crate::generated::types::DraftMessageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `EmailVerification` type.
#[derive(Clone, PartialEq)]
pub enum EmailVerification {
    /// `emailVerificationCode`.
    EmailVerificationCode(Box<crate::generated::types::EmailVerificationCodeConstructor>),
    /// `emailVerificationGoogle`.
    EmailVerificationGoogle(Box<crate::generated::types::EmailVerificationGoogleConstructor>),
    /// `emailVerificationApple`.
    EmailVerificationApple(Box<crate::generated::types::EmailVerificationAppleConstructor>),
}
impl std::fmt::Debug for EmailVerification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmailVerificationCode(v) => f.debug_tuple("EmailVerificationCode").field(v).finish(),
            Self::EmailVerificationGoogle(v) => f.debug_tuple("EmailVerificationGoogle").field(v).finish(),
            Self::EmailVerificationApple(v) => f.debug_tuple("EmailVerificationApple").field(v).finish(),
        }
    }
}
impl crate::Serialize for EmailVerification {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EmailVerificationCode(v) => v.serialize(out),
            Self::EmailVerificationGoogle(v) => v.serialize(out),
            Self::EmailVerificationApple(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for EmailVerification {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x922e55a9 => Ok(Self::EmailVerificationCode(Box::new(<crate::generated::types::EmailVerificationCodeConstructor>::deserialize_depth(input, depth)?))),
            0xdb909ec2 => Ok(Self::EmailVerificationGoogle(Box::new(<crate::generated::types::EmailVerificationGoogleConstructor>::deserialize_depth(input, depth)?))),
            0x96d074fd => Ok(Self::EmailVerificationApple(Box::new(<crate::generated::types::EmailVerificationAppleConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `EmailVerifyPurpose` type.
#[derive(Clone, PartialEq)]
pub enum EmailVerifyPurpose {
    /// `emailVerifyPurposeLoginSetup`.
    EmailVerifyPurposeLoginSetup(Box<crate::generated::types::EmailVerifyPurposeLoginSetupConstructor>),
    /// `emailVerifyPurposeLoginChange`.
    EmailVerifyPurposeLoginChange(Box<crate::generated::types::EmailVerifyPurposeLoginChangeConstructor>),
    /// `emailVerifyPurposePassport`.
    EmailVerifyPurposePassport(Box<crate::generated::types::EmailVerifyPurposePassportConstructor>),
}
impl std::fmt::Debug for EmailVerifyPurpose {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmailVerifyPurposeLoginSetup(v) => f.debug_tuple("EmailVerifyPurposeLoginSetup").field(v).finish(),
            Self::EmailVerifyPurposeLoginChange(v) => f.debug_tuple("EmailVerifyPurposeLoginChange").field(v).finish(),
            Self::EmailVerifyPurposePassport(v) => f.debug_tuple("EmailVerifyPurposePassport").field(v).finish(),
        }
    }
}
impl crate::Serialize for EmailVerifyPurpose {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EmailVerifyPurposeLoginSetup(v) => v.serialize(out),
            Self::EmailVerifyPurposeLoginChange(v) => v.serialize(out),
            Self::EmailVerifyPurposePassport(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for EmailVerifyPurpose {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4345be73 => Ok(Self::EmailVerifyPurposeLoginSetup(Box::new(<crate::generated::types::EmailVerifyPurposeLoginSetupConstructor>::deserialize_depth(input, depth)?))),
            0x527d22eb => Ok(Self::EmailVerifyPurposeLoginChange(Box::new(<crate::generated::types::EmailVerifyPurposeLoginChangeConstructor>::deserialize_depth(input, depth)?))),
            0xbbf51685 => Ok(Self::EmailVerifyPurposePassport(Box::new(<crate::generated::types::EmailVerifyPurposePassportConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `EmojiGroup` type.
#[derive(Clone, PartialEq)]
pub enum EmojiGroup {
    /// `emojiGroup`.
    EmojiGroup(Box<crate::generated::types::EmojiGroupConstructor>),
    /// `emojiGroupGreeting`.
    EmojiGroupGreeting(Box<crate::generated::types::EmojiGroupGreetingConstructor>),
    /// `emojiGroupPremium`.
    EmojiGroupPremium(Box<crate::generated::types::EmojiGroupPremiumConstructor>),
}
impl std::fmt::Debug for EmojiGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmojiGroup(v) => f.debug_tuple("EmojiGroup").field(v).finish(),
            Self::EmojiGroupGreeting(v) => f.debug_tuple("EmojiGroupGreeting").field(v).finish(),
            Self::EmojiGroupPremium(v) => f.debug_tuple("EmojiGroupPremium").field(v).finish(),
        }
    }
}
impl crate::Serialize for EmojiGroup {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EmojiGroup(v) => v.serialize(out),
            Self::EmojiGroupGreeting(v) => v.serialize(out),
            Self::EmojiGroupPremium(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for EmojiGroup {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x7a9abda9 => Ok(Self::EmojiGroup(Box::new(<crate::generated::types::EmojiGroupConstructor>::deserialize_depth(input, depth)?))),
            0x80d26cc7 => Ok(Self::EmojiGroupGreeting(Box::new(<crate::generated::types::EmojiGroupGreetingConstructor>::deserialize_depth(input, depth)?))),
            0x093bcf34 => Ok(Self::EmojiGroupPremium(Box::new(<crate::generated::types::EmojiGroupPremiumConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `EmojiKeyword` type.
#[derive(Clone, PartialEq)]
pub enum EmojiKeyword {
    /// `emojiKeyword`.
    EmojiKeyword(Box<crate::generated::types::EmojiKeywordConstructor>),
    /// `emojiKeywordDeleted`.
    EmojiKeywordDeleted(Box<crate::generated::types::EmojiKeywordDeletedConstructor>),
}
impl std::fmt::Debug for EmojiKeyword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmojiKeyword(v) => f.debug_tuple("EmojiKeyword").field(v).finish(),
            Self::EmojiKeywordDeleted(v) => f.debug_tuple("EmojiKeywordDeleted").field(v).finish(),
        }
    }
}
impl crate::Serialize for EmojiKeyword {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EmojiKeyword(v) => v.serialize(out),
            Self::EmojiKeywordDeleted(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for EmojiKeyword {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xd5b3b9f9 => Ok(Self::EmojiKeyword(Box::new(<crate::generated::types::EmojiKeywordConstructor>::deserialize_depth(input, depth)?))),
            0x236df622 => Ok(Self::EmojiKeywordDeleted(Box::new(<crate::generated::types::EmojiKeywordDeletedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `EmojiKeywordsDifference` type.
#[derive(Clone, PartialEq)]
pub enum EmojiKeywordsDifference {
    /// `emojiKeywordsDifference`.
    EmojiKeywordsDifference(Box<crate::generated::types::EmojiKeywordsDifferenceConstructor>),
}
impl std::fmt::Debug for EmojiKeywordsDifference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmojiKeywordsDifference(v) => f.debug_tuple("EmojiKeywordsDifference").field(v).finish(),
        }
    }
}
impl crate::Serialize for EmojiKeywordsDifference {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EmojiKeywordsDifference(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::EmojiKeywordsDifference(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for EmojiKeywordsDifference {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5cc761bd => Ok(Self::EmojiKeywordsDifference(Box::new(<crate::generated::types::EmojiKeywordsDifferenceConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::EmojiKeywordsDifference(Box::new(<crate::generated::types::EmojiKeywordsDifferenceConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `EmojiLanguage` type.
#[derive(Clone, PartialEq)]
pub enum EmojiLanguage {
    /// `emojiLanguage`.
    EmojiLanguage(Box<crate::generated::types::EmojiLanguageConstructor>),
}
impl std::fmt::Debug for EmojiLanguage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmojiLanguage(v) => f.debug_tuple("EmojiLanguage").field(v).finish(),
        }
    }
}
impl crate::Serialize for EmojiLanguage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EmojiLanguage(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::EmojiLanguage(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for EmojiLanguage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb3fb5361 => Ok(Self::EmojiLanguage(Box::new(<crate::generated::types::EmojiLanguageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::EmojiLanguage(Box::new(<crate::generated::types::EmojiLanguageConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `EmojiList` type.
#[derive(Clone, PartialEq)]
pub enum EmojiList {
    /// `emojiListNotModified`.
    EmojiListNotModified(Box<crate::generated::types::EmojiListNotModifiedConstructor>),
    /// `emojiList`.
    EmojiList(Box<crate::generated::types::EmojiListConstructor>),
}
impl std::fmt::Debug for EmojiList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmojiListNotModified(v) => f.debug_tuple("EmojiListNotModified").field(v).finish(),
            Self::EmojiList(v) => f.debug_tuple("EmojiList").field(v).finish(),
        }
    }
}
impl crate::Serialize for EmojiList {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EmojiListNotModified(v) => v.serialize(out),
            Self::EmojiList(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for EmojiList {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x481eadfa => Ok(Self::EmojiListNotModified(Box::new(<crate::generated::types::EmojiListNotModifiedConstructor>::deserialize_depth(input, depth)?))),
            0x7a1e11d1 => Ok(Self::EmojiList(Box::new(<crate::generated::types::EmojiListConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `EmojiStatus` type.
#[derive(Clone, PartialEq)]
pub enum EmojiStatus {
    /// `emojiStatusEmpty`.
    EmojiStatusEmpty(Box<crate::generated::types::EmojiStatusEmptyConstructor>),
    /// `emojiStatus`.
    EmojiStatus(Box<crate::generated::types::EmojiStatusConstructor>),
    /// `emojiStatusCollectible`.
    EmojiStatusCollectible(Box<crate::generated::types::EmojiStatusCollectibleConstructor>),
    /// `inputEmojiStatusCollectible`.
    InputEmojiStatusCollectible(Box<crate::generated::types::InputEmojiStatusCollectibleConstructor>),
}
impl std::fmt::Debug for EmojiStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmojiStatusEmpty(v) => f.debug_tuple("EmojiStatusEmpty").field(v).finish(),
            Self::EmojiStatus(v) => f.debug_tuple("EmojiStatus").field(v).finish(),
            Self::EmojiStatusCollectible(v) => f.debug_tuple("EmojiStatusCollectible").field(v).finish(),
            Self::InputEmojiStatusCollectible(v) => f.debug_tuple("InputEmojiStatusCollectible").field(v).finish(),
        }
    }
}
impl crate::Serialize for EmojiStatus {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EmojiStatusEmpty(v) => v.serialize(out),
            Self::EmojiStatus(v) => v.serialize(out),
            Self::EmojiStatusCollectible(v) => v.serialize(out),
            Self::InputEmojiStatusCollectible(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for EmojiStatus {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x2de11aae => Ok(Self::EmojiStatusEmpty(Box::new(<crate::generated::types::EmojiStatusEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xe7ff068a => Ok(Self::EmojiStatus(Box::new(<crate::generated::types::EmojiStatusConstructor>::deserialize_depth(input, depth)?))),
            0x7184603b => Ok(Self::EmojiStatusCollectible(Box::new(<crate::generated::types::EmojiStatusCollectibleConstructor>::deserialize_depth(input, depth)?))),
            0x07141dbf => Ok(Self::InputEmojiStatusCollectible(Box::new(<crate::generated::types::InputEmojiStatusCollectibleConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `EmojiURL` type.
#[derive(Clone, PartialEq)]
pub enum EmojiURL {
    /// `emojiURL`.
    EmojiURL(Box<crate::generated::types::EmojiURLConstructor>),
}
impl std::fmt::Debug for EmojiURL {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmojiURL(v) => f.debug_tuple("EmojiURL").field(v).finish(),
        }
    }
}
impl crate::Serialize for EmojiURL {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EmojiURL(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::EmojiURL(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for EmojiURL {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xa575739d => Ok(Self::EmojiURL(Box::new(<crate::generated::types::EmojiURLConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::EmojiURL(Box::new(<crate::generated::types::EmojiURLConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `EncryptedChat` type.
#[derive(Clone, PartialEq)]
pub enum EncryptedChat {
    /// `encryptedChatEmpty`.
    EncryptedChatEmpty(Box<crate::generated::types::EncryptedChatEmptyConstructor>),
    /// `encryptedChatWaiting`.
    EncryptedChatWaiting(Box<crate::generated::types::EncryptedChatWaitingConstructor>),
    /// `encryptedChatRequested`.
    EncryptedChatRequested(Box<crate::generated::types::EncryptedChatRequestedConstructor>),
    /// `encryptedChat`.
    EncryptedChat(Box<crate::generated::types::EncryptedChatConstructor>),
    /// `encryptedChatDiscarded`.
    EncryptedChatDiscarded(Box<crate::generated::types::EncryptedChatDiscardedConstructor>),
}
impl std::fmt::Debug for EncryptedChat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EncryptedChatEmpty(v) => f.debug_tuple("EncryptedChatEmpty").field(v).finish(),
            Self::EncryptedChatWaiting(v) => f.debug_tuple("EncryptedChatWaiting").field(v).finish(),
            Self::EncryptedChatRequested(v) => f.debug_tuple("EncryptedChatRequested").field(v).finish(),
            Self::EncryptedChat(v) => f.debug_tuple("EncryptedChat").field(v).finish(),
            Self::EncryptedChatDiscarded(v) => f.debug_tuple("EncryptedChatDiscarded").field(v).finish(),
        }
    }
}
impl crate::Serialize for EncryptedChat {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EncryptedChatEmpty(v) => v.serialize(out),
            Self::EncryptedChatWaiting(v) => v.serialize(out),
            Self::EncryptedChatRequested(v) => v.serialize(out),
            Self::EncryptedChat(v) => v.serialize(out),
            Self::EncryptedChatDiscarded(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for EncryptedChat {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xab7ec0a0 => Ok(Self::EncryptedChatEmpty(Box::new(<crate::generated::types::EncryptedChatEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x66b25953 => Ok(Self::EncryptedChatWaiting(Box::new(<crate::generated::types::EncryptedChatWaitingConstructor>::deserialize_depth(input, depth)?))),
            0x48f1d94c => Ok(Self::EncryptedChatRequested(Box::new(<crate::generated::types::EncryptedChatRequestedConstructor>::deserialize_depth(input, depth)?))),
            0x61f0d4c7 => Ok(Self::EncryptedChat(Box::new(<crate::generated::types::EncryptedChatConstructor>::deserialize_depth(input, depth)?))),
            0x1e1c7c45 => Ok(Self::EncryptedChatDiscarded(Box::new(<crate::generated::types::EncryptedChatDiscardedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `EncryptedFile` type.
#[derive(Clone, PartialEq)]
pub enum EncryptedFile {
    /// `encryptedFileEmpty`.
    EncryptedFileEmpty(Box<crate::generated::types::EncryptedFileEmptyConstructor>),
    /// `encryptedFile`.
    EncryptedFile(Box<crate::generated::types::EncryptedFileConstructor>),
}
impl std::fmt::Debug for EncryptedFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EncryptedFileEmpty(v) => f.debug_tuple("EncryptedFileEmpty").field(v).finish(),
            Self::EncryptedFile(v) => f.debug_tuple("EncryptedFile").field(v).finish(),
        }
    }
}
impl crate::Serialize for EncryptedFile {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EncryptedFileEmpty(v) => v.serialize(out),
            Self::EncryptedFile(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for EncryptedFile {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc21f497e => Ok(Self::EncryptedFileEmpty(Box::new(<crate::generated::types::EncryptedFileEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xa8008cd8 => Ok(Self::EncryptedFile(Box::new(<crate::generated::types::EncryptedFileConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `EncryptedMessage` type.
#[derive(Clone, PartialEq)]
pub enum EncryptedMessage {
    /// `encryptedMessage`.
    EncryptedMessage(Box<crate::generated::types::EncryptedMessageConstructor>),
    /// `encryptedMessageService`.
    EncryptedMessageService(Box<crate::generated::types::EncryptedMessageServiceConstructor>),
}
impl std::fmt::Debug for EncryptedMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EncryptedMessage(v) => f.debug_tuple("EncryptedMessage").field(v).finish(),
            Self::EncryptedMessageService(v) => f.debug_tuple("EncryptedMessageService").field(v).finish(),
        }
    }
}
impl crate::Serialize for EncryptedMessage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::EncryptedMessage(v) => v.serialize(out),
            Self::EncryptedMessageService(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for EncryptedMessage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xed18c118 => Ok(Self::EncryptedMessage(Box::new(<crate::generated::types::EncryptedMessageConstructor>::deserialize_depth(input, depth)?))),
            0x23734b06 => Ok(Self::EncryptedMessageService(Box::new(<crate::generated::types::EncryptedMessageServiceConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `Error` type.
#[derive(Clone, PartialEq)]
pub enum Error {
    /// `error`.
    Error(Box<crate::generated::types::ErrorConstructor>),
}
impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Error(v) => f.debug_tuple("Error").field(v).finish(),
        }
    }
}
impl crate::Serialize for Error {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Error(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Error(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Error {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc4b9f9bb => Ok(Self::Error(Box::new(<crate::generated::types::ErrorConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Error(Box::new(<crate::generated::types::ErrorConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ExportedChatInvite` type.
#[derive(Clone, PartialEq)]
pub enum ExportedChatInvite {
    /// `chatInviteExported`.
    ChatInviteExported(Box<crate::generated::types::ChatInviteExportedConstructor>),
    /// `chatInvitePublicJoinRequests`.
    ChatInvitePublicJoinRequests(Box<crate::generated::types::ChatInvitePublicJoinRequestsConstructor>),
}
impl std::fmt::Debug for ExportedChatInvite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChatInviteExported(v) => f.debug_tuple("ChatInviteExported").field(v).finish(),
            Self::ChatInvitePublicJoinRequests(v) => f.debug_tuple("ChatInvitePublicJoinRequests").field(v).finish(),
        }
    }
}
impl crate::Serialize for ExportedChatInvite {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ChatInviteExported(v) => v.serialize(out),
            Self::ChatInvitePublicJoinRequests(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ExportedChatInvite {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xa22cbd96 => Ok(Self::ChatInviteExported(Box::new(<crate::generated::types::ChatInviteExportedConstructor>::deserialize_depth(input, depth)?))),
            0xed107ab7 => Ok(Self::ChatInvitePublicJoinRequests(Box::new(<crate::generated::types::ChatInvitePublicJoinRequestsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ExportedChatlistInvite` type.
#[derive(Clone, PartialEq)]
pub enum ExportedChatlistInvite {
    /// `exportedChatlistInvite`.
    ExportedChatlistInvite(Box<crate::generated::types::ExportedChatlistInviteConstructor>),
}
impl std::fmt::Debug for ExportedChatlistInvite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ExportedChatlistInvite(v) => f.debug_tuple("ExportedChatlistInvite").field(v).finish(),
        }
    }
}
impl crate::Serialize for ExportedChatlistInvite {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ExportedChatlistInvite(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ExportedChatlistInvite(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ExportedChatlistInvite {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x0c5181ac => Ok(Self::ExportedChatlistInvite(Box::new(<crate::generated::types::ExportedChatlistInviteConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ExportedChatlistInvite(Box::new(<crate::generated::types::ExportedChatlistInviteConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ExportedContactToken` type.
#[derive(Clone, PartialEq)]
pub enum ExportedContactToken {
    /// `exportedContactToken`.
    ExportedContactToken(Box<crate::generated::types::ExportedContactTokenConstructor>),
}
impl std::fmt::Debug for ExportedContactToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ExportedContactToken(v) => f.debug_tuple("ExportedContactToken").field(v).finish(),
        }
    }
}
impl crate::Serialize for ExportedContactToken {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ExportedContactToken(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ExportedContactToken(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ExportedContactToken {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x41bf109b => Ok(Self::ExportedContactToken(Box::new(<crate::generated::types::ExportedContactTokenConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ExportedContactToken(Box::new(<crate::generated::types::ExportedContactTokenConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ExportedMessageLink` type.
#[derive(Clone, PartialEq)]
pub enum ExportedMessageLink {
    /// `exportedMessageLink`.
    ExportedMessageLink(Box<crate::generated::types::ExportedMessageLinkConstructor>),
}
impl std::fmt::Debug for ExportedMessageLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ExportedMessageLink(v) => f.debug_tuple("ExportedMessageLink").field(v).finish(),
        }
    }
}
impl crate::Serialize for ExportedMessageLink {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ExportedMessageLink(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ExportedMessageLink(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ExportedMessageLink {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5dab1af4 => Ok(Self::ExportedMessageLink(Box::new(<crate::generated::types::ExportedMessageLinkConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ExportedMessageLink(Box::new(<crate::generated::types::ExportedMessageLinkConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ExportedStoryLink` type.
#[derive(Clone, PartialEq)]
pub enum ExportedStoryLink {
    /// `exportedStoryLink`.
    ExportedStoryLink(Box<crate::generated::types::ExportedStoryLinkConstructor>),
}
impl std::fmt::Debug for ExportedStoryLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ExportedStoryLink(v) => f.debug_tuple("ExportedStoryLink").field(v).finish(),
        }
    }
}
impl crate::Serialize for ExportedStoryLink {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ExportedStoryLink(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ExportedStoryLink(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ExportedStoryLink {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3fc9053b => Ok(Self::ExportedStoryLink(Box::new(<crate::generated::types::ExportedStoryLinkConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ExportedStoryLink(Box::new(<crate::generated::types::ExportedStoryLinkConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `FactCheck` type.
#[derive(Clone, PartialEq)]
pub enum FactCheck {
    /// `factCheck`.
    FactCheck(Box<crate::generated::types::FactCheckConstructor>),
}
impl std::fmt::Debug for FactCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FactCheck(v) => f.debug_tuple("FactCheck").field(v).finish(),
        }
    }
}
impl crate::Serialize for FactCheck {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::FactCheck(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::FactCheck(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for FactCheck {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb89bfccf => Ok(Self::FactCheck(Box::new(<crate::generated::types::FactCheckConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::FactCheck(Box::new(<crate::generated::types::FactCheckConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `FileHash` type.
#[derive(Clone, PartialEq)]
pub enum FileHash {
    /// `fileHash`.
    FileHash(Box<crate::generated::types::FileHashConstructor>),
}
impl std::fmt::Debug for FileHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FileHash(v) => f.debug_tuple("FileHash").field(v).finish(),
        }
    }
}
impl crate::Serialize for FileHash {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::FileHash(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::FileHash(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for FileHash {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xf39b035c => Ok(Self::FileHash(Box::new(<crate::generated::types::FileHashConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::FileHash(Box::new(<crate::generated::types::FileHashConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Folder` type.
#[derive(Clone, PartialEq)]
pub enum Folder {
    /// `folder`.
    Folder(Box<crate::generated::types::FolderConstructor>),
}
impl std::fmt::Debug for Folder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Folder(v) => f.debug_tuple("Folder").field(v).finish(),
        }
    }
}
impl crate::Serialize for Folder {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Folder(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Folder(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Folder {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xff544e65 => Ok(Self::Folder(Box::new(<crate::generated::types::FolderConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Folder(Box::new(<crate::generated::types::FolderConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `FolderPeer` type.
#[derive(Clone, PartialEq)]
pub enum FolderPeer {
    /// `folderPeer`.
    FolderPeer(Box<crate::generated::types::FolderPeerConstructor>),
}
impl std::fmt::Debug for FolderPeer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FolderPeer(v) => f.debug_tuple("FolderPeer").field(v).finish(),
        }
    }
}
impl crate::Serialize for FolderPeer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::FolderPeer(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::FolderPeer(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for FolderPeer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe9baa668 => Ok(Self::FolderPeer(Box::new(<crate::generated::types::FolderPeerConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::FolderPeer(Box::new(<crate::generated::types::FolderPeerConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ForumTopic` type.
#[derive(Clone, PartialEq)]
pub enum ForumTopic {
    /// `forumTopicDeleted`.
    ForumTopicDeleted(Box<crate::generated::types::ForumTopicDeletedConstructor>),
    /// `forumTopic`.
    ForumTopic(Box<crate::generated::types::ForumTopicConstructor>),
}
impl std::fmt::Debug for ForumTopic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ForumTopicDeleted(v) => f.debug_tuple("ForumTopicDeleted").field(v).finish(),
            Self::ForumTopic(v) => f.debug_tuple("ForumTopic").field(v).finish(),
        }
    }
}
impl crate::Serialize for ForumTopic {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ForumTopicDeleted(v) => v.serialize(out),
            Self::ForumTopic(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ForumTopic {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x023f109b => Ok(Self::ForumTopicDeleted(Box::new(<crate::generated::types::ForumTopicDeletedConstructor>::deserialize_depth(input, depth)?))),
            0xfcdad815 => Ok(Self::ForumTopic(Box::new(<crate::generated::types::ForumTopicConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `FoundStory` type.
#[derive(Clone, PartialEq)]
pub enum FoundStory {
    /// `foundStory`.
    FoundStory(Box<crate::generated::types::FoundStoryConstructor>),
}
impl std::fmt::Debug for FoundStory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FoundStory(v) => f.debug_tuple("FoundStory").field(v).finish(),
        }
    }
}
impl crate::Serialize for FoundStory {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::FoundStory(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::FoundStory(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for FoundStory {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe87acbc0 => Ok(Self::FoundStory(Box::new(<crate::generated::types::FoundStoryConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::FoundStory(Box::new(<crate::generated::types::FoundStoryConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Game` type.
#[derive(Clone, PartialEq)]
pub enum Game {
    /// `game`.
    Game(Box<crate::generated::types::GameConstructor>),
}
impl std::fmt::Debug for Game {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Game(v) => f.debug_tuple("Game").field(v).finish(),
        }
    }
}
impl crate::Serialize for Game {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Game(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Game(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Game {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xbdf9653b => Ok(Self::Game(Box::new(<crate::generated::types::GameConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Game(Box::new(<crate::generated::types::GameConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `GeoPoint` type.
#[derive(Clone, PartialEq)]
pub enum GeoPoint {
    /// `geoPointEmpty`.
    GeoPointEmpty(Box<crate::generated::types::GeoPointEmptyConstructor>),
    /// `geoPoint`.
    GeoPoint(Box<crate::generated::types::GeoPointConstructor>),
}
impl std::fmt::Debug for GeoPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GeoPointEmpty(v) => f.debug_tuple("GeoPointEmpty").field(v).finish(),
            Self::GeoPoint(v) => f.debug_tuple("GeoPoint").field(v).finish(),
        }
    }
}
impl crate::Serialize for GeoPoint {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::GeoPointEmpty(v) => v.serialize(out),
            Self::GeoPoint(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for GeoPoint {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1117dd5f => Ok(Self::GeoPointEmpty(Box::new(<crate::generated::types::GeoPointEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xb2a2f663 => Ok(Self::GeoPoint(Box::new(<crate::generated::types::GeoPointConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `GeoPointAddress` type.
#[derive(Clone, PartialEq)]
pub enum GeoPointAddress {
    /// `geoPointAddress`.
    GeoPointAddress(Box<crate::generated::types::GeoPointAddressConstructor>),
}
impl std::fmt::Debug for GeoPointAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GeoPointAddress(v) => f.debug_tuple("GeoPointAddress").field(v).finish(),
        }
    }
}
impl crate::Serialize for GeoPointAddress {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::GeoPointAddress(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::GeoPointAddress(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for GeoPointAddress {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xde4c5d93 => Ok(Self::GeoPointAddress(Box::new(<crate::generated::types::GeoPointAddressConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::GeoPointAddress(Box::new(<crate::generated::types::GeoPointAddressConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `GlobalPrivacySettings` type.
#[derive(Clone, PartialEq)]
pub enum GlobalPrivacySettings {
    /// `globalPrivacySettings`.
    GlobalPrivacySettings(Box<crate::generated::types::GlobalPrivacySettingsConstructor>),
}
impl std::fmt::Debug for GlobalPrivacySettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GlobalPrivacySettings(v) => f.debug_tuple("GlobalPrivacySettings").field(v).finish(),
        }
    }
}
impl crate::Serialize for GlobalPrivacySettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::GlobalPrivacySettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::GlobalPrivacySettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for GlobalPrivacySettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xfe41b34f => Ok(Self::GlobalPrivacySettings(Box::new(<crate::generated::types::GlobalPrivacySettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::GlobalPrivacySettings(Box::new(<crate::generated::types::GlobalPrivacySettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `GroupCall` type.
#[derive(Clone, PartialEq)]
pub enum GroupCall {
    /// `groupCallDiscarded`.
    GroupCallDiscarded(Box<crate::generated::types::GroupCallDiscardedConstructor>),
    /// `groupCall`.
    GroupCall(Box<crate::generated::types::GroupCallConstructor>),
}
impl std::fmt::Debug for GroupCall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GroupCallDiscarded(v) => f.debug_tuple("GroupCallDiscarded").field(v).finish(),
            Self::GroupCall(v) => f.debug_tuple("GroupCall").field(v).finish(),
        }
    }
}
impl crate::Serialize for GroupCall {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::GroupCallDiscarded(v) => v.serialize(out),
            Self::GroupCall(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for GroupCall {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x7780bcb4 => Ok(Self::GroupCallDiscarded(Box::new(<crate::generated::types::GroupCallDiscardedConstructor>::deserialize_depth(input, depth)?))),
            0xefb2b617 => Ok(Self::GroupCall(Box::new(<crate::generated::types::GroupCallConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `GroupCallDonor` type.
#[derive(Clone, PartialEq)]
pub enum GroupCallDonor {
    /// `groupCallDonor`.
    GroupCallDonor(Box<crate::generated::types::GroupCallDonorConstructor>),
}
impl std::fmt::Debug for GroupCallDonor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GroupCallDonor(v) => f.debug_tuple("GroupCallDonor").field(v).finish(),
        }
    }
}
impl crate::Serialize for GroupCallDonor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::GroupCallDonor(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::GroupCallDonor(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for GroupCallDonor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xee430c85 => Ok(Self::GroupCallDonor(Box::new(<crate::generated::types::GroupCallDonorConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::GroupCallDonor(Box::new(<crate::generated::types::GroupCallDonorConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `GroupCallMessage` type.
#[derive(Clone, PartialEq)]
pub enum GroupCallMessage {
    /// `groupCallMessage`.
    GroupCallMessage(Box<crate::generated::types::GroupCallMessageConstructor>),
}
impl std::fmt::Debug for GroupCallMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GroupCallMessage(v) => f.debug_tuple("GroupCallMessage").field(v).finish(),
        }
    }
}
impl crate::Serialize for GroupCallMessage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::GroupCallMessage(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::GroupCallMessage(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for GroupCallMessage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1a8afc7e => Ok(Self::GroupCallMessage(Box::new(<crate::generated::types::GroupCallMessageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::GroupCallMessage(Box::new(<crate::generated::types::GroupCallMessageConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `GroupCallParticipant` type.
#[derive(Clone, PartialEq)]
pub enum GroupCallParticipant {
    /// `groupCallParticipant`.
    GroupCallParticipant(Box<crate::generated::types::GroupCallParticipantConstructor>),
}
impl std::fmt::Debug for GroupCallParticipant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GroupCallParticipant(v) => f.debug_tuple("GroupCallParticipant").field(v).finish(),
        }
    }
}
impl crate::Serialize for GroupCallParticipant {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::GroupCallParticipant(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::GroupCallParticipant(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for GroupCallParticipant {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x2a3dc7ac => Ok(Self::GroupCallParticipant(Box::new(<crate::generated::types::GroupCallParticipantConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::GroupCallParticipant(Box::new(<crate::generated::types::GroupCallParticipantConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `GroupCallParticipantVideo` type.
#[derive(Clone, PartialEq)]
pub enum GroupCallParticipantVideo {
    /// `groupCallParticipantVideo`.
    GroupCallParticipantVideo(Box<crate::generated::types::GroupCallParticipantVideoConstructor>),
}
impl std::fmt::Debug for GroupCallParticipantVideo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GroupCallParticipantVideo(v) => f.debug_tuple("GroupCallParticipantVideo").field(v).finish(),
        }
    }
}
impl crate::Serialize for GroupCallParticipantVideo {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::GroupCallParticipantVideo(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::GroupCallParticipantVideo(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for GroupCallParticipantVideo {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x67753ac8 => Ok(Self::GroupCallParticipantVideo(Box::new(<crate::generated::types::GroupCallParticipantVideoConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::GroupCallParticipantVideo(Box::new(<crate::generated::types::GroupCallParticipantVideoConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `GroupCallParticipantVideoSourceGroup` type.
#[derive(Clone, PartialEq)]
pub enum GroupCallParticipantVideoSourceGroup {
    /// `groupCallParticipantVideoSourceGroup`.
    GroupCallParticipantVideoSourceGroup(Box<crate::generated::types::GroupCallParticipantVideoSourceGroupConstructor>),
}
impl std::fmt::Debug for GroupCallParticipantVideoSourceGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GroupCallParticipantVideoSourceGroup(v) => f.debug_tuple("GroupCallParticipantVideoSourceGroup").field(v).finish(),
        }
    }
}
impl crate::Serialize for GroupCallParticipantVideoSourceGroup {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::GroupCallParticipantVideoSourceGroup(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::GroupCallParticipantVideoSourceGroup(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for GroupCallParticipantVideoSourceGroup {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xdcb118b7 => Ok(Self::GroupCallParticipantVideoSourceGroup(Box::new(<crate::generated::types::GroupCallParticipantVideoSourceGroupConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::GroupCallParticipantVideoSourceGroup(Box::new(<crate::generated::types::GroupCallParticipantVideoSourceGroupConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `GroupCallStreamChannel` type.
#[derive(Clone, PartialEq)]
pub enum GroupCallStreamChannel {
    /// `groupCallStreamChannel`.
    GroupCallStreamChannel(Box<crate::generated::types::GroupCallStreamChannelConstructor>),
}
impl std::fmt::Debug for GroupCallStreamChannel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GroupCallStreamChannel(v) => f.debug_tuple("GroupCallStreamChannel").field(v).finish(),
        }
    }
}
impl crate::Serialize for GroupCallStreamChannel {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::GroupCallStreamChannel(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::GroupCallStreamChannel(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for GroupCallStreamChannel {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x80eb48af => Ok(Self::GroupCallStreamChannel(Box::new(<crate::generated::types::GroupCallStreamChannelConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::GroupCallStreamChannel(Box::new(<crate::generated::types::GroupCallStreamChannelConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `HighScore` type.
#[derive(Clone, PartialEq)]
pub enum HighScore {
    /// `highScore`.
    HighScore(Box<crate::generated::types::HighScoreConstructor>),
}
impl std::fmt::Debug for HighScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HighScore(v) => f.debug_tuple("HighScore").field(v).finish(),
        }
    }
}
impl crate::Serialize for HighScore {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::HighScore(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::HighScore(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for HighScore {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x73a379eb => Ok(Self::HighScore(Box::new(<crate::generated::types::HighScoreConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::HighScore(Box::new(<crate::generated::types::HighScoreConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ImportedContact` type.
#[derive(Clone, PartialEq)]
pub enum ImportedContact {
    /// `importedContact`.
    ImportedContact(Box<crate::generated::types::ImportedContactConstructor>),
}
impl std::fmt::Debug for ImportedContact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ImportedContact(v) => f.debug_tuple("ImportedContact").field(v).finish(),
        }
    }
}
impl crate::Serialize for ImportedContact {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ImportedContact(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ImportedContact(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ImportedContact {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc13e3c50 => Ok(Self::ImportedContact(Box::new(<crate::generated::types::ImportedContactConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ImportedContact(Box::new(<crate::generated::types::ImportedContactConstructor>::deserialize_bare(input, depth)?)))
    }
}
