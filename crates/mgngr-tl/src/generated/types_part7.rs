/// `StarGiftAttributeRarity` type.
#[derive(Clone, PartialEq)]
pub enum StarGiftAttributeRarity {
    /// `starGiftAttributeRarity`.
    StarGiftAttributeRarity(Box<crate::generated::types::StarGiftAttributeRarityConstructor>),
    /// `starGiftAttributeRarityUncommon`.
    StarGiftAttributeRarityUncommon(Box<crate::generated::types::StarGiftAttributeRarityUncommonConstructor>),
    /// `starGiftAttributeRarityRare`.
    StarGiftAttributeRarityRare(Box<crate::generated::types::StarGiftAttributeRarityRareConstructor>),
    /// `starGiftAttributeRarityEpic`.
    StarGiftAttributeRarityEpic(Box<crate::generated::types::StarGiftAttributeRarityEpicConstructor>),
    /// `starGiftAttributeRarityLegendary`.
    StarGiftAttributeRarityLegendary(Box<crate::generated::types::StarGiftAttributeRarityLegendaryConstructor>),
}
impl std::fmt::Debug for StarGiftAttributeRarity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarGiftAttributeRarity(v) => f.debug_tuple("StarGiftAttributeRarity").field(v).finish(),
            Self::StarGiftAttributeRarityUncommon(v) => f.debug_tuple("StarGiftAttributeRarityUncommon").field(v).finish(),
            Self::StarGiftAttributeRarityRare(v) => f.debug_tuple("StarGiftAttributeRarityRare").field(v).finish(),
            Self::StarGiftAttributeRarityEpic(v) => f.debug_tuple("StarGiftAttributeRarityEpic").field(v).finish(),
            Self::StarGiftAttributeRarityLegendary(v) => f.debug_tuple("StarGiftAttributeRarityLegendary").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarGiftAttributeRarity {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftAttributeRarity(v) => v.serialize(out),
            Self::StarGiftAttributeRarityUncommon(v) => v.serialize(out),
            Self::StarGiftAttributeRarityRare(v) => v.serialize(out),
            Self::StarGiftAttributeRarityEpic(v) => v.serialize(out),
            Self::StarGiftAttributeRarityLegendary(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StarGiftAttributeRarity {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x36437737 => Ok(Self::StarGiftAttributeRarity(Box::new(<crate::generated::types::StarGiftAttributeRarityConstructor>::deserialize_depth(input, depth)?))),
            0xdbce6389 => Ok(Self::StarGiftAttributeRarityUncommon(Box::new(<crate::generated::types::StarGiftAttributeRarityUncommonConstructor>::deserialize_depth(input, depth)?))),
            0xf08d516b => Ok(Self::StarGiftAttributeRarityRare(Box::new(<crate::generated::types::StarGiftAttributeRarityRareConstructor>::deserialize_depth(input, depth)?))),
            0x78fbf3a8 => Ok(Self::StarGiftAttributeRarityEpic(Box::new(<crate::generated::types::StarGiftAttributeRarityEpicConstructor>::deserialize_depth(input, depth)?))),
            0xcef7e7a8 => Ok(Self::StarGiftAttributeRarityLegendary(Box::new(<crate::generated::types::StarGiftAttributeRarityLegendaryConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StarGiftAuctionAcquiredGift` type.
#[derive(Clone, PartialEq)]
pub enum StarGiftAuctionAcquiredGift {
    /// `starGiftAuctionAcquiredGift`.
    StarGiftAuctionAcquiredGift(Box<crate::generated::types::StarGiftAuctionAcquiredGiftConstructor>),
}
impl std::fmt::Debug for StarGiftAuctionAcquiredGift {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarGiftAuctionAcquiredGift(v) => f.debug_tuple("StarGiftAuctionAcquiredGift").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarGiftAuctionAcquiredGift {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftAuctionAcquiredGift(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarGiftAuctionAcquiredGift(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarGiftAuctionAcquiredGift {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x42b00348 => Ok(Self::StarGiftAuctionAcquiredGift(Box::new(<crate::generated::types::StarGiftAuctionAcquiredGiftConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarGiftAuctionAcquiredGift(Box::new(<crate::generated::types::StarGiftAuctionAcquiredGiftConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarGiftAuctionRound` type.
#[derive(Clone, PartialEq)]
pub enum StarGiftAuctionRound {
    /// `starGiftAuctionRound`.
    StarGiftAuctionRound(Box<crate::generated::types::StarGiftAuctionRoundConstructor>),
    /// `starGiftAuctionRoundExtendable`.
    StarGiftAuctionRoundExtendable(Box<crate::generated::types::StarGiftAuctionRoundExtendableConstructor>),
}
impl std::fmt::Debug for StarGiftAuctionRound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarGiftAuctionRound(v) => f.debug_tuple("StarGiftAuctionRound").field(v).finish(),
            Self::StarGiftAuctionRoundExtendable(v) => f.debug_tuple("StarGiftAuctionRoundExtendable").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarGiftAuctionRound {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftAuctionRound(v) => v.serialize(out),
            Self::StarGiftAuctionRoundExtendable(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StarGiftAuctionRound {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3aae0528 => Ok(Self::StarGiftAuctionRound(Box::new(<crate::generated::types::StarGiftAuctionRoundConstructor>::deserialize_depth(input, depth)?))),
            0x0aa021e5 => Ok(Self::StarGiftAuctionRoundExtendable(Box::new(<crate::generated::types::StarGiftAuctionRoundExtendableConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StarGiftAuctionState` type.
#[derive(Clone, PartialEq)]
pub enum StarGiftAuctionState {
    /// `starGiftAuctionStateNotModified`.
    StarGiftAuctionStateNotModified(Box<crate::generated::types::StarGiftAuctionStateNotModifiedConstructor>),
    /// `starGiftAuctionState`.
    StarGiftAuctionState(Box<crate::generated::types::StarGiftAuctionStateConstructor>),
    /// `starGiftAuctionStateFinished`.
    StarGiftAuctionStateFinished(Box<crate::generated::types::StarGiftAuctionStateFinishedConstructor>),
}
impl std::fmt::Debug for StarGiftAuctionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarGiftAuctionStateNotModified(v) => f.debug_tuple("StarGiftAuctionStateNotModified").field(v).finish(),
            Self::StarGiftAuctionState(v) => f.debug_tuple("StarGiftAuctionState").field(v).finish(),
            Self::StarGiftAuctionStateFinished(v) => f.debug_tuple("StarGiftAuctionStateFinished").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarGiftAuctionState {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftAuctionStateNotModified(v) => v.serialize(out),
            Self::StarGiftAuctionState(v) => v.serialize(out),
            Self::StarGiftAuctionStateFinished(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StarGiftAuctionState {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xfe333952 => Ok(Self::StarGiftAuctionStateNotModified(Box::new(<crate::generated::types::StarGiftAuctionStateNotModifiedConstructor>::deserialize_depth(input, depth)?))),
            0x771a4e66 => Ok(Self::StarGiftAuctionState(Box::new(<crate::generated::types::StarGiftAuctionStateConstructor>::deserialize_depth(input, depth)?))),
            0x972dabbf => Ok(Self::StarGiftAuctionStateFinished(Box::new(<crate::generated::types::StarGiftAuctionStateFinishedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StarGiftAuctionUserState` type.
#[derive(Clone, PartialEq)]
pub enum StarGiftAuctionUserState {
    /// `starGiftAuctionUserState`.
    StarGiftAuctionUserState(Box<crate::generated::types::StarGiftAuctionUserStateConstructor>),
}
impl std::fmt::Debug for StarGiftAuctionUserState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarGiftAuctionUserState(v) => f.debug_tuple("StarGiftAuctionUserState").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarGiftAuctionUserState {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftAuctionUserState(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarGiftAuctionUserState(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarGiftAuctionUserState {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x2eeed1c4 => Ok(Self::StarGiftAuctionUserState(Box::new(<crate::generated::types::StarGiftAuctionUserStateConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarGiftAuctionUserState(Box::new(<crate::generated::types::StarGiftAuctionUserStateConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarGiftBackground` type.
#[derive(Clone, PartialEq)]
pub enum StarGiftBackground {
    /// `starGiftBackground`.
    StarGiftBackground(Box<crate::generated::types::StarGiftBackgroundConstructor>),
}
impl std::fmt::Debug for StarGiftBackground {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarGiftBackground(v) => f.debug_tuple("StarGiftBackground").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarGiftBackground {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftBackground(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarGiftBackground(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarGiftBackground {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xaff56398 => Ok(Self::StarGiftBackground(Box::new(<crate::generated::types::StarGiftBackgroundConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarGiftBackground(Box::new(<crate::generated::types::StarGiftBackgroundConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarGiftCollection` type.
#[derive(Clone, PartialEq)]
pub enum StarGiftCollection {
    /// `starGiftCollection`.
    StarGiftCollection(Box<crate::generated::types::StarGiftCollectionConstructor>),
}
impl std::fmt::Debug for StarGiftCollection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarGiftCollection(v) => f.debug_tuple("StarGiftCollection").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarGiftCollection {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftCollection(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarGiftCollection(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarGiftCollection {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x9d6b13b0 => Ok(Self::StarGiftCollection(Box::new(<crate::generated::types::StarGiftCollectionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarGiftCollection(Box::new(<crate::generated::types::StarGiftCollectionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarGiftUpgradePrice` type.
#[derive(Clone, PartialEq)]
pub enum StarGiftUpgradePrice {
    /// `starGiftUpgradePrice`.
    StarGiftUpgradePrice(Box<crate::generated::types::StarGiftUpgradePriceConstructor>),
}
impl std::fmt::Debug for StarGiftUpgradePrice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarGiftUpgradePrice(v) => f.debug_tuple("StarGiftUpgradePrice").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarGiftUpgradePrice {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftUpgradePrice(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarGiftUpgradePrice(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarGiftUpgradePrice {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x99ea331d => Ok(Self::StarGiftUpgradePrice(Box::new(<crate::generated::types::StarGiftUpgradePriceConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarGiftUpgradePrice(Box::new(<crate::generated::types::StarGiftUpgradePriceConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarRefProgram` type.
#[derive(Clone, PartialEq)]
pub enum StarRefProgram {
    /// `starRefProgram`.
    StarRefProgram(Box<crate::generated::types::StarRefProgramConstructor>),
}
impl std::fmt::Debug for StarRefProgram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarRefProgram(v) => f.debug_tuple("StarRefProgram").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarRefProgram {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarRefProgram(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarRefProgram(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarRefProgram {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xdd0c66f2 => Ok(Self::StarRefProgram(Box::new(<crate::generated::types::StarRefProgramConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarRefProgram(Box::new(<crate::generated::types::StarRefProgramConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarsAmount` type.
#[derive(Clone, PartialEq)]
pub enum StarsAmount {
    /// `starsAmount`.
    StarsAmount(Box<crate::generated::types::StarsAmountConstructor>),
    /// `starsTonAmount`.
    StarsTonAmount(Box<crate::generated::types::StarsTonAmountConstructor>),
}
impl std::fmt::Debug for StarsAmount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarsAmount(v) => f.debug_tuple("StarsAmount").field(v).finish(),
            Self::StarsTonAmount(v) => f.debug_tuple("StarsTonAmount").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarsAmount {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarsAmount(v) => v.serialize(out),
            Self::StarsTonAmount(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StarsAmount {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xbbb6b4a3 => Ok(Self::StarsAmount(Box::new(<crate::generated::types::StarsAmountConstructor>::deserialize_depth(input, depth)?))),
            0x74aee3e0 => Ok(Self::StarsTonAmount(Box::new(<crate::generated::types::StarsTonAmountConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StarsGiftOption` type.
#[derive(Clone, PartialEq)]
pub enum StarsGiftOption {
    /// `starsGiftOption`.
    StarsGiftOption(Box<crate::generated::types::StarsGiftOptionConstructor>),
}
impl std::fmt::Debug for StarsGiftOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarsGiftOption(v) => f.debug_tuple("StarsGiftOption").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarsGiftOption {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarsGiftOption(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarsGiftOption(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarsGiftOption {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5e0589f1 => Ok(Self::StarsGiftOption(Box::new(<crate::generated::types::StarsGiftOptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarsGiftOption(Box::new(<crate::generated::types::StarsGiftOptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarsGiveawayOption` type.
#[derive(Clone, PartialEq)]
pub enum StarsGiveawayOption {
    /// `starsGiveawayOption`.
    StarsGiveawayOption(Box<crate::generated::types::StarsGiveawayOptionConstructor>),
}
impl std::fmt::Debug for StarsGiveawayOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarsGiveawayOption(v) => f.debug_tuple("StarsGiveawayOption").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarsGiveawayOption {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarsGiveawayOption(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarsGiveawayOption(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarsGiveawayOption {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x94ce852a => Ok(Self::StarsGiveawayOption(Box::new(<crate::generated::types::StarsGiveawayOptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarsGiveawayOption(Box::new(<crate::generated::types::StarsGiveawayOptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarsGiveawayWinnersOption` type.
#[derive(Clone, PartialEq)]
pub enum StarsGiveawayWinnersOption {
    /// `starsGiveawayWinnersOption`.
    StarsGiveawayWinnersOption(Box<crate::generated::types::StarsGiveawayWinnersOptionConstructor>),
}
impl std::fmt::Debug for StarsGiveawayWinnersOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarsGiveawayWinnersOption(v) => f.debug_tuple("StarsGiveawayWinnersOption").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarsGiveawayWinnersOption {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarsGiveawayWinnersOption(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarsGiveawayWinnersOption(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarsGiveawayWinnersOption {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x54236209 => Ok(Self::StarsGiveawayWinnersOption(Box::new(<crate::generated::types::StarsGiveawayWinnersOptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarsGiveawayWinnersOption(Box::new(<crate::generated::types::StarsGiveawayWinnersOptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarsRating` type.
#[derive(Clone, PartialEq)]
pub enum StarsRating {
    /// `starsRating`.
    StarsRating(Box<crate::generated::types::StarsRatingConstructor>),
}
impl std::fmt::Debug for StarsRating {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarsRating(v) => f.debug_tuple("StarsRating").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarsRating {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarsRating(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarsRating(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarsRating {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1b0e4f07 => Ok(Self::StarsRating(Box::new(<crate::generated::types::StarsRatingConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarsRating(Box::new(<crate::generated::types::StarsRatingConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarsRevenueStatus` type.
#[derive(Clone, PartialEq)]
pub enum StarsRevenueStatus {
    /// `starsRevenueStatus`.
    StarsRevenueStatus(Box<crate::generated::types::StarsRevenueStatusConstructor>),
}
impl std::fmt::Debug for StarsRevenueStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarsRevenueStatus(v) => f.debug_tuple("StarsRevenueStatus").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarsRevenueStatus {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarsRevenueStatus(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarsRevenueStatus(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarsRevenueStatus {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xfebe5491 => Ok(Self::StarsRevenueStatus(Box::new(<crate::generated::types::StarsRevenueStatusConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarsRevenueStatus(Box::new(<crate::generated::types::StarsRevenueStatusConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarsSubscription` type.
#[derive(Clone, PartialEq)]
pub enum StarsSubscription {
    /// `starsSubscription`.
    StarsSubscription(Box<crate::generated::types::StarsSubscriptionConstructor>),
}
impl std::fmt::Debug for StarsSubscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarsSubscription(v) => f.debug_tuple("StarsSubscription").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarsSubscription {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarsSubscription(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarsSubscription(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarsSubscription {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x2e6eab1a => Ok(Self::StarsSubscription(Box::new(<crate::generated::types::StarsSubscriptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarsSubscription(Box::new(<crate::generated::types::StarsSubscriptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarsSubscriptionPricing` type.
#[derive(Clone, PartialEq)]
pub enum StarsSubscriptionPricing {
    /// `starsSubscriptionPricing`.
    StarsSubscriptionPricing(Box<crate::generated::types::StarsSubscriptionPricingConstructor>),
}
impl std::fmt::Debug for StarsSubscriptionPricing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarsSubscriptionPricing(v) => f.debug_tuple("StarsSubscriptionPricing").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarsSubscriptionPricing {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarsSubscriptionPricing(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarsSubscriptionPricing(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarsSubscriptionPricing {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x05416d58 => Ok(Self::StarsSubscriptionPricing(Box::new(<crate::generated::types::StarsSubscriptionPricingConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarsSubscriptionPricing(Box::new(<crate::generated::types::StarsSubscriptionPricingConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarsTopupOption` type.
#[derive(Clone, PartialEq)]
pub enum StarsTopupOption {
    /// `starsTopupOption`.
    StarsTopupOption(Box<crate::generated::types::StarsTopupOptionConstructor>),
}
impl std::fmt::Debug for StarsTopupOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarsTopupOption(v) => f.debug_tuple("StarsTopupOption").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarsTopupOption {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarsTopupOption(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarsTopupOption(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarsTopupOption {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x0bd915c0 => Ok(Self::StarsTopupOption(Box::new(<crate::generated::types::StarsTopupOptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarsTopupOption(Box::new(<crate::generated::types::StarsTopupOptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarsTransaction` type.
#[derive(Clone, PartialEq)]
pub enum StarsTransaction {
    /// `starsTransaction`.
    StarsTransaction(Box<crate::generated::types::StarsTransactionConstructor>),
}
impl std::fmt::Debug for StarsTransaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarsTransaction(v) => f.debug_tuple("StarsTransaction").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarsTransaction {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarsTransaction(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarsTransaction(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarsTransaction {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x13659eb0 => Ok(Self::StarsTransaction(Box::new(<crate::generated::types::StarsTransactionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarsTransaction(Box::new(<crate::generated::types::StarsTransactionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarsTransactionPeer` type.
#[derive(Clone, PartialEq)]
pub enum StarsTransactionPeer {
    /// `starsTransactionPeerUnsupported`.
    StarsTransactionPeerUnsupported(Box<crate::generated::types::StarsTransactionPeerUnsupportedConstructor>),
    /// `starsTransactionPeerAppStore`.
    StarsTransactionPeerAppStore(Box<crate::generated::types::StarsTransactionPeerAppStoreConstructor>),
    /// `starsTransactionPeerPlayMarket`.
    StarsTransactionPeerPlayMarket(Box<crate::generated::types::StarsTransactionPeerPlayMarketConstructor>),
    /// `starsTransactionPeerPremiumBot`.
    StarsTransactionPeerPremiumBot(Box<crate::generated::types::StarsTransactionPeerPremiumBotConstructor>),
    /// `starsTransactionPeerFragment`.
    StarsTransactionPeerFragment(Box<crate::generated::types::StarsTransactionPeerFragmentConstructor>),
    /// `starsTransactionPeer`.
    StarsTransactionPeer(Box<crate::generated::types::StarsTransactionPeerConstructor>),
    /// `starsTransactionPeerAds`.
    StarsTransactionPeerAds(Box<crate::generated::types::StarsTransactionPeerAdsConstructor>),
    /// `starsTransactionPeerAPI`.
    StarsTransactionPeerAPI(Box<crate::generated::types::StarsTransactionPeerAPIConstructor>),
}
impl std::fmt::Debug for StarsTransactionPeer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StarsTransactionPeerUnsupported(v) => f.debug_tuple("StarsTransactionPeerUnsupported").field(v).finish(),
            Self::StarsTransactionPeerAppStore(v) => f.debug_tuple("StarsTransactionPeerAppStore").field(v).finish(),
            Self::StarsTransactionPeerPlayMarket(v) => f.debug_tuple("StarsTransactionPeerPlayMarket").field(v).finish(),
            Self::StarsTransactionPeerPremiumBot(v) => f.debug_tuple("StarsTransactionPeerPremiumBot").field(v).finish(),
            Self::StarsTransactionPeerFragment(v) => f.debug_tuple("StarsTransactionPeerFragment").field(v).finish(),
            Self::StarsTransactionPeer(v) => f.debug_tuple("StarsTransactionPeer").field(v).finish(),
            Self::StarsTransactionPeerAds(v) => f.debug_tuple("StarsTransactionPeerAds").field(v).finish(),
            Self::StarsTransactionPeerAPI(v) => f.debug_tuple("StarsTransactionPeerAPI").field(v).finish(),
        }
    }
}
impl crate::Serialize for StarsTransactionPeer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarsTransactionPeerUnsupported(v) => v.serialize(out),
            Self::StarsTransactionPeerAppStore(v) => v.serialize(out),
            Self::StarsTransactionPeerPlayMarket(v) => v.serialize(out),
            Self::StarsTransactionPeerPremiumBot(v) => v.serialize(out),
            Self::StarsTransactionPeerFragment(v) => v.serialize(out),
            Self::StarsTransactionPeer(v) => v.serialize(out),
            Self::StarsTransactionPeerAds(v) => v.serialize(out),
            Self::StarsTransactionPeerAPI(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StarsTransactionPeer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x95f2bfe4 => Ok(Self::StarsTransactionPeerUnsupported(Box::new(<crate::generated::types::StarsTransactionPeerUnsupportedConstructor>::deserialize_depth(input, depth)?))),
            0xb457b375 => Ok(Self::StarsTransactionPeerAppStore(Box::new(<crate::generated::types::StarsTransactionPeerAppStoreConstructor>::deserialize_depth(input, depth)?))),
            0x7b560a0b => Ok(Self::StarsTransactionPeerPlayMarket(Box::new(<crate::generated::types::StarsTransactionPeerPlayMarketConstructor>::deserialize_depth(input, depth)?))),
            0x250dbaf8 => Ok(Self::StarsTransactionPeerPremiumBot(Box::new(<crate::generated::types::StarsTransactionPeerPremiumBotConstructor>::deserialize_depth(input, depth)?))),
            0xe92fd902 => Ok(Self::StarsTransactionPeerFragment(Box::new(<crate::generated::types::StarsTransactionPeerFragmentConstructor>::deserialize_depth(input, depth)?))),
            0xd80da15d => Ok(Self::StarsTransactionPeer(Box::new(<crate::generated::types::StarsTransactionPeerConstructor>::deserialize_depth(input, depth)?))),
            0x60682812 => Ok(Self::StarsTransactionPeerAds(Box::new(<crate::generated::types::StarsTransactionPeerAdsConstructor>::deserialize_depth(input, depth)?))),
            0xf9677aad => Ok(Self::StarsTransactionPeerAPI(Box::new(<crate::generated::types::StarsTransactionPeerAPIConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StatsAbsValueAndPrev` type.
#[derive(Clone, PartialEq)]
pub enum StatsAbsValueAndPrev {
    /// `statsAbsValueAndPrev`.
    StatsAbsValueAndPrev(Box<crate::generated::types::StatsAbsValueAndPrevConstructor>),
}
impl std::fmt::Debug for StatsAbsValueAndPrev {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StatsAbsValueAndPrev(v) => f.debug_tuple("StatsAbsValueAndPrev").field(v).finish(),
        }
    }
}
impl crate::Serialize for StatsAbsValueAndPrev {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StatsAbsValueAndPrev(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StatsAbsValueAndPrev(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StatsAbsValueAndPrev {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcb43acde => Ok(Self::StatsAbsValueAndPrev(Box::new(<crate::generated::types::StatsAbsValueAndPrevConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StatsAbsValueAndPrev(Box::new(<crate::generated::types::StatsAbsValueAndPrevConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StatsDateRangeDays` type.
#[derive(Clone, PartialEq)]
pub enum StatsDateRangeDays {
    /// `statsDateRangeDays`.
    StatsDateRangeDays(Box<crate::generated::types::StatsDateRangeDaysConstructor>),
}
impl std::fmt::Debug for StatsDateRangeDays {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StatsDateRangeDays(v) => f.debug_tuple("StatsDateRangeDays").field(v).finish(),
        }
    }
}
impl crate::Serialize for StatsDateRangeDays {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StatsDateRangeDays(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StatsDateRangeDays(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StatsDateRangeDays {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb637edaf => Ok(Self::StatsDateRangeDays(Box::new(<crate::generated::types::StatsDateRangeDaysConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StatsDateRangeDays(Box::new(<crate::generated::types::StatsDateRangeDaysConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StatsGraph` type.
#[derive(Clone, PartialEq)]
pub enum StatsGraph {
    /// `statsGraphAsync`.
    StatsGraphAsync(Box<crate::generated::types::StatsGraphAsyncConstructor>),
    /// `statsGraphError`.
    StatsGraphError(Box<crate::generated::types::StatsGraphErrorConstructor>),
    /// `statsGraph`.
    StatsGraph(Box<crate::generated::types::StatsGraphConstructor>),
}
impl std::fmt::Debug for StatsGraph {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StatsGraphAsync(v) => f.debug_tuple("StatsGraphAsync").field(v).finish(),
            Self::StatsGraphError(v) => f.debug_tuple("StatsGraphError").field(v).finish(),
            Self::StatsGraph(v) => f.debug_tuple("StatsGraph").field(v).finish(),
        }
    }
}
impl crate::Serialize for StatsGraph {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StatsGraphAsync(v) => v.serialize(out),
            Self::StatsGraphError(v) => v.serialize(out),
            Self::StatsGraph(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StatsGraph {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4a27eb2d => Ok(Self::StatsGraphAsync(Box::new(<crate::generated::types::StatsGraphAsyncConstructor>::deserialize_depth(input, depth)?))),
            0xbedc9822 => Ok(Self::StatsGraphError(Box::new(<crate::generated::types::StatsGraphErrorConstructor>::deserialize_depth(input, depth)?))),
            0x8ea464b6 => Ok(Self::StatsGraph(Box::new(<crate::generated::types::StatsGraphConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StatsGroupTopAdmin` type.
#[derive(Clone, PartialEq)]
pub enum StatsGroupTopAdmin {
    /// `statsGroupTopAdmin`.
    StatsGroupTopAdmin(Box<crate::generated::types::StatsGroupTopAdminConstructor>),
}
impl std::fmt::Debug for StatsGroupTopAdmin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StatsGroupTopAdmin(v) => f.debug_tuple("StatsGroupTopAdmin").field(v).finish(),
        }
    }
}
impl crate::Serialize for StatsGroupTopAdmin {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StatsGroupTopAdmin(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StatsGroupTopAdmin(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StatsGroupTopAdmin {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xd7584c87 => Ok(Self::StatsGroupTopAdmin(Box::new(<crate::generated::types::StatsGroupTopAdminConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StatsGroupTopAdmin(Box::new(<crate::generated::types::StatsGroupTopAdminConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StatsGroupTopInviter` type.
#[derive(Clone, PartialEq)]
pub enum StatsGroupTopInviter {
    /// `statsGroupTopInviter`.
    StatsGroupTopInviter(Box<crate::generated::types::StatsGroupTopInviterConstructor>),
}
impl std::fmt::Debug for StatsGroupTopInviter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StatsGroupTopInviter(v) => f.debug_tuple("StatsGroupTopInviter").field(v).finish(),
        }
    }
}
impl crate::Serialize for StatsGroupTopInviter {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StatsGroupTopInviter(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StatsGroupTopInviter(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StatsGroupTopInviter {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x535f779d => Ok(Self::StatsGroupTopInviter(Box::new(<crate::generated::types::StatsGroupTopInviterConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StatsGroupTopInviter(Box::new(<crate::generated::types::StatsGroupTopInviterConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StatsGroupTopPoster` type.
#[derive(Clone, PartialEq)]
pub enum StatsGroupTopPoster {
    /// `statsGroupTopPoster`.
    StatsGroupTopPoster(Box<crate::generated::types::StatsGroupTopPosterConstructor>),
}
impl std::fmt::Debug for StatsGroupTopPoster {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StatsGroupTopPoster(v) => f.debug_tuple("StatsGroupTopPoster").field(v).finish(),
        }
    }
}
impl crate::Serialize for StatsGroupTopPoster {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StatsGroupTopPoster(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StatsGroupTopPoster(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StatsGroupTopPoster {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x9d04af9b => Ok(Self::StatsGroupTopPoster(Box::new(<crate::generated::types::StatsGroupTopPosterConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StatsGroupTopPoster(Box::new(<crate::generated::types::StatsGroupTopPosterConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StatsPercentValue` type.
#[derive(Clone, PartialEq)]
pub enum StatsPercentValue {
    /// `statsPercentValue`.
    StatsPercentValue(Box<crate::generated::types::StatsPercentValueConstructor>),
}
impl std::fmt::Debug for StatsPercentValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StatsPercentValue(v) => f.debug_tuple("StatsPercentValue").field(v).finish(),
        }
    }
}
impl crate::Serialize for StatsPercentValue {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StatsPercentValue(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StatsPercentValue(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StatsPercentValue {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcbce2fe0 => Ok(Self::StatsPercentValue(Box::new(<crate::generated::types::StatsPercentValueConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StatsPercentValue(Box::new(<crate::generated::types::StatsPercentValueConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StatsURL` type.
#[derive(Clone, PartialEq)]
pub enum StatsURL {
    /// `statsURL`.
    StatsURL(Box<crate::generated::types::StatsURLConstructor>),
}
impl std::fmt::Debug for StatsURL {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StatsURL(v) => f.debug_tuple("StatsURL").field(v).finish(),
        }
    }
}
impl crate::Serialize for StatsURL {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StatsURL(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StatsURL(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StatsURL {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x47a971e0 => Ok(Self::StatsURL(Box::new(<crate::generated::types::StatsURLConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StatsURL(Box::new(<crate::generated::types::StatsURLConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StickerKeyword` type.
#[derive(Clone, PartialEq)]
pub enum StickerKeyword {
    /// `stickerKeyword`.
    StickerKeyword(Box<crate::generated::types::StickerKeywordConstructor>),
}
impl std::fmt::Debug for StickerKeyword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StickerKeyword(v) => f.debug_tuple("StickerKeyword").field(v).finish(),
        }
    }
}
impl crate::Serialize for StickerKeyword {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StickerKeyword(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StickerKeyword(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StickerKeyword {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xfcfeb29c => Ok(Self::StickerKeyword(Box::new(<crate::generated::types::StickerKeywordConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StickerKeyword(Box::new(<crate::generated::types::StickerKeywordConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StickerPack` type.
#[derive(Clone, PartialEq)]
pub enum StickerPack {
    /// `stickerPack`.
    StickerPack(Box<crate::generated::types::StickerPackConstructor>),
}
impl std::fmt::Debug for StickerPack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StickerPack(v) => f.debug_tuple("StickerPack").field(v).finish(),
        }
    }
}
impl crate::Serialize for StickerPack {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StickerPack(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StickerPack(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StickerPack {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x12b299d4 => Ok(Self::StickerPack(Box::new(<crate::generated::types::StickerPackConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StickerPack(Box::new(<crate::generated::types::StickerPackConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StickerSet` type.
#[derive(Clone, PartialEq)]
pub enum StickerSet {
    /// `stickerSet`.
    StickerSet(Box<crate::generated::types::StickerSetConstructor>),
}
impl std::fmt::Debug for StickerSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StickerSet(v) => f.debug_tuple("StickerSet").field(v).finish(),
        }
    }
}
impl crate::Serialize for StickerSet {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StickerSet(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StickerSet(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StickerSet {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x2dd14edc => Ok(Self::StickerSet(Box::new(<crate::generated::types::StickerSetConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StickerSet(Box::new(<crate::generated::types::StickerSetConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StickerSetCovered` type.
#[derive(Clone, PartialEq)]
pub enum StickerSetCovered {
    /// `stickerSetCovered`.
    StickerSetCovered(Box<crate::generated::types::StickerSetCoveredConstructor>),
    /// `stickerSetMultiCovered`.
    StickerSetMultiCovered(Box<crate::generated::types::StickerSetMultiCoveredConstructor>),
    /// `stickerSetFullCovered`.
    StickerSetFullCovered(Box<crate::generated::types::StickerSetFullCoveredConstructor>),
    /// `stickerSetNoCovered`.
    StickerSetNoCovered(Box<crate::generated::types::StickerSetNoCoveredConstructor>),
}
impl std::fmt::Debug for StickerSetCovered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StickerSetCovered(v) => f.debug_tuple("StickerSetCovered").field(v).finish(),
            Self::StickerSetMultiCovered(v) => f.debug_tuple("StickerSetMultiCovered").field(v).finish(),
            Self::StickerSetFullCovered(v) => f.debug_tuple("StickerSetFullCovered").field(v).finish(),
            Self::StickerSetNoCovered(v) => f.debug_tuple("StickerSetNoCovered").field(v).finish(),
        }
    }
}
impl crate::Serialize for StickerSetCovered {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StickerSetCovered(v) => v.serialize(out),
            Self::StickerSetMultiCovered(v) => v.serialize(out),
            Self::StickerSetFullCovered(v) => v.serialize(out),
            Self::StickerSetNoCovered(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StickerSetCovered {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x6410a5d2 => Ok(Self::StickerSetCovered(Box::new(<crate::generated::types::StickerSetCoveredConstructor>::deserialize_depth(input, depth)?))),
            0x3407e51b => Ok(Self::StickerSetMultiCovered(Box::new(<crate::generated::types::StickerSetMultiCoveredConstructor>::deserialize_depth(input, depth)?))),
            0x40d13c0e => Ok(Self::StickerSetFullCovered(Box::new(<crate::generated::types::StickerSetFullCoveredConstructor>::deserialize_depth(input, depth)?))),
            0x77b15d1c => Ok(Self::StickerSetNoCovered(Box::new(<crate::generated::types::StickerSetNoCoveredConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StoriesStealthMode` type.
#[derive(Clone, PartialEq)]
pub enum StoriesStealthMode {
    /// `storiesStealthMode`.
    StoriesStealthMode(Box<crate::generated::types::StoriesStealthModeConstructor>),
}
impl std::fmt::Debug for StoriesStealthMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StoriesStealthMode(v) => f.debug_tuple("StoriesStealthMode").field(v).finish(),
        }
    }
}
impl crate::Serialize for StoriesStealthMode {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StoriesStealthMode(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StoriesStealthMode(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StoriesStealthMode {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x712e27fd => Ok(Self::StoriesStealthMode(Box::new(<crate::generated::types::StoriesStealthModeConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StoriesStealthMode(Box::new(<crate::generated::types::StoriesStealthModeConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StoryAlbum` type.
#[derive(Clone, PartialEq)]
pub enum StoryAlbum {
    /// `storyAlbum`.
    StoryAlbum(Box<crate::generated::types::StoryAlbumConstructor>),
}
impl std::fmt::Debug for StoryAlbum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StoryAlbum(v) => f.debug_tuple("StoryAlbum").field(v).finish(),
        }
    }
}
impl crate::Serialize for StoryAlbum {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StoryAlbum(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StoryAlbum(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StoryAlbum {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x9325705a => Ok(Self::StoryAlbum(Box::new(<crate::generated::types::StoryAlbumConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StoryAlbum(Box::new(<crate::generated::types::StoryAlbumConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StoryFwdHeader` type.
#[derive(Clone, PartialEq)]
pub enum StoryFwdHeader {
    /// `storyFwdHeader`.
    StoryFwdHeader(Box<crate::generated::types::StoryFwdHeaderConstructor>),
}
impl std::fmt::Debug for StoryFwdHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StoryFwdHeader(v) => f.debug_tuple("StoryFwdHeader").field(v).finish(),
        }
    }
}
impl crate::Serialize for StoryFwdHeader {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StoryFwdHeader(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StoryFwdHeader(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StoryFwdHeader {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb826e150 => Ok(Self::StoryFwdHeader(Box::new(<crate::generated::types::StoryFwdHeaderConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StoryFwdHeader(Box::new(<crate::generated::types::StoryFwdHeaderConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StoryItem` type.
#[derive(Clone, PartialEq)]
pub enum StoryItem {
    /// `storyItemDeleted`.
    StoryItemDeleted(Box<crate::generated::types::StoryItemDeletedConstructor>),
    /// `storyItemSkipped`.
    StoryItemSkipped(Box<crate::generated::types::StoryItemSkippedConstructor>),
    /// `storyItem`.
    StoryItem(Box<crate::generated::types::StoryItemConstructor>),
}
impl std::fmt::Debug for StoryItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StoryItemDeleted(v) => f.debug_tuple("StoryItemDeleted").field(v).finish(),
            Self::StoryItemSkipped(v) => f.debug_tuple("StoryItemSkipped").field(v).finish(),
            Self::StoryItem(v) => f.debug_tuple("StoryItem").field(v).finish(),
        }
    }
}
impl crate::Serialize for StoryItem {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StoryItemDeleted(v) => v.serialize(out),
            Self::StoryItemSkipped(v) => v.serialize(out),
            Self::StoryItem(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StoryItem {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x51e6ee4f => Ok(Self::StoryItemDeleted(Box::new(<crate::generated::types::StoryItemDeletedConstructor>::deserialize_depth(input, depth)?))),
            0xffadc913 => Ok(Self::StoryItemSkipped(Box::new(<crate::generated::types::StoryItemSkippedConstructor>::deserialize_depth(input, depth)?))),
            0x16a4b93c => Ok(Self::StoryItem(Box::new(<crate::generated::types::StoryItemConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StoryReaction` type.
#[derive(Clone, PartialEq)]
pub enum StoryReaction {
    /// `storyReaction`.
    StoryReaction(Box<crate::generated::types::StoryReactionConstructor>),
    /// `storyReactionPublicForward`.
    StoryReactionPublicForward(Box<crate::generated::types::StoryReactionPublicForwardConstructor>),
    /// `storyReactionPublicRepost`.
    StoryReactionPublicRepost(Box<crate::generated::types::StoryReactionPublicRepostConstructor>),
}
impl std::fmt::Debug for StoryReaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StoryReaction(v) => f.debug_tuple("StoryReaction").field(v).finish(),
            Self::StoryReactionPublicForward(v) => f.debug_tuple("StoryReactionPublicForward").field(v).finish(),
            Self::StoryReactionPublicRepost(v) => f.debug_tuple("StoryReactionPublicRepost").field(v).finish(),
        }
    }
}
impl crate::Serialize for StoryReaction {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StoryReaction(v) => v.serialize(out),
            Self::StoryReactionPublicForward(v) => v.serialize(out),
            Self::StoryReactionPublicRepost(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StoryReaction {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x6090d6d5 => Ok(Self::StoryReaction(Box::new(<crate::generated::types::StoryReactionConstructor>::deserialize_depth(input, depth)?))),
            0xbbab2643 => Ok(Self::StoryReactionPublicForward(Box::new(<crate::generated::types::StoryReactionPublicForwardConstructor>::deserialize_depth(input, depth)?))),
            0xcfcd0f13 => Ok(Self::StoryReactionPublicRepost(Box::new(<crate::generated::types::StoryReactionPublicRepostConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StoryView` type.
#[derive(Clone, PartialEq)]
pub enum StoryView {
    /// `storyView`.
    StoryView(Box<crate::generated::types::StoryViewConstructor>),
    /// `storyViewPublicForward`.
    StoryViewPublicForward(Box<crate::generated::types::StoryViewPublicForwardConstructor>),
    /// `storyViewPublicRepost`.
    StoryViewPublicRepost(Box<crate::generated::types::StoryViewPublicRepostConstructor>),
}
impl std::fmt::Debug for StoryView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StoryView(v) => f.debug_tuple("StoryView").field(v).finish(),
            Self::StoryViewPublicForward(v) => f.debug_tuple("StoryViewPublicForward").field(v).finish(),
            Self::StoryViewPublicRepost(v) => f.debug_tuple("StoryViewPublicRepost").field(v).finish(),
        }
    }
}
impl crate::Serialize for StoryView {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StoryView(v) => v.serialize(out),
            Self::StoryViewPublicForward(v) => v.serialize(out),
            Self::StoryViewPublicRepost(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StoryView {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb0bdeac5 => Ok(Self::StoryView(Box::new(<crate::generated::types::StoryViewConstructor>::deserialize_depth(input, depth)?))),
            0x9083670b => Ok(Self::StoryViewPublicForward(Box::new(<crate::generated::types::StoryViewPublicForwardConstructor>::deserialize_depth(input, depth)?))),
            0xbd74cf49 => Ok(Self::StoryViewPublicRepost(Box::new(<crate::generated::types::StoryViewPublicRepostConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StoryViews` type.
#[derive(Clone, PartialEq)]
pub enum StoryViews {
    /// `storyViews`.
    StoryViews(Box<crate::generated::types::StoryViewsConstructor>),
}
impl std::fmt::Debug for StoryViews {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StoryViews(v) => f.debug_tuple("StoryViews").field(v).finish(),
        }
    }
}
impl crate::Serialize for StoryViews {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StoryViews(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StoryViews(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StoryViews {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x8d595cd6 => Ok(Self::StoryViews(Box::new(<crate::generated::types::StoryViewsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StoryViews(Box::new(<crate::generated::types::StoryViewsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SuggestedPost` type.
#[derive(Clone, PartialEq)]
pub enum SuggestedPost {
    /// `suggestedPost`.
    SuggestedPost(Box<crate::generated::types::SuggestedPostConstructor>),
}
impl std::fmt::Debug for SuggestedPost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SuggestedPost(v) => f.debug_tuple("SuggestedPost").field(v).finish(),
        }
    }
}
impl crate::Serialize for SuggestedPost {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SuggestedPost(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SuggestedPost(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SuggestedPost {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x0e8e37e5 => Ok(Self::SuggestedPost(Box::new(<crate::generated::types::SuggestedPostConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SuggestedPost(Box::new(<crate::generated::types::SuggestedPostConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `TextWithEntities` type.
#[derive(Clone, PartialEq)]
pub enum TextWithEntities {
    /// `textWithEntities`.
    TextWithEntities(Box<crate::generated::types::TextWithEntitiesConstructor>),
}
impl std::fmt::Debug for TextWithEntities {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TextWithEntities(v) => f.debug_tuple("TextWithEntities").field(v).finish(),
        }
    }
}
impl crate::Serialize for TextWithEntities {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::TextWithEntities(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::TextWithEntities(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for TextWithEntities {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x751f3146 => Ok(Self::TextWithEntities(Box::new(<crate::generated::types::TextWithEntitiesConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::TextWithEntities(Box::new(<crate::generated::types::TextWithEntitiesConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Theme` type.
#[derive(Clone, PartialEq)]
pub enum Theme {
    /// `theme`.
    Theme(Box<crate::generated::types::ThemeConstructor>),
}
impl std::fmt::Debug for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Theme(v) => f.debug_tuple("Theme").field(v).finish(),
        }
    }
}
impl crate::Serialize for Theme {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Theme(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Theme(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Theme {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xa00e67d6 => Ok(Self::Theme(Box::new(<crate::generated::types::ThemeConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Theme(Box::new(<crate::generated::types::ThemeConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ThemeSettings` type.
#[derive(Clone, PartialEq)]
pub enum ThemeSettings {
    /// `themeSettings`.
    ThemeSettings(Box<crate::generated::types::ThemeSettingsConstructor>),
}
impl std::fmt::Debug for ThemeSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ThemeSettings(v) => f.debug_tuple("ThemeSettings").field(v).finish(),
        }
    }
}
impl crate::Serialize for ThemeSettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ThemeSettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ThemeSettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ThemeSettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xfa58b6d4 => Ok(Self::ThemeSettings(Box::new(<crate::generated::types::ThemeSettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ThemeSettings(Box::new(<crate::generated::types::ThemeSettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Timezone` type.
#[derive(Clone, PartialEq)]
pub enum Timezone {
    /// `timezone`.
    Timezone(Box<crate::generated::types::TimezoneConstructor>),
}
impl std::fmt::Debug for Timezone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Timezone(v) => f.debug_tuple("Timezone").field(v).finish(),
        }
    }
}
impl crate::Serialize for Timezone {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Timezone(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Timezone(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Timezone {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xff9289f5 => Ok(Self::Timezone(Box::new(<crate::generated::types::TimezoneConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Timezone(Box::new(<crate::generated::types::TimezoneConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `TodoCompletion` type.
#[derive(Clone, PartialEq)]
pub enum TodoCompletion {
    /// `todoCompletion`.
    TodoCompletion(Box<crate::generated::types::TodoCompletionConstructor>),
}
impl std::fmt::Debug for TodoCompletion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TodoCompletion(v) => f.debug_tuple("TodoCompletion").field(v).finish(),
        }
    }
}
impl crate::Serialize for TodoCompletion {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::TodoCompletion(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::TodoCompletion(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for TodoCompletion {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x221bb5e4 => Ok(Self::TodoCompletion(Box::new(<crate::generated::types::TodoCompletionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::TodoCompletion(Box::new(<crate::generated::types::TodoCompletionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `TodoItem` type.
#[derive(Clone, PartialEq)]
pub enum TodoItem {
    /// `todoItem`.
    TodoItem(Box<crate::generated::types::TodoItemConstructor>),
}
impl std::fmt::Debug for TodoItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TodoItem(v) => f.debug_tuple("TodoItem").field(v).finish(),
        }
    }
}
impl crate::Serialize for TodoItem {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::TodoItem(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::TodoItem(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for TodoItem {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcba9a52f => Ok(Self::TodoItem(Box::new(<crate::generated::types::TodoItemConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::TodoItem(Box::new(<crate::generated::types::TodoItemConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `TodoList` type.
#[derive(Clone, PartialEq)]
pub enum TodoList {
    /// `todoList`.
    TodoList(Box<crate::generated::types::TodoListConstructor>),
}
impl std::fmt::Debug for TodoList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TodoList(v) => f.debug_tuple("TodoList").field(v).finish(),
        }
    }
}
impl crate::Serialize for TodoList {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::TodoList(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::TodoList(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for TodoList {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x49b92a26 => Ok(Self::TodoList(Box::new(<crate::generated::types::TodoListConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::TodoList(Box::new(<crate::generated::types::TodoListConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `TopPeer` type.
#[derive(Clone, PartialEq)]
pub enum TopPeer {
    /// `topPeer`.
    TopPeer(Box<crate::generated::types::TopPeerConstructor>),
}
impl std::fmt::Debug for TopPeer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TopPeer(v) => f.debug_tuple("TopPeer").field(v).finish(),
        }
    }
}
impl crate::Serialize for TopPeer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::TopPeer(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::TopPeer(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for TopPeer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xedcdc05b => Ok(Self::TopPeer(Box::new(<crate::generated::types::TopPeerConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::TopPeer(Box::new(<crate::generated::types::TopPeerConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `TopPeerCategory` type.
#[derive(Clone, PartialEq)]
pub enum TopPeerCategory {
    /// `topPeerCategoryBotsPM`.
    TopPeerCategoryBotsPM(Box<crate::generated::types::TopPeerCategoryBotsPMConstructor>),
    /// `topPeerCategoryBotsInline`.
    TopPeerCategoryBotsInline(Box<crate::generated::types::TopPeerCategoryBotsInlineConstructor>),
    /// `topPeerCategoryCorrespondents`.
    TopPeerCategoryCorrespondents(Box<crate::generated::types::TopPeerCategoryCorrespondentsConstructor>),
    /// `topPeerCategoryGroups`.
    TopPeerCategoryGroups(Box<crate::generated::types::TopPeerCategoryGroupsConstructor>),
    /// `topPeerCategoryChannels`.
    TopPeerCategoryChannels(Box<crate::generated::types::TopPeerCategoryChannelsConstructor>),
    /// `topPeerCategoryPhoneCalls`.
    TopPeerCategoryPhoneCalls(Box<crate::generated::types::TopPeerCategoryPhoneCallsConstructor>),
    /// `topPeerCategoryForwardUsers`.
    TopPeerCategoryForwardUsers(Box<crate::generated::types::TopPeerCategoryForwardUsersConstructor>),
    /// `topPeerCategoryForwardChats`.
    TopPeerCategoryForwardChats(Box<crate::generated::types::TopPeerCategoryForwardChatsConstructor>),
    /// `topPeerCategoryBotsApp`.
    TopPeerCategoryBotsApp(Box<crate::generated::types::TopPeerCategoryBotsAppConstructor>),
    /// `topPeerCategoryBotsGuestChat`.
    TopPeerCategoryBotsGuestChat(Box<crate::generated::types::TopPeerCategoryBotsGuestChatConstructor>),
}
impl std::fmt::Debug for TopPeerCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TopPeerCategoryBotsPM(v) => f.debug_tuple("TopPeerCategoryBotsPM").field(v).finish(),
            Self::TopPeerCategoryBotsInline(v) => f.debug_tuple("TopPeerCategoryBotsInline").field(v).finish(),
            Self::TopPeerCategoryCorrespondents(v) => f.debug_tuple("TopPeerCategoryCorrespondents").field(v).finish(),
            Self::TopPeerCategoryGroups(v) => f.debug_tuple("TopPeerCategoryGroups").field(v).finish(),
            Self::TopPeerCategoryChannels(v) => f.debug_tuple("TopPeerCategoryChannels").field(v).finish(),
            Self::TopPeerCategoryPhoneCalls(v) => f.debug_tuple("TopPeerCategoryPhoneCalls").field(v).finish(),
            Self::TopPeerCategoryForwardUsers(v) => f.debug_tuple("TopPeerCategoryForwardUsers").field(v).finish(),
            Self::TopPeerCategoryForwardChats(v) => f.debug_tuple("TopPeerCategoryForwardChats").field(v).finish(),
            Self::TopPeerCategoryBotsApp(v) => f.debug_tuple("TopPeerCategoryBotsApp").field(v).finish(),
            Self::TopPeerCategoryBotsGuestChat(v) => f.debug_tuple("TopPeerCategoryBotsGuestChat").field(v).finish(),
        }
    }
}
impl crate::Serialize for TopPeerCategory {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::TopPeerCategoryBotsPM(v) => v.serialize(out),
            Self::TopPeerCategoryBotsInline(v) => v.serialize(out),
            Self::TopPeerCategoryCorrespondents(v) => v.serialize(out),
            Self::TopPeerCategoryGroups(v) => v.serialize(out),
            Self::TopPeerCategoryChannels(v) => v.serialize(out),
            Self::TopPeerCategoryPhoneCalls(v) => v.serialize(out),
            Self::TopPeerCategoryForwardUsers(v) => v.serialize(out),
            Self::TopPeerCategoryForwardChats(v) => v.serialize(out),
            Self::TopPeerCategoryBotsApp(v) => v.serialize(out),
            Self::TopPeerCategoryBotsGuestChat(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for TopPeerCategory {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xab661b5b => Ok(Self::TopPeerCategoryBotsPM(Box::new(<crate::generated::types::TopPeerCategoryBotsPMConstructor>::deserialize_depth(input, depth)?))),
            0x148677e2 => Ok(Self::TopPeerCategoryBotsInline(Box::new(<crate::generated::types::TopPeerCategoryBotsInlineConstructor>::deserialize_depth(input, depth)?))),
            0x0637b7ed => Ok(Self::TopPeerCategoryCorrespondents(Box::new(<crate::generated::types::TopPeerCategoryCorrespondentsConstructor>::deserialize_depth(input, depth)?))),
            0xbd17a14a => Ok(Self::TopPeerCategoryGroups(Box::new(<crate::generated::types::TopPeerCategoryGroupsConstructor>::deserialize_depth(input, depth)?))),
            0x161d9628 => Ok(Self::TopPeerCategoryChannels(Box::new(<crate::generated::types::TopPeerCategoryChannelsConstructor>::deserialize_depth(input, depth)?))),
            0x1e76a78c => Ok(Self::TopPeerCategoryPhoneCalls(Box::new(<crate::generated::types::TopPeerCategoryPhoneCallsConstructor>::deserialize_depth(input, depth)?))),
            0xa8406ca9 => Ok(Self::TopPeerCategoryForwardUsers(Box::new(<crate::generated::types::TopPeerCategoryForwardUsersConstructor>::deserialize_depth(input, depth)?))),
            0xfbeec0f0 => Ok(Self::TopPeerCategoryForwardChats(Box::new(<crate::generated::types::TopPeerCategoryForwardChatsConstructor>::deserialize_depth(input, depth)?))),
            0xfd9e7bec => Ok(Self::TopPeerCategoryBotsApp(Box::new(<crate::generated::types::TopPeerCategoryBotsAppConstructor>::deserialize_depth(input, depth)?))),
            0x6c24f3dd => Ok(Self::TopPeerCategoryBotsGuestChat(Box::new(<crate::generated::types::TopPeerCategoryBotsGuestChatConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `TopPeerCategoryPeers` type.
#[derive(Clone, PartialEq)]
pub enum TopPeerCategoryPeers {
    /// `topPeerCategoryPeers`.
    TopPeerCategoryPeers(Box<crate::generated::types::TopPeerCategoryPeersConstructor>),
}
impl std::fmt::Debug for TopPeerCategoryPeers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TopPeerCategoryPeers(v) => f.debug_tuple("TopPeerCategoryPeers").field(v).finish(),
        }
    }
}
impl crate::Serialize for TopPeerCategoryPeers {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::TopPeerCategoryPeers(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::TopPeerCategoryPeers(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for TopPeerCategoryPeers {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xfb834291 => Ok(Self::TopPeerCategoryPeers(Box::new(<crate::generated::types::TopPeerCategoryPeersConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::TopPeerCategoryPeers(Box::new(<crate::generated::types::TopPeerCategoryPeersConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `True` type.
#[derive(Clone, PartialEq)]
pub enum True {
    /// `true`.
    True(Box<crate::generated::types::TrueConstructor>),
}
impl std::fmt::Debug for True {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::True(v) => f.debug_tuple("True").field(v).finish(),
        }
    }
}
impl crate::Serialize for True {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::True(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::True(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for True {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3fedd339 => Ok(Self::True(Box::new(<crate::generated::types::TrueConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::True(Box::new(<crate::generated::types::TrueConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Update` type.
#[derive(Clone, PartialEq)]
pub enum Update {
    /// `updateNewMessage`.
    UpdateNewMessage(Box<crate::generated::types::UpdateNewMessageConstructor>),
    /// `updateMessageID`.
    UpdateMessageID(Box<crate::generated::types::UpdateMessageIDConstructor>),
    /// `updateDeleteMessages`.
    UpdateDeleteMessages(Box<crate::generated::types::UpdateDeleteMessagesConstructor>),
    /// `updateUserTyping`.
    UpdateUserTyping(Box<crate::generated::types::UpdateUserTypingConstructor>),
    /// `updateChatUserTyping`.
    UpdateChatUserTyping(Box<crate::generated::types::UpdateChatUserTypingConstructor>),
    /// `updateChatParticipants`.
    UpdateChatParticipants(Box<crate::generated::types::UpdateChatParticipantsConstructor>),
    /// `updateUserStatus`.
    UpdateUserStatus(Box<crate::generated::types::UpdateUserStatusConstructor>),
    /// `updateUserName`.
    UpdateUserName(Box<crate::generated::types::UpdateUserNameConstructor>),
    /// `updateNewAuthorization`.
    UpdateNewAuthorization(Box<crate::generated::types::UpdateNewAuthorizationConstructor>),
    /// `updateNewEncryptedMessage`.
    UpdateNewEncryptedMessage(Box<crate::generated::types::UpdateNewEncryptedMessageConstructor>),
    /// `updateEncryptedChatTyping`.
    UpdateEncryptedChatTyping(Box<crate::generated::types::UpdateEncryptedChatTypingConstructor>),
    /// `updateEncryption`.
    UpdateEncryption(Box<crate::generated::types::UpdateEncryptionConstructor>),
    /// `updateEncryptedMessagesRead`.
    UpdateEncryptedMessagesRead(Box<crate::generated::types::UpdateEncryptedMessagesReadConstructor>),
    /// `updateChatParticipantAdd`.
    UpdateChatParticipantAdd(Box<crate::generated::types::UpdateChatParticipantAddConstructor>),
    /// `updateChatParticipantDelete`.
    UpdateChatParticipantDelete(Box<crate::generated::types::UpdateChatParticipantDeleteConstructor>),
    /// `updateDcOptions`.
    UpdateDcOptions(Box<crate::generated::types::UpdateDcOptionsConstructor>),
    /// `updateNotifySettings`.
    UpdateNotifySettings(Box<crate::generated::types::UpdateNotifySettingsConstructor>),
    /// `updateServiceNotification`.
    UpdateServiceNotification(Box<crate::generated::types::UpdateServiceNotificationConstructor>),
    /// `updatePrivacy`.
    UpdatePrivacy(Box<crate::generated::types::UpdatePrivacyConstructor>),
    /// `updateUserPhone`.
    UpdateUserPhone(Box<crate::generated::types::UpdateUserPhoneConstructor>),
    /// `updateReadHistoryInbox`.
    UpdateReadHistoryInbox(Box<crate::generated::types::UpdateReadHistoryInboxConstructor>),
    /// `updateReadHistoryOutbox`.
    UpdateReadHistoryOutbox(Box<crate::generated::types::UpdateReadHistoryOutboxConstructor>),
    /// `updateWebPage`.
    UpdateWebPage(Box<crate::generated::types::UpdateWebPageConstructor>),
    /// `updateReadMessagesContents`.
    UpdateReadMessagesContents(Box<crate::generated::types::UpdateReadMessagesContentsConstructor>),
    /// `updateChannelTooLong`.
    UpdateChannelTooLong(Box<crate::generated::types::UpdateChannelTooLongConstructor>),
    /// `updateChannel`.
    UpdateChannel(Box<crate::generated::types::UpdateChannelConstructor>),
    /// `updateNewChannelMessage`.
    UpdateNewChannelMessage(Box<crate::generated::types::UpdateNewChannelMessageConstructor>),
    /// `updateReadChannelInbox`.
    UpdateReadChannelInbox(Box<crate::generated::types::UpdateReadChannelInboxConstructor>),
    /// `updateDeleteChannelMessages`.
    UpdateDeleteChannelMessages(Box<crate::generated::types::UpdateDeleteChannelMessagesConstructor>),
    /// `updateChannelMessageViews`.
    UpdateChannelMessageViews(Box<crate::generated::types::UpdateChannelMessageViewsConstructor>),
    /// `updateChatParticipantAdmin`.
    UpdateChatParticipantAdmin(Box<crate::generated::types::UpdateChatParticipantAdminConstructor>),
    /// `updateNewStickerSet`.
    UpdateNewStickerSet(Box<crate::generated::types::UpdateNewStickerSetConstructor>),
    /// `updateStickerSetsOrder`.
    UpdateStickerSetsOrder(Box<crate::generated::types::UpdateStickerSetsOrderConstructor>),
    /// `updateStickerSets`.
    UpdateStickerSets(Box<crate::generated::types::UpdateStickerSetsConstructor>),
    /// `updateSavedGifs`.
    UpdateSavedGifs(Box<crate::generated::types::UpdateSavedGifsConstructor>),
    /// `updateBotInlineQuery`.
    UpdateBotInlineQuery(Box<crate::generated::types::UpdateBotInlineQueryConstructor>),
    /// `updateBotInlineSend`.
    UpdateBotInlineSend(Box<crate::generated::types::UpdateBotInlineSendConstructor>),
    /// `updateEditChannelMessage`.
    UpdateEditChannelMessage(Box<crate::generated::types::UpdateEditChannelMessageConstructor>),
    /// `updateBotCallbackQuery`.
    UpdateBotCallbackQuery(Box<crate::generated::types::UpdateBotCallbackQueryConstructor>),
    /// `updateEditMessage`.
    UpdateEditMessage(Box<crate::generated::types::UpdateEditMessageConstructor>),
    /// `updateInlineBotCallbackQuery`.
    UpdateInlineBotCallbackQuery(Box<crate::generated::types::UpdateInlineBotCallbackQueryConstructor>),
    /// `updateReadChannelOutbox`.
    UpdateReadChannelOutbox(Box<crate::generated::types::UpdateReadChannelOutboxConstructor>),
    /// `updateDraftMessage`.
    UpdateDraftMessage(Box<crate::generated::types::UpdateDraftMessageConstructor>),
    /// `updateReadFeaturedStickers`.
    UpdateReadFeaturedStickers(Box<crate::generated::types::UpdateReadFeaturedStickersConstructor>),
    /// `updateRecentStickers`.
    UpdateRecentStickers(Box<crate::generated::types::UpdateRecentStickersConstructor>),
    /// `updateConfig`.
    UpdateConfig(Box<crate::generated::types::UpdateConfigConstructor>),
    /// `updatePtsChanged`.
    UpdatePtsChanged(Box<crate::generated::types::UpdatePtsChangedConstructor>),
    /// `updateChannelWebPage`.
    UpdateChannelWebPage(Box<crate::generated::types::UpdateChannelWebPageConstructor>),
    /// `updateDialogPinned`.
    UpdateDialogPinned(Box<crate::generated::types::UpdateDialogPinnedConstructor>),
    /// `updatePinnedDialogs`.
    UpdatePinnedDialogs(Box<crate::generated::types::UpdatePinnedDialogsConstructor>),
    /// `updateBotWebhookJSON`.
    UpdateBotWebhookJSON(Box<crate::generated::types::UpdateBotWebhookJSONConstructor>),
    /// `updateBotWebhookJSONQuery`.
    UpdateBotWebhookJSONQuery(Box<crate::generated::types::UpdateBotWebhookJSONQueryConstructor>),
    /// `updateBotShippingQuery`.
    UpdateBotShippingQuery(Box<crate::generated::types::UpdateBotShippingQueryConstructor>),
    /// `updateBotPrecheckoutQuery`.
    UpdateBotPrecheckoutQuery(Box<crate::generated::types::UpdateBotPrecheckoutQueryConstructor>),
    /// `updatePhoneCall`.
    UpdatePhoneCall(Box<crate::generated::types::UpdatePhoneCallConstructor>),
    /// `updateLangPackTooLong`.
    UpdateLangPackTooLong(Box<crate::generated::types::UpdateLangPackTooLongConstructor>),
    /// `updateLangPack`.
    UpdateLangPack(Box<crate::generated::types::UpdateLangPackConstructor>),
    /// `updateFavedStickers`.
    UpdateFavedStickers(Box<crate::generated::types::UpdateFavedStickersConstructor>),
    /// `updateChannelReadMessagesContents`.
    UpdateChannelReadMessagesContents(Box<crate::generated::types::UpdateChannelReadMessagesContentsConstructor>),
    /// `updateContactsReset`.
    UpdateContactsReset(Box<crate::generated::types::UpdateContactsResetConstructor>),
    /// `updateChannelAvailableMessages`.
    UpdateChannelAvailableMessages(Box<crate::generated::types::UpdateChannelAvailableMessagesConstructor>),
    /// `updateDialogUnreadMark`.
    UpdateDialogUnreadMark(Box<crate::generated::types::UpdateDialogUnreadMarkConstructor>),
    /// `updateMessagePoll`.
    UpdateMessagePoll(Box<crate::generated::types::UpdateMessagePollConstructor>),
    /// `updateChatDefaultBannedRights`.
    UpdateChatDefaultBannedRights(Box<crate::generated::types::UpdateChatDefaultBannedRightsConstructor>),
    /// `updateFolderPeers`.
    UpdateFolderPeers(Box<crate::generated::types::UpdateFolderPeersConstructor>),
    /// `updatePeerSettings`.
    UpdatePeerSettings(Box<crate::generated::types::UpdatePeerSettingsConstructor>),
    /// `updatePeerLocated`.
    UpdatePeerLocated(Box<crate::generated::types::UpdatePeerLocatedConstructor>),
    /// `updateNewScheduledMessage`.
    UpdateNewScheduledMessage(Box<crate::generated::types::UpdateNewScheduledMessageConstructor>),
    /// `updateDeleteScheduledMessages`.
    UpdateDeleteScheduledMessages(Box<crate::generated::types::UpdateDeleteScheduledMessagesConstructor>),
    /// `updateTheme`.
    UpdateTheme(Box<crate::generated::types::UpdateThemeConstructor>),
    /// `updateGeoLiveViewed`.
    UpdateGeoLiveViewed(Box<crate::generated::types::UpdateGeoLiveViewedConstructor>),
    /// `updateLoginToken`.
    UpdateLoginToken(Box<crate::generated::types::UpdateLoginTokenConstructor>),
    /// `updateMessagePollVote`.
    UpdateMessagePollVote(Box<crate::generated::types::UpdateMessagePollVoteConstructor>),
    /// `updateDialogFilter`.
    UpdateDialogFilter(Box<crate::generated::types::UpdateDialogFilterConstructor>),
    /// `updateDialogFilterOrder`.
    UpdateDialogFilterOrder(Box<crate::generated::types::UpdateDialogFilterOrderConstructor>),
    /// `updateDialogFilters`.
    UpdateDialogFilters(Box<crate::generated::types::UpdateDialogFiltersConstructor>),
    /// `updatePhoneCallSignalingData`.
    UpdatePhoneCallSignalingData(Box<crate::generated::types::UpdatePhoneCallSignalingDataConstructor>),
    /// `updateChannelMessageForwards`.
    UpdateChannelMessageForwards(Box<crate::generated::types::UpdateChannelMessageForwardsConstructor>),
    /// `updateReadChannelDiscussionInbox`.
    UpdateReadChannelDiscussionInbox(Box<crate::generated::types::UpdateReadChannelDiscussionInboxConstructor>),
    /// `updateReadChannelDiscussionOutbox`.
    UpdateReadChannelDiscussionOutbox(Box<crate::generated::types::UpdateReadChannelDiscussionOutboxConstructor>),
    /// `updatePeerBlocked`.
    UpdatePeerBlocked(Box<crate::generated::types::UpdatePeerBlockedConstructor>),
    /// `updateChannelUserTyping`.
    UpdateChannelUserTyping(Box<crate::generated::types::UpdateChannelUserTypingConstructor>),
    /// `updatePinnedMessages`.
    UpdatePinnedMessages(Box<crate::generated::types::UpdatePinnedMessagesConstructor>),
    /// `updatePinnedChannelMessages`.
    UpdatePinnedChannelMessages(Box<crate::generated::types::UpdatePinnedChannelMessagesConstructor>),
    /// `updateChat`.
    UpdateChat(Box<crate::generated::types::UpdateChatConstructor>),
    /// `updateGroupCallParticipants`.
    UpdateGroupCallParticipants(Box<crate::generated::types::UpdateGroupCallParticipantsConstructor>),
    /// `updateGroupCall`.
    UpdateGroupCall(Box<crate::generated::types::UpdateGroupCallConstructor>),
    /// `updatePeerHistoryTTL`.
    UpdatePeerHistoryTTL(Box<crate::generated::types::UpdatePeerHistoryTTLConstructor>),
    /// `updateChatParticipant`.
    UpdateChatParticipant(Box<crate::generated::types::UpdateChatParticipantConstructor>),
    /// `updateChannelParticipant`.
    UpdateChannelParticipant(Box<crate::generated::types::UpdateChannelParticipantConstructor>),
    /// `updateBotStopped`.
    UpdateBotStopped(Box<crate::generated::types::UpdateBotStoppedConstructor>),
    /// `updateGroupCallConnection`.
    UpdateGroupCallConnection(Box<crate::generated::types::UpdateGroupCallConnectionConstructor>),
    /// `updateBotCommands`.
    UpdateBotCommands(Box<crate::generated::types::UpdateBotCommandsConstructor>),
    /// `updatePendingJoinRequests`.
    UpdatePendingJoinRequests(Box<crate::generated::types::UpdatePendingJoinRequestsConstructor>),
    /// `updateBotChatInviteRequester`.
    UpdateBotChatInviteRequester(Box<crate::generated::types::UpdateBotChatInviteRequesterConstructor>),
    /// `updateMessageReactions`.
    UpdateMessageReactions(Box<crate::generated::types::UpdateMessageReactionsConstructor>),
    /// `updateAttachMenuBots`.
    UpdateAttachMenuBots(Box<crate::generated::types::UpdateAttachMenuBotsConstructor>),
    /// `updateWebViewResultSent`.
    UpdateWebViewResultSent(Box<crate::generated::types::UpdateWebViewResultSentConstructor>),
    /// `updateBotMenuButton`.
    UpdateBotMenuButton(Box<crate::generated::types::UpdateBotMenuButtonConstructor>),
    /// `updateSavedRingtones`.
    UpdateSavedRingtones(Box<crate::generated::types::UpdateSavedRingtonesConstructor>),
    /// `updateTranscribedAudio`.
    UpdateTranscribedAudio(Box<crate::generated::types::UpdateTranscribedAudioConstructor>),
    /// `updateReadFeaturedEmojiStickers`.
    UpdateReadFeaturedEmojiStickers(Box<crate::generated::types::UpdateReadFeaturedEmojiStickersConstructor>),
    /// `updateUserEmojiStatus`.
    UpdateUserEmojiStatus(Box<crate::generated::types::UpdateUserEmojiStatusConstructor>),
    /// `updateRecentEmojiStatuses`.
    UpdateRecentEmojiStatuses(Box<crate::generated::types::UpdateRecentEmojiStatusesConstructor>),
    /// `updateRecentReactions`.
    UpdateRecentReactions(Box<crate::generated::types::UpdateRecentReactionsConstructor>),
    /// `updateMoveStickerSetToTop`.
    UpdateMoveStickerSetToTop(Box<crate::generated::types::UpdateMoveStickerSetToTopConstructor>),
    /// `updateMessageExtendedMedia`.
    UpdateMessageExtendedMedia(Box<crate::generated::types::UpdateMessageExtendedMediaConstructor>),
    /// `updateUser`.
    UpdateUser(Box<crate::generated::types::UpdateUserConstructor>),
    /// `updateAutoSaveSettings`.
    UpdateAutoSaveSettings(Box<crate::generated::types::UpdateAutoSaveSettingsConstructor>),
    /// `updateStory`.
    UpdateStory(Box<crate::generated::types::UpdateStoryConstructor>),
    /// `updateReadStories`.
    UpdateReadStories(Box<crate::generated::types::UpdateReadStoriesConstructor>),
    /// `updateStoryID`.
    UpdateStoryID(Box<crate::generated::types::UpdateStoryIDConstructor>),
    /// `updateStoriesStealthMode`.
    UpdateStoriesStealthMode(Box<crate::generated::types::UpdateStoriesStealthModeConstructor>),
    /// `updateSentStoryReaction`.
    UpdateSentStoryReaction(Box<crate::generated::types::UpdateSentStoryReactionConstructor>),
    /// `updateBotChatBoost`.
    UpdateBotChatBoost(Box<crate::generated::types::UpdateBotChatBoostConstructor>),
    /// `updateChannelViewForumAsMessages`.
    UpdateChannelViewForumAsMessages(Box<crate::generated::types::UpdateChannelViewForumAsMessagesConstructor>),
    /// `updatePeerWallpaper`.
    UpdatePeerWallpaper(Box<crate::generated::types::UpdatePeerWallpaperConstructor>),
    /// `updateBotMessageReaction`.
    UpdateBotMessageReaction(Box<crate::generated::types::UpdateBotMessageReactionConstructor>),
    /// `updateBotMessageReactions`.
    UpdateBotMessageReactions(Box<crate::generated::types::UpdateBotMessageReactionsConstructor>),
    /// `updateSavedDialogPinned`.
    UpdateSavedDialogPinned(Box<crate::generated::types::UpdateSavedDialogPinnedConstructor>),
    /// `updatePinnedSavedDialogs`.
    UpdatePinnedSavedDialogs(Box<crate::generated::types::UpdatePinnedSavedDialogsConstructor>),
    /// `updateSavedReactionTags`.
    UpdateSavedReactionTags(Box<crate::generated::types::UpdateSavedReactionTagsConstructor>),
    /// `updateSmsJob`.
    UpdateSmsJob(Box<crate::generated::types::UpdateSmsJobConstructor>),
    /// `updateQuickReplies`.
    UpdateQuickReplies(Box<crate::generated::types::UpdateQuickRepliesConstructor>),
    /// `updateNewQuickReply`.
    UpdateNewQuickReply(Box<crate::generated::types::UpdateNewQuickReplyConstructor>),
    /// `updateDeleteQuickReply`.
    UpdateDeleteQuickReply(Box<crate::generated::types::UpdateDeleteQuickReplyConstructor>),
    /// `updateQuickReplyMessage`.
    UpdateQuickReplyMessage(Box<crate::generated::types::UpdateQuickReplyMessageConstructor>),
    /// `updateDeleteQuickReplyMessages`.
    UpdateDeleteQuickReplyMessages(Box<crate::generated::types::UpdateDeleteQuickReplyMessagesConstructor>),
    /// `updateBotBusinessConnect`.
    UpdateBotBusinessConnect(Box<crate::generated::types::UpdateBotBusinessConnectConstructor>),
    /// `updateBotNewBusinessMessage`.
    UpdateBotNewBusinessMessage(Box<crate::generated::types::UpdateBotNewBusinessMessageConstructor>),
    /// `updateBotEditBusinessMessage`.
    UpdateBotEditBusinessMessage(Box<crate::generated::types::UpdateBotEditBusinessMessageConstructor>),
    /// `updateBotDeleteBusinessMessage`.
    UpdateBotDeleteBusinessMessage(Box<crate::generated::types::UpdateBotDeleteBusinessMessageConstructor>),
    /// `updateNewStoryReaction`.
    UpdateNewStoryReaction(Box<crate::generated::types::UpdateNewStoryReactionConstructor>),
    /// `updateStarsBalance`.
    UpdateStarsBalance(Box<crate::generated::types::UpdateStarsBalanceConstructor>),
    /// `updateBusinessBotCallbackQuery`.
    UpdateBusinessBotCallbackQuery(Box<crate::generated::types::UpdateBusinessBotCallbackQueryConstructor>),
    /// `updateStarsRevenueStatus`.
    UpdateStarsRevenueStatus(Box<crate::generated::types::UpdateStarsRevenueStatusConstructor>),
    /// `updateBotPurchasedPaidMedia`.
    UpdateBotPurchasedPaidMedia(Box<crate::generated::types::UpdateBotPurchasedPaidMediaConstructor>),
    /// `updatePaidReactionPrivacy`.
    UpdatePaidReactionPrivacy(Box<crate::generated::types::UpdatePaidReactionPrivacyConstructor>),
    /// `updateSentPhoneCode`.
    UpdateSentPhoneCode(Box<crate::generated::types::UpdateSentPhoneCodeConstructor>),
    /// `updateGroupCallChainBlocks`.
    UpdateGroupCallChainBlocks(Box<crate::generated::types::UpdateGroupCallChainBlocksConstructor>),
    /// `updateReadMonoForumInbox`.
    UpdateReadMonoForumInbox(Box<crate::generated::types::UpdateReadMonoForumInboxConstructor>),
    /// `updateReadMonoForumOutbox`.
    UpdateReadMonoForumOutbox(Box<crate::generated::types::UpdateReadMonoForumOutboxConstructor>),
    /// `updateMonoForumNoPaidException`.
    UpdateMonoForumNoPaidException(Box<crate::generated::types::UpdateMonoForumNoPaidExceptionConstructor>),
    /// `updateGroupCallMessage`.
    UpdateGroupCallMessage(Box<crate::generated::types::UpdateGroupCallMessageConstructor>),
    /// `updateGroupCallEncryptedMessage`.
    UpdateGroupCallEncryptedMessage(Box<crate::generated::types::UpdateGroupCallEncryptedMessageConstructor>),
    /// `updatePinnedForumTopic`.
    UpdatePinnedForumTopic(Box<crate::generated::types::UpdatePinnedForumTopicConstructor>),
    /// `updatePinnedForumTopics`.
    UpdatePinnedForumTopics(Box<crate::generated::types::UpdatePinnedForumTopicsConstructor>),
    /// `updateDeleteGroupCallMessages`.
    UpdateDeleteGroupCallMessages(Box<crate::generated::types::UpdateDeleteGroupCallMessagesConstructor>),
    /// `updateStarGiftAuctionState`.
    UpdateStarGiftAuctionState(Box<crate::generated::types::UpdateStarGiftAuctionStateConstructor>),
    /// `updateStarGiftAuctionUserState`.
    UpdateStarGiftAuctionUserState(Box<crate::generated::types::UpdateStarGiftAuctionUserStateConstructor>),
    /// `updateEmojiGameInfo`.
    UpdateEmojiGameInfo(Box<crate::generated::types::UpdateEmojiGameInfoConstructor>),
    /// `updateStarGiftCraftFail`.
    UpdateStarGiftCraftFail(Box<crate::generated::types::UpdateStarGiftCraftFailConstructor>),
    /// `updateChatParticipantRank`.
    UpdateChatParticipantRank(Box<crate::generated::types::UpdateChatParticipantRankConstructor>),
    /// `updateManagedBot`.
    UpdateManagedBot(Box<crate::generated::types::UpdateManagedBotConstructor>),
    /// `updateBotGuestChatQuery`.
    UpdateBotGuestChatQuery(Box<crate::generated::types::UpdateBotGuestChatQueryConstructor>),
    /// `updateAiComposeTones`.
    UpdateAiComposeTones(Box<crate::generated::types::UpdateAiComposeTonesConstructor>),
}
impl std::fmt::Debug for Update {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UpdateNewMessage(v) => f.debug_tuple("UpdateNewMessage").field(v).finish(),
            Self::UpdateMessageID(v) => f.debug_tuple("UpdateMessageID").field(v).finish(),
            Self::UpdateDeleteMessages(v) => f.debug_tuple("UpdateDeleteMessages").field(v).finish(),
            Self::UpdateUserTyping(v) => f.debug_tuple("UpdateUserTyping").field(v).finish(),
            Self::UpdateChatUserTyping(v) => f.debug_tuple("UpdateChatUserTyping").field(v).finish(),
            Self::UpdateChatParticipants(v) => f.debug_tuple("UpdateChatParticipants").field(v).finish(),
            Self::UpdateUserStatus(v) => f.debug_tuple("UpdateUserStatus").field(v).finish(),
            Self::UpdateUserName(v) => f.debug_tuple("UpdateUserName").field(v).finish(),
            Self::UpdateNewAuthorization(v) => f.debug_tuple("UpdateNewAuthorization").field(v).finish(),
            Self::UpdateNewEncryptedMessage(v) => f.debug_tuple("UpdateNewEncryptedMessage").field(v).finish(),
            Self::UpdateEncryptedChatTyping(v) => f.debug_tuple("UpdateEncryptedChatTyping").field(v).finish(),
            Self::UpdateEncryption(v) => f.debug_tuple("UpdateEncryption").field(v).finish(),
            Self::UpdateEncryptedMessagesRead(v) => f.debug_tuple("UpdateEncryptedMessagesRead").field(v).finish(),
            Self::UpdateChatParticipantAdd(v) => f.debug_tuple("UpdateChatParticipantAdd").field(v).finish(),
            Self::UpdateChatParticipantDelete(v) => f.debug_tuple("UpdateChatParticipantDelete").field(v).finish(),
            Self::UpdateDcOptions(v) => f.debug_tuple("UpdateDcOptions").field(v).finish(),
            Self::UpdateNotifySettings(v) => f.debug_tuple("UpdateNotifySettings").field(v).finish(),
            Self::UpdateServiceNotification(v) => f.debug_tuple("UpdateServiceNotification").field(v).finish(),
            Self::UpdatePrivacy(v) => f.debug_tuple("UpdatePrivacy").field(v).finish(),
            Self::UpdateUserPhone(v) => f.debug_tuple("UpdateUserPhone").field(v).finish(),
            Self::UpdateReadHistoryInbox(v) => f.debug_tuple("UpdateReadHistoryInbox").field(v).finish(),
            Self::UpdateReadHistoryOutbox(v) => f.debug_tuple("UpdateReadHistoryOutbox").field(v).finish(),
            Self::UpdateWebPage(v) => f.debug_tuple("UpdateWebPage").field(v).finish(),
            Self::UpdateReadMessagesContents(v) => f.debug_tuple("UpdateReadMessagesContents").field(v).finish(),
            Self::UpdateChannelTooLong(v) => f.debug_tuple("UpdateChannelTooLong").field(v).finish(),
            Self::UpdateChannel(v) => f.debug_tuple("UpdateChannel").field(v).finish(),
            Self::UpdateNewChannelMessage(v) => f.debug_tuple("UpdateNewChannelMessage").field(v).finish(),
            Self::UpdateReadChannelInbox(v) => f.debug_tuple("UpdateReadChannelInbox").field(v).finish(),
            Self::UpdateDeleteChannelMessages(v) => f.debug_tuple("UpdateDeleteChannelMessages").field(v).finish(),
            Self::UpdateChannelMessageViews(v) => f.debug_tuple("UpdateChannelMessageViews").field(v).finish(),
            Self::UpdateChatParticipantAdmin(v) => f.debug_tuple("UpdateChatParticipantAdmin").field(v).finish(),
            Self::UpdateNewStickerSet(v) => f.debug_tuple("UpdateNewStickerSet").field(v).finish(),
            Self::UpdateStickerSetsOrder(v) => f.debug_tuple("UpdateStickerSetsOrder").field(v).finish(),
            Self::UpdateStickerSets(v) => f.debug_tuple("UpdateStickerSets").field(v).finish(),
            Self::UpdateSavedGifs(v) => f.debug_tuple("UpdateSavedGifs").field(v).finish(),
            Self::UpdateBotInlineQuery(v) => f.debug_tuple("UpdateBotInlineQuery").field(v).finish(),
            Self::UpdateBotInlineSend(v) => f.debug_tuple("UpdateBotInlineSend").field(v).finish(),
            Self::UpdateEditChannelMessage(v) => f.debug_tuple("UpdateEditChannelMessage").field(v).finish(),
            Self::UpdateBotCallbackQuery(v) => f.debug_tuple("UpdateBotCallbackQuery").field(v).finish(),
            Self::UpdateEditMessage(v) => f.debug_tuple("UpdateEditMessage").field(v).finish(),
            Self::UpdateInlineBotCallbackQuery(v) => f.debug_tuple("UpdateInlineBotCallbackQuery").field(v).finish(),
            Self::UpdateReadChannelOutbox(v) => f.debug_tuple("UpdateReadChannelOutbox").field(v).finish(),
            Self::UpdateDraftMessage(v) => f.debug_tuple("UpdateDraftMessage").field(v).finish(),
            Self::UpdateReadFeaturedStickers(v) => f.debug_tuple("UpdateReadFeaturedStickers").field(v).finish(),
            Self::UpdateRecentStickers(v) => f.debug_tuple("UpdateRecentStickers").field(v).finish(),
            Self::UpdateConfig(v) => f.debug_tuple("UpdateConfig").field(v).finish(),
            Self::UpdatePtsChanged(v) => f.debug_tuple("UpdatePtsChanged").field(v).finish(),
            Self::UpdateChannelWebPage(v) => f.debug_tuple("UpdateChannelWebPage").field(v).finish(),
            Self::UpdateDialogPinned(v) => f.debug_tuple("UpdateDialogPinned").field(v).finish(),
            Self::UpdatePinnedDialogs(v) => f.debug_tuple("UpdatePinnedDialogs").field(v).finish(),
            Self::UpdateBotWebhookJSON(v) => f.debug_tuple("UpdateBotWebhookJSON").field(v).finish(),
            Self::UpdateBotWebhookJSONQuery(v) => f.debug_tuple("UpdateBotWebhookJSONQuery").field(v).finish(),
            Self::UpdateBotShippingQuery(v) => f.debug_tuple("UpdateBotShippingQuery").field(v).finish(),
            Self::UpdateBotPrecheckoutQuery(v) => f.debug_tuple("UpdateBotPrecheckoutQuery").field(v).finish(),
            Self::UpdatePhoneCall(v) => f.debug_tuple("UpdatePhoneCall").field(v).finish(),
            Self::UpdateLangPackTooLong(v) => f.debug_tuple("UpdateLangPackTooLong").field(v).finish(),
            Self::UpdateLangPack(v) => f.debug_tuple("UpdateLangPack").field(v).finish(),
            Self::UpdateFavedStickers(v) => f.debug_tuple("UpdateFavedStickers").field(v).finish(),
            Self::UpdateChannelReadMessagesContents(v) => f.debug_tuple("UpdateChannelReadMessagesContents").field(v).finish(),
            Self::UpdateContactsReset(v) => f.debug_tuple("UpdateContactsReset").field(v).finish(),
            Self::UpdateChannelAvailableMessages(v) => f.debug_tuple("UpdateChannelAvailableMessages").field(v).finish(),
            Self::UpdateDialogUnreadMark(v) => f.debug_tuple("UpdateDialogUnreadMark").field(v).finish(),
            Self::UpdateMessagePoll(v) => f.debug_tuple("UpdateMessagePoll").field(v).finish(),
            Self::UpdateChatDefaultBannedRights(v) => f.debug_tuple("UpdateChatDefaultBannedRights").field(v).finish(),
            Self::UpdateFolderPeers(v) => f.debug_tuple("UpdateFolderPeers").field(v).finish(),
            Self::UpdatePeerSettings(v) => f.debug_tuple("UpdatePeerSettings").field(v).finish(),
            Self::UpdatePeerLocated(v) => f.debug_tuple("UpdatePeerLocated").field(v).finish(),
            Self::UpdateNewScheduledMessage(v) => f.debug_tuple("UpdateNewScheduledMessage").field(v).finish(),
            Self::UpdateDeleteScheduledMessages(v) => f.debug_tuple("UpdateDeleteScheduledMessages").field(v).finish(),
            Self::UpdateTheme(v) => f.debug_tuple("UpdateTheme").field(v).finish(),
            Self::UpdateGeoLiveViewed(v) => f.debug_tuple("UpdateGeoLiveViewed").field(v).finish(),
            Self::UpdateLoginToken(v) => f.debug_tuple("UpdateLoginToken").field(v).finish(),
            Self::UpdateMessagePollVote(v) => f.debug_tuple("UpdateMessagePollVote").field(v).finish(),
            Self::UpdateDialogFilter(v) => f.debug_tuple("UpdateDialogFilter").field(v).finish(),
            Self::UpdateDialogFilterOrder(v) => f.debug_tuple("UpdateDialogFilterOrder").field(v).finish(),
            Self::UpdateDialogFilters(v) => f.debug_tuple("UpdateDialogFilters").field(v).finish(),
            Self::UpdatePhoneCallSignalingData(v) => f.debug_tuple("UpdatePhoneCallSignalingData").field(v).finish(),
            Self::UpdateChannelMessageForwards(v) => f.debug_tuple("UpdateChannelMessageForwards").field(v).finish(),
            Self::UpdateReadChannelDiscussionInbox(v) => f.debug_tuple("UpdateReadChannelDiscussionInbox").field(v).finish(),
            Self::UpdateReadChannelDiscussionOutbox(v) => f.debug_tuple("UpdateReadChannelDiscussionOutbox").field(v).finish(),
            Self::UpdatePeerBlocked(v) => f.debug_tuple("UpdatePeerBlocked").field(v).finish(),
            Self::UpdateChannelUserTyping(v) => f.debug_tuple("UpdateChannelUserTyping").field(v).finish(),
            Self::UpdatePinnedMessages(v) => f.debug_tuple("UpdatePinnedMessages").field(v).finish(),
            Self::UpdatePinnedChannelMessages(v) => f.debug_tuple("UpdatePinnedChannelMessages").field(v).finish(),
            Self::UpdateChat(v) => f.debug_tuple("UpdateChat").field(v).finish(),
            Self::UpdateGroupCallParticipants(v) => f.debug_tuple("UpdateGroupCallParticipants").field(v).finish(),
            Self::UpdateGroupCall(v) => f.debug_tuple("UpdateGroupCall").field(v).finish(),
            Self::UpdatePeerHistoryTTL(v) => f.debug_tuple("UpdatePeerHistoryTTL").field(v).finish(),
            Self::UpdateChatParticipant(v) => f.debug_tuple("UpdateChatParticipant").field(v).finish(),
            Self::UpdateChannelParticipant(v) => f.debug_tuple("UpdateChannelParticipant").field(v).finish(),
            Self::UpdateBotStopped(v) => f.debug_tuple("UpdateBotStopped").field(v).finish(),
            Self::UpdateGroupCallConnection(v) => f.debug_tuple("UpdateGroupCallConnection").field(v).finish(),
            Self::UpdateBotCommands(v) => f.debug_tuple("UpdateBotCommands").field(v).finish(),
            Self::UpdatePendingJoinRequests(v) => f.debug_tuple("UpdatePendingJoinRequests").field(v).finish(),
            Self::UpdateBotChatInviteRequester(v) => f.debug_tuple("UpdateBotChatInviteRequester").field(v).finish(),
            Self::UpdateMessageReactions(v) => f.debug_tuple("UpdateMessageReactions").field(v).finish(),
            Self::UpdateAttachMenuBots(v) => f.debug_tuple("UpdateAttachMenuBots").field(v).finish(),
            Self::UpdateWebViewResultSent(v) => f.debug_tuple("UpdateWebViewResultSent").field(v).finish(),
            Self::UpdateBotMenuButton(v) => f.debug_tuple("UpdateBotMenuButton").field(v).finish(),
            Self::UpdateSavedRingtones(v) => f.debug_tuple("UpdateSavedRingtones").field(v).finish(),
            Self::UpdateTranscribedAudio(v) => f.debug_tuple("UpdateTranscribedAudio").field(v).finish(),
            Self::UpdateReadFeaturedEmojiStickers(v) => f.debug_tuple("UpdateReadFeaturedEmojiStickers").field(v).finish(),
            Self::UpdateUserEmojiStatus(v) => f.debug_tuple("UpdateUserEmojiStatus").field(v).finish(),
            Self::UpdateRecentEmojiStatuses(v) => f.debug_tuple("UpdateRecentEmojiStatuses").field(v).finish(),
            Self::UpdateRecentReactions(v) => f.debug_tuple("UpdateRecentReactions").field(v).finish(),
            Self::UpdateMoveStickerSetToTop(v) => f.debug_tuple("UpdateMoveStickerSetToTop").field(v).finish(),
            Self::UpdateMessageExtendedMedia(v) => f.debug_tuple("UpdateMessageExtendedMedia").field(v).finish(),
            Self::UpdateUser(v) => f.debug_tuple("UpdateUser").field(v).finish(),
            Self::UpdateAutoSaveSettings(v) => f.debug_tuple("UpdateAutoSaveSettings").field(v).finish(),
            Self::UpdateStory(v) => f.debug_tuple("UpdateStory").field(v).finish(),
            Self::UpdateReadStories(v) => f.debug_tuple("UpdateReadStories").field(v).finish(),
            Self::UpdateStoryID(v) => f.debug_tuple("UpdateStoryID").field(v).finish(),
            Self::UpdateStoriesStealthMode(v) => f.debug_tuple("UpdateStoriesStealthMode").field(v).finish(),
            Self::UpdateSentStoryReaction(v) => f.debug_tuple("UpdateSentStoryReaction").field(v).finish(),
            Self::UpdateBotChatBoost(v) => f.debug_tuple("UpdateBotChatBoost").field(v).finish(),
            Self::UpdateChannelViewForumAsMessages(v) => f.debug_tuple("UpdateChannelViewForumAsMessages").field(v).finish(),
            Self::UpdatePeerWallpaper(v) => f.debug_tuple("UpdatePeerWallpaper").field(v).finish(),
            Self::UpdateBotMessageReaction(v) => f.debug_tuple("UpdateBotMessageReaction").field(v).finish(),
            Self::UpdateBotMessageReactions(v) => f.debug_tuple("UpdateBotMessageReactions").field(v).finish(),
            Self::UpdateSavedDialogPinned(v) => f.debug_tuple("UpdateSavedDialogPinned").field(v).finish(),
            Self::UpdatePinnedSavedDialogs(v) => f.debug_tuple("UpdatePinnedSavedDialogs").field(v).finish(),
            Self::UpdateSavedReactionTags(v) => f.debug_tuple("UpdateSavedReactionTags").field(v).finish(),
            Self::UpdateSmsJob(v) => f.debug_tuple("UpdateSmsJob").field(v).finish(),
            Self::UpdateQuickReplies(v) => f.debug_tuple("UpdateQuickReplies").field(v).finish(),
            Self::UpdateNewQuickReply(v) => f.debug_tuple("UpdateNewQuickReply").field(v).finish(),
            Self::UpdateDeleteQuickReply(v) => f.debug_tuple("UpdateDeleteQuickReply").field(v).finish(),
            Self::UpdateQuickReplyMessage(v) => f.debug_tuple("UpdateQuickReplyMessage").field(v).finish(),
            Self::UpdateDeleteQuickReplyMessages(v) => f.debug_tuple("UpdateDeleteQuickReplyMessages").field(v).finish(),
            Self::UpdateBotBusinessConnect(v) => f.debug_tuple("UpdateBotBusinessConnect").field(v).finish(),
            Self::UpdateBotNewBusinessMessage(v) => f.debug_tuple("UpdateBotNewBusinessMessage").field(v).finish(),
            Self::UpdateBotEditBusinessMessage(v) => f.debug_tuple("UpdateBotEditBusinessMessage").field(v).finish(),
            Self::UpdateBotDeleteBusinessMessage(v) => f.debug_tuple("UpdateBotDeleteBusinessMessage").field(v).finish(),
            Self::UpdateNewStoryReaction(v) => f.debug_tuple("UpdateNewStoryReaction").field(v).finish(),
            Self::UpdateStarsBalance(v) => f.debug_tuple("UpdateStarsBalance").field(v).finish(),
            Self::UpdateBusinessBotCallbackQuery(v) => f.debug_tuple("UpdateBusinessBotCallbackQuery").field(v).finish(),
            Self::UpdateStarsRevenueStatus(v) => f.debug_tuple("UpdateStarsRevenueStatus").field(v).finish(),
            Self::UpdateBotPurchasedPaidMedia(v) => f.debug_tuple("UpdateBotPurchasedPaidMedia").field(v).finish(),
            Self::UpdatePaidReactionPrivacy(v) => f.debug_tuple("UpdatePaidReactionPrivacy").field(v).finish(),
            Self::UpdateSentPhoneCode(v) => f.debug_tuple("UpdateSentPhoneCode").field(v).finish(),
            Self::UpdateGroupCallChainBlocks(v) => f.debug_tuple("UpdateGroupCallChainBlocks").field(v).finish(),
            Self::UpdateReadMonoForumInbox(v) => f.debug_tuple("UpdateReadMonoForumInbox").field(v).finish(),
            Self::UpdateReadMonoForumOutbox(v) => f.debug_tuple("UpdateReadMonoForumOutbox").field(v).finish(),
            Self::UpdateMonoForumNoPaidException(v) => f.debug_tuple("UpdateMonoForumNoPaidException").field(v).finish(),
            Self::UpdateGroupCallMessage(v) => f.debug_tuple("UpdateGroupCallMessage").field(v).finish(),
            Self::UpdateGroupCallEncryptedMessage(v) => f.debug_tuple("UpdateGroupCallEncryptedMessage").field(v).finish(),
            Self::UpdatePinnedForumTopic(v) => f.debug_tuple("UpdatePinnedForumTopic").field(v).finish(),
            Self::UpdatePinnedForumTopics(v) => f.debug_tuple("UpdatePinnedForumTopics").field(v).finish(),
            Self::UpdateDeleteGroupCallMessages(v) => f.debug_tuple("UpdateDeleteGroupCallMessages").field(v).finish(),
            Self::UpdateStarGiftAuctionState(v) => f.debug_tuple("UpdateStarGiftAuctionState").field(v).finish(),
            Self::UpdateStarGiftAuctionUserState(v) => f.debug_tuple("UpdateStarGiftAuctionUserState").field(v).finish(),
            Self::UpdateEmojiGameInfo(v) => f.debug_tuple("UpdateEmojiGameInfo").field(v).finish(),
            Self::UpdateStarGiftCraftFail(v) => f.debug_tuple("UpdateStarGiftCraftFail").field(v).finish(),
            Self::UpdateChatParticipantRank(v) => f.debug_tuple("UpdateChatParticipantRank").field(v).finish(),
            Self::UpdateManagedBot(v) => f.debug_tuple("UpdateManagedBot").field(v).finish(),
            Self::UpdateBotGuestChatQuery(v) => f.debug_tuple("UpdateBotGuestChatQuery").field(v).finish(),
            Self::UpdateAiComposeTones(v) => f.debug_tuple("UpdateAiComposeTones").field(v).finish(),
        }
    }
}
impl crate::Serialize for Update {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::UpdateNewMessage(v) => v.serialize(out),
            Self::UpdateMessageID(v) => v.serialize(out),
            Self::UpdateDeleteMessages(v) => v.serialize(out),
            Self::UpdateUserTyping(v) => v.serialize(out),
            Self::UpdateChatUserTyping(v) => v.serialize(out),
            Self::UpdateChatParticipants(v) => v.serialize(out),
            Self::UpdateUserStatus(v) => v.serialize(out),
            Self::UpdateUserName(v) => v.serialize(out),
            Self::UpdateNewAuthorization(v) => v.serialize(out),
            Self::UpdateNewEncryptedMessage(v) => v.serialize(out),
            Self::UpdateEncryptedChatTyping(v) => v.serialize(out),
            Self::UpdateEncryption(v) => v.serialize(out),
            Self::UpdateEncryptedMessagesRead(v) => v.serialize(out),
            Self::UpdateChatParticipantAdd(v) => v.serialize(out),
            Self::UpdateChatParticipantDelete(v) => v.serialize(out),
            Self::UpdateDcOptions(v) => v.serialize(out),
            Self::UpdateNotifySettings(v) => v.serialize(out),
            Self::UpdateServiceNotification(v) => v.serialize(out),
            Self::UpdatePrivacy(v) => v.serialize(out),
            Self::UpdateUserPhone(v) => v.serialize(out),
            Self::UpdateReadHistoryInbox(v) => v.serialize(out),
            Self::UpdateReadHistoryOutbox(v) => v.serialize(out),
            Self::UpdateWebPage(v) => v.serialize(out),
            Self::UpdateReadMessagesContents(v) => v.serialize(out),
            Self::UpdateChannelTooLong(v) => v.serialize(out),
            Self::UpdateChannel(v) => v.serialize(out),
            Self::UpdateNewChannelMessage(v) => v.serialize(out),
            Self::UpdateReadChannelInbox(v) => v.serialize(out),
            Self::UpdateDeleteChannelMessages(v) => v.serialize(out),
            Self::UpdateChannelMessageViews(v) => v.serialize(out),
            Self::UpdateChatParticipantAdmin(v) => v.serialize(out),
            Self::UpdateNewStickerSet(v) => v.serialize(out),
            Self::UpdateStickerSetsOrder(v) => v.serialize(out),
            Self::UpdateStickerSets(v) => v.serialize(out),
            Self::UpdateSavedGifs(v) => v.serialize(out),
            Self::UpdateBotInlineQuery(v) => v.serialize(out),
            Self::UpdateBotInlineSend(v) => v.serialize(out),
            Self::UpdateEditChannelMessage(v) => v.serialize(out),
            Self::UpdateBotCallbackQuery(v) => v.serialize(out),
            Self::UpdateEditMessage(v) => v.serialize(out),
            Self::UpdateInlineBotCallbackQuery(v) => v.serialize(out),
            Self::UpdateReadChannelOutbox(v) => v.serialize(out),
            Self::UpdateDraftMessage(v) => v.serialize(out),
            Self::UpdateReadFeaturedStickers(v) => v.serialize(out),
            Self::UpdateRecentStickers(v) => v.serialize(out),
            Self::UpdateConfig(v) => v.serialize(out),
            Self::UpdatePtsChanged(v) => v.serialize(out),
            Self::UpdateChannelWebPage(v) => v.serialize(out),
            Self::UpdateDialogPinned(v) => v.serialize(out),
            Self::UpdatePinnedDialogs(v) => v.serialize(out),
            Self::UpdateBotWebhookJSON(v) => v.serialize(out),
            Self::UpdateBotWebhookJSONQuery(v) => v.serialize(out),
            Self::UpdateBotShippingQuery(v) => v.serialize(out),
            Self::UpdateBotPrecheckoutQuery(v) => v.serialize(out),
            Self::UpdatePhoneCall(v) => v.serialize(out),
            Self::UpdateLangPackTooLong(v) => v.serialize(out),
            Self::UpdateLangPack(v) => v.serialize(out),
            Self::UpdateFavedStickers(v) => v.serialize(out),
            Self::UpdateChannelReadMessagesContents(v) => v.serialize(out),
            Self::UpdateContactsReset(v) => v.serialize(out),
            Self::UpdateChannelAvailableMessages(v) => v.serialize(out),
            Self::UpdateDialogUnreadMark(v) => v.serialize(out),
            Self::UpdateMessagePoll(v) => v.serialize(out),
            Self::UpdateChatDefaultBannedRights(v) => v.serialize(out),
            Self::UpdateFolderPeers(v) => v.serialize(out),
            Self::UpdatePeerSettings(v) => v.serialize(out),
            Self::UpdatePeerLocated(v) => v.serialize(out),
            Self::UpdateNewScheduledMessage(v) => v.serialize(out),
            Self::UpdateDeleteScheduledMessages(v) => v.serialize(out),
            Self::UpdateTheme(v) => v.serialize(out),
            Self::UpdateGeoLiveViewed(v) => v.serialize(out),
            Self::UpdateLoginToken(v) => v.serialize(out),
            Self::UpdateMessagePollVote(v) => v.serialize(out),
            Self::UpdateDialogFilter(v) => v.serialize(out),
            Self::UpdateDialogFilterOrder(v) => v.serialize(out),
            Self::UpdateDialogFilters(v) => v.serialize(out),
            Self::UpdatePhoneCallSignalingData(v) => v.serialize(out),
            Self::UpdateChannelMessageForwards(v) => v.serialize(out),
            Self::UpdateReadChannelDiscussionInbox(v) => v.serialize(out),
            Self::UpdateReadChannelDiscussionOutbox(v) => v.serialize(out),
            Self::UpdatePeerBlocked(v) => v.serialize(out),
            Self::UpdateChannelUserTyping(v) => v.serialize(out),
            Self::UpdatePinnedMessages(v) => v.serialize(out),
            Self::UpdatePinnedChannelMessages(v) => v.serialize(out),
            Self::UpdateChat(v) => v.serialize(out),
            Self::UpdateGroupCallParticipants(v) => v.serialize(out),
            Self::UpdateGroupCall(v) => v.serialize(out),
            Self::UpdatePeerHistoryTTL(v) => v.serialize(out),
            Self::UpdateChatParticipant(v) => v.serialize(out),
            Self::UpdateChannelParticipant(v) => v.serialize(out),
            Self::UpdateBotStopped(v) => v.serialize(out),
            Self::UpdateGroupCallConnection(v) => v.serialize(out),
            Self::UpdateBotCommands(v) => v.serialize(out),
            Self::UpdatePendingJoinRequests(v) => v.serialize(out),
            Self::UpdateBotChatInviteRequester(v) => v.serialize(out),
            Self::UpdateMessageReactions(v) => v.serialize(out),
            Self::UpdateAttachMenuBots(v) => v.serialize(out),
            Self::UpdateWebViewResultSent(v) => v.serialize(out),
            Self::UpdateBotMenuButton(v) => v.serialize(out),
            Self::UpdateSavedRingtones(v) => v.serialize(out),
            Self::UpdateTranscribedAudio(v) => v.serialize(out),
            Self::UpdateReadFeaturedEmojiStickers(v) => v.serialize(out),
            Self::UpdateUserEmojiStatus(v) => v.serialize(out),
            Self::UpdateRecentEmojiStatuses(v) => v.serialize(out),
            Self::UpdateRecentReactions(v) => v.serialize(out),
            Self::UpdateMoveStickerSetToTop(v) => v.serialize(out),
            Self::UpdateMessageExtendedMedia(v) => v.serialize(out),
            Self::UpdateUser(v) => v.serialize(out),
            Self::UpdateAutoSaveSettings(v) => v.serialize(out),
            Self::UpdateStory(v) => v.serialize(out),
            Self::UpdateReadStories(v) => v.serialize(out),
            Self::UpdateStoryID(v) => v.serialize(out),
            Self::UpdateStoriesStealthMode(v) => v.serialize(out),
            Self::UpdateSentStoryReaction(v) => v.serialize(out),
            Self::UpdateBotChatBoost(v) => v.serialize(out),
            Self::UpdateChannelViewForumAsMessages(v) => v.serialize(out),
            Self::UpdatePeerWallpaper(v) => v.serialize(out),
            Self::UpdateBotMessageReaction(v) => v.serialize(out),
            Self::UpdateBotMessageReactions(v) => v.serialize(out),
            Self::UpdateSavedDialogPinned(v) => v.serialize(out),
            Self::UpdatePinnedSavedDialogs(v) => v.serialize(out),
            Self::UpdateSavedReactionTags(v) => v.serialize(out),
            Self::UpdateSmsJob(v) => v.serialize(out),
            Self::UpdateQuickReplies(v) => v.serialize(out),
            Self::UpdateNewQuickReply(v) => v.serialize(out),
            Self::UpdateDeleteQuickReply(v) => v.serialize(out),
            Self::UpdateQuickReplyMessage(v) => v.serialize(out),
            Self::UpdateDeleteQuickReplyMessages(v) => v.serialize(out),
            Self::UpdateBotBusinessConnect(v) => v.serialize(out),
            Self::UpdateBotNewBusinessMessage(v) => v.serialize(out),
            Self::UpdateBotEditBusinessMessage(v) => v.serialize(out),
            Self::UpdateBotDeleteBusinessMessage(v) => v.serialize(out),
            Self::UpdateNewStoryReaction(v) => v.serialize(out),
            Self::UpdateStarsBalance(v) => v.serialize(out),
            Self::UpdateBusinessBotCallbackQuery(v) => v.serialize(out),
            Self::UpdateStarsRevenueStatus(v) => v.serialize(out),
            Self::UpdateBotPurchasedPaidMedia(v) => v.serialize(out),
            Self::UpdatePaidReactionPrivacy(v) => v.serialize(out),
            Self::UpdateSentPhoneCode(v) => v.serialize(out),
            Self::UpdateGroupCallChainBlocks(v) => v.serialize(out),
            Self::UpdateReadMonoForumInbox(v) => v.serialize(out),
            Self::UpdateReadMonoForumOutbox(v) => v.serialize(out),
            Self::UpdateMonoForumNoPaidException(v) => v.serialize(out),
            Self::UpdateGroupCallMessage(v) => v.serialize(out),
            Self::UpdateGroupCallEncryptedMessage(v) => v.serialize(out),
            Self::UpdatePinnedForumTopic(v) => v.serialize(out),
            Self::UpdatePinnedForumTopics(v) => v.serialize(out),
            Self::UpdateDeleteGroupCallMessages(v) => v.serialize(out),
            Self::UpdateStarGiftAuctionState(v) => v.serialize(out),
            Self::UpdateStarGiftAuctionUserState(v) => v.serialize(out),
            Self::UpdateEmojiGameInfo(v) => v.serialize(out),
            Self::UpdateStarGiftCraftFail(v) => v.serialize(out),
            Self::UpdateChatParticipantRank(v) => v.serialize(out),
            Self::UpdateManagedBot(v) => v.serialize(out),
            Self::UpdateBotGuestChatQuery(v) => v.serialize(out),
            Self::UpdateAiComposeTones(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for Update {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1f2b0afd => Ok(Self::UpdateNewMessage(Box::new(<crate::generated::types::UpdateNewMessageConstructor>::deserialize_depth(input, depth)?))),
            0x4e90bfd6 => Ok(Self::UpdateMessageID(Box::new(<crate::generated::types::UpdateMessageIDConstructor>::deserialize_depth(input, depth)?))),
            0xa20db0e5 => Ok(Self::UpdateDeleteMessages(Box::new(<crate::generated::types::UpdateDeleteMessagesConstructor>::deserialize_depth(input, depth)?))),
            0x2a17bf5c => Ok(Self::UpdateUserTyping(Box::new(<crate::generated::types::UpdateUserTypingConstructor>::deserialize_depth(input, depth)?))),
            0x83487af0 => Ok(Self::UpdateChatUserTyping(Box::new(<crate::generated::types::UpdateChatUserTypingConstructor>::deserialize_depth(input, depth)?))),
            0x07761198 => Ok(Self::UpdateChatParticipants(Box::new(<crate::generated::types::UpdateChatParticipantsConstructor>::deserialize_depth(input, depth)?))),
            0xe5bdf8de => Ok(Self::UpdateUserStatus(Box::new(<crate::generated::types::UpdateUserStatusConstructor>::deserialize_depth(input, depth)?))),
            0xa7848924 => Ok(Self::UpdateUserName(Box::new(<crate::generated::types::UpdateUserNameConstructor>::deserialize_depth(input, depth)?))),
            0x8951abef => Ok(Self::UpdateNewAuthorization(Box::new(<crate::generated::types::UpdateNewAuthorizationConstructor>::deserialize_depth(input, depth)?))),
            0x12bcbd9a => Ok(Self::UpdateNewEncryptedMessage(Box::new(<crate::generated::types::UpdateNewEncryptedMessageConstructor>::deserialize_depth(input, depth)?))),
            0x1710f156 => Ok(Self::UpdateEncryptedChatTyping(Box::new(<crate::generated::types::UpdateEncryptedChatTypingConstructor>::deserialize_depth(input, depth)?))),
            0xb4a2e88d => Ok(Self::UpdateEncryption(Box::new(<crate::generated::types::UpdateEncryptionConstructor>::deserialize_depth(input, depth)?))),
            0x38fe25b7 => Ok(Self::UpdateEncryptedMessagesRead(Box::new(<crate::generated::types::UpdateEncryptedMessagesReadConstructor>::deserialize_depth(input, depth)?))),
            0x3dda5451 => Ok(Self::UpdateChatParticipantAdd(Box::new(<crate::generated::types::UpdateChatParticipantAddConstructor>::deserialize_depth(input, depth)?))),
            0xe32f3d77 => Ok(Self::UpdateChatParticipantDelete(Box::new(<crate::generated::types::UpdateChatParticipantDeleteConstructor>::deserialize_depth(input, depth)?))),
            0x8e5e9873 => Ok(Self::UpdateDcOptions(Box::new(<crate::generated::types::UpdateDcOptionsConstructor>::deserialize_depth(input, depth)?))),
            0xbec268ef => Ok(Self::UpdateNotifySettings(Box::new(<crate::generated::types::UpdateNotifySettingsConstructor>::deserialize_depth(input, depth)?))),
            0xebe46819 => Ok(Self::UpdateServiceNotification(Box::new(<crate::generated::types::UpdateServiceNotificationConstructor>::deserialize_depth(input, depth)?))),
            0xee3b272a => Ok(Self::UpdatePrivacy(Box::new(<crate::generated::types::UpdatePrivacyConstructor>::deserialize_depth(input, depth)?))),
            0x05492a13 => Ok(Self::UpdateUserPhone(Box::new(<crate::generated::types::UpdateUserPhoneConstructor>::deserialize_depth(input, depth)?))),
            0x9e84bc99 => Ok(Self::UpdateReadHistoryInbox(Box::new(<crate::generated::types::UpdateReadHistoryInboxConstructor>::deserialize_depth(input, depth)?))),
            0x2f2f21bf => Ok(Self::UpdateReadHistoryOutbox(Box::new(<crate::generated::types::UpdateReadHistoryOutboxConstructor>::deserialize_depth(input, depth)?))),
            0x7f891213 => Ok(Self::UpdateWebPage(Box::new(<crate::generated::types::UpdateWebPageConstructor>::deserialize_depth(input, depth)?))),
            0xf8227181 => Ok(Self::UpdateReadMessagesContents(Box::new(<crate::generated::types::UpdateReadMessagesContentsConstructor>::deserialize_depth(input, depth)?))),
            0x108d941f => Ok(Self::UpdateChannelTooLong(Box::new(<crate::generated::types::UpdateChannelTooLongConstructor>::deserialize_depth(input, depth)?))),
            0x635b4c09 => Ok(Self::UpdateChannel(Box::new(<crate::generated::types::UpdateChannelConstructor>::deserialize_depth(input, depth)?))),
            0x62ba04d9 => Ok(Self::UpdateNewChannelMessage(Box::new(<crate::generated::types::UpdateNewChannelMessageConstructor>::deserialize_depth(input, depth)?))),
            0x922e6e10 => Ok(Self::UpdateReadChannelInbox(Box::new(<crate::generated::types::UpdateReadChannelInboxConstructor>::deserialize_depth(input, depth)?))),
            0xc32d5b12 => Ok(Self::UpdateDeleteChannelMessages(Box::new(<crate::generated::types::UpdateDeleteChannelMessagesConstructor>::deserialize_depth(input, depth)?))),
            0xf226ac08 => Ok(Self::UpdateChannelMessageViews(Box::new(<crate::generated::types::UpdateChannelMessageViewsConstructor>::deserialize_depth(input, depth)?))),
            0xd7ca61a2 => Ok(Self::UpdateChatParticipantAdmin(Box::new(<crate::generated::types::UpdateChatParticipantAdminConstructor>::deserialize_depth(input, depth)?))),
            0x688a30aa => Ok(Self::UpdateNewStickerSet(Box::new(<crate::generated::types::UpdateNewStickerSetConstructor>::deserialize_depth(input, depth)?))),
            0x0bb2d201 => Ok(Self::UpdateStickerSetsOrder(Box::new(<crate::generated::types::UpdateStickerSetsOrderConstructor>::deserialize_depth(input, depth)?))),
            0x31c24808 => Ok(Self::UpdateStickerSets(Box::new(<crate::generated::types::UpdateStickerSetsConstructor>::deserialize_depth(input, depth)?))),
            0x9375341e => Ok(Self::UpdateSavedGifs(Box::new(<crate::generated::types::UpdateSavedGifsConstructor>::deserialize_depth(input, depth)?))),
            0x496f379c => Ok(Self::UpdateBotInlineQuery(Box::new(<crate::generated::types::UpdateBotInlineQueryConstructor>::deserialize_depth(input, depth)?))),
            0x12f12a07 => Ok(Self::UpdateBotInlineSend(Box::new(<crate::generated::types::UpdateBotInlineSendConstructor>::deserialize_depth(input, depth)?))),
            0x1b3f4df7 => Ok(Self::UpdateEditChannelMessage(Box::new(<crate::generated::types::UpdateEditChannelMessageConstructor>::deserialize_depth(input, depth)?))),
            0xb9cfc48d => Ok(Self::UpdateBotCallbackQuery(Box::new(<crate::generated::types::UpdateBotCallbackQueryConstructor>::deserialize_depth(input, depth)?))),
            0xe40370a3 => Ok(Self::UpdateEditMessage(Box::new(<crate::generated::types::UpdateEditMessageConstructor>::deserialize_depth(input, depth)?))),
            0x691e9052 => Ok(Self::UpdateInlineBotCallbackQuery(Box::new(<crate::generated::types::UpdateInlineBotCallbackQueryConstructor>::deserialize_depth(input, depth)?))),
            0xb75f99a9 => Ok(Self::UpdateReadChannelOutbox(Box::new(<crate::generated::types::UpdateReadChannelOutboxConstructor>::deserialize_depth(input, depth)?))),
            0xedfc111e => Ok(Self::UpdateDraftMessage(Box::new(<crate::generated::types::UpdateDraftMessageConstructor>::deserialize_depth(input, depth)?))),
            0x571d2742 => Ok(Self::UpdateReadFeaturedStickers(Box::new(<crate::generated::types::UpdateReadFeaturedStickersConstructor>::deserialize_depth(input, depth)?))),
            0x9a422c20 => Ok(Self::UpdateRecentStickers(Box::new(<crate::generated::types::UpdateRecentStickersConstructor>::deserialize_depth(input, depth)?))),
            0xa229dd06 => Ok(Self::UpdateConfig(Box::new(<crate::generated::types::UpdateConfigConstructor>::deserialize_depth(input, depth)?))),
            0x3354678f => Ok(Self::UpdatePtsChanged(Box::new(<crate::generated::types::UpdatePtsChangedConstructor>::deserialize_depth(input, depth)?))),
            0x2f2ba99f => Ok(Self::UpdateChannelWebPage(Box::new(<crate::generated::types::UpdateChannelWebPageConstructor>::deserialize_depth(input, depth)?))),
            0x6e6fe51c => Ok(Self::UpdateDialogPinned(Box::new(<crate::generated::types::UpdateDialogPinnedConstructor>::deserialize_depth(input, depth)?))),
            0xfa0f3ca2 => Ok(Self::UpdatePinnedDialogs(Box::new(<crate::generated::types::UpdatePinnedDialogsConstructor>::deserialize_depth(input, depth)?))),
            0x8317c0c3 => Ok(Self::UpdateBotWebhookJSON(Box::new(<crate::generated::types::UpdateBotWebhookJSONConstructor>::deserialize_depth(input, depth)?))),
            0x9b9240a6 => Ok(Self::UpdateBotWebhookJSONQuery(Box::new(<crate::generated::types::UpdateBotWebhookJSONQueryConstructor>::deserialize_depth(input, depth)?))),
            0xb5aefd7d => Ok(Self::UpdateBotShippingQuery(Box::new(<crate::generated::types::UpdateBotShippingQueryConstructor>::deserialize_depth(input, depth)?))),
            0x8caa9a96 => Ok(Self::UpdateBotPrecheckoutQuery(Box::new(<crate::generated::types::UpdateBotPrecheckoutQueryConstructor>::deserialize_depth(input, depth)?))),
            0xab0f6b1e => Ok(Self::UpdatePhoneCall(Box::new(<crate::generated::types::UpdatePhoneCallConstructor>::deserialize_depth(input, depth)?))),
            0x46560264 => Ok(Self::UpdateLangPackTooLong(Box::new(<crate::generated::types::UpdateLangPackTooLongConstructor>::deserialize_depth(input, depth)?))),
            0x56022f4d => Ok(Self::UpdateLangPack(Box::new(<crate::generated::types::UpdateLangPackConstructor>::deserialize_depth(input, depth)?))),
            0xe511996d => Ok(Self::UpdateFavedStickers(Box::new(<crate::generated::types::UpdateFavedStickersConstructor>::deserialize_depth(input, depth)?))),
            0x25f324f7 => Ok(Self::UpdateChannelReadMessagesContents(Box::new(<crate::generated::types::UpdateChannelReadMessagesContentsConstructor>::deserialize_depth(input, depth)?))),
            0x7084a7be => Ok(Self::UpdateContactsReset(Box::new(<crate::generated::types::UpdateContactsResetConstructor>::deserialize_depth(input, depth)?))),
            0xb23fc698 => Ok(Self::UpdateChannelAvailableMessages(Box::new(<crate::generated::types::UpdateChannelAvailableMessagesConstructor>::deserialize_depth(input, depth)?))),
            0xb658f23e => Ok(Self::UpdateDialogUnreadMark(Box::new(<crate::generated::types::UpdateDialogUnreadMarkConstructor>::deserialize_depth(input, depth)?))),
            0xd64c522b => Ok(Self::UpdateMessagePoll(Box::new(<crate::generated::types::UpdateMessagePollConstructor>::deserialize_depth(input, depth)?))),
            0x54c01850 => Ok(Self::UpdateChatDefaultBannedRights(Box::new(<crate::generated::types::UpdateChatDefaultBannedRightsConstructor>::deserialize_depth(input, depth)?))),
            0x19360dc0 => Ok(Self::UpdateFolderPeers(Box::new(<crate::generated::types::UpdateFolderPeersConstructor>::deserialize_depth(input, depth)?))),
            0x6a7e7366 => Ok(Self::UpdatePeerSettings(Box::new(<crate::generated::types::UpdatePeerSettingsConstructor>::deserialize_depth(input, depth)?))),
            0xb4afcfb0 => Ok(Self::UpdatePeerLocated(Box::new(<crate::generated::types::UpdatePeerLocatedConstructor>::deserialize_depth(input, depth)?))),
            0x39a51dfb => Ok(Self::UpdateNewScheduledMessage(Box::new(<crate::generated::types::UpdateNewScheduledMessageConstructor>::deserialize_depth(input, depth)?))),
            0xf2a71983 => Ok(Self::UpdateDeleteScheduledMessages(Box::new(<crate::generated::types::UpdateDeleteScheduledMessagesConstructor>::deserialize_depth(input, depth)?))),
            0x8216fba3 => Ok(Self::UpdateTheme(Box::new(<crate::generated::types::UpdateThemeConstructor>::deserialize_depth(input, depth)?))),
            0x871fb939 => Ok(Self::UpdateGeoLiveViewed(Box::new(<crate::generated::types::UpdateGeoLiveViewedConstructor>::deserialize_depth(input, depth)?))),
            0x564fe691 => Ok(Self::UpdateLoginToken(Box::new(<crate::generated::types::UpdateLoginTokenConstructor>::deserialize_depth(input, depth)?))),
            0x7699f014 => Ok(Self::UpdateMessagePollVote(Box::new(<crate::generated::types::UpdateMessagePollVoteConstructor>::deserialize_depth(input, depth)?))),
            0x26ffde7d => Ok(Self::UpdateDialogFilter(Box::new(<crate::generated::types::UpdateDialogFilterConstructor>::deserialize_depth(input, depth)?))),
            0xa5d72105 => Ok(Self::UpdateDialogFilterOrder(Box::new(<crate::generated::types::UpdateDialogFilterOrderConstructor>::deserialize_depth(input, depth)?))),
            0x3504914f => Ok(Self::UpdateDialogFilters(Box::new(<crate::generated::types::UpdateDialogFiltersConstructor>::deserialize_depth(input, depth)?))),
            0x2661bf09 => Ok(Self::UpdatePhoneCallSignalingData(Box::new(<crate::generated::types::UpdatePhoneCallSignalingDataConstructor>::deserialize_depth(input, depth)?))),
            0xd29a27f4 => Ok(Self::UpdateChannelMessageForwards(Box::new(<crate::generated::types::UpdateChannelMessageForwardsConstructor>::deserialize_depth(input, depth)?))),
            0xd6b19546 => Ok(Self::UpdateReadChannelDiscussionInbox(Box::new(<crate::generated::types::UpdateReadChannelDiscussionInboxConstructor>::deserialize_depth(input, depth)?))),
            0x695c9e7c => Ok(Self::UpdateReadChannelDiscussionOutbox(Box::new(<crate::generated::types::UpdateReadChannelDiscussionOutboxConstructor>::deserialize_depth(input, depth)?))),
            0xebe07752 => Ok(Self::UpdatePeerBlocked(Box::new(<crate::generated::types::UpdatePeerBlockedConstructor>::deserialize_depth(input, depth)?))),
            0x8c88c923 => Ok(Self::UpdateChannelUserTyping(Box::new(<crate::generated::types::UpdateChannelUserTypingConstructor>::deserialize_depth(input, depth)?))),
            0xed85eab5 => Ok(Self::UpdatePinnedMessages(Box::new(<crate::generated::types::UpdatePinnedMessagesConstructor>::deserialize_depth(input, depth)?))),
            0x5bb98608 => Ok(Self::UpdatePinnedChannelMessages(Box::new(<crate::generated::types::UpdatePinnedChannelMessagesConstructor>::deserialize_depth(input, depth)?))),
            0xf89a6a4e => Ok(Self::UpdateChat(Box::new(<crate::generated::types::UpdateChatConstructor>::deserialize_depth(input, depth)?))),
            0xf2ebdb4e => Ok(Self::UpdateGroupCallParticipants(Box::new(<crate::generated::types::UpdateGroupCallParticipantsConstructor>::deserialize_depth(input, depth)?))),
            0x9d2216e0 => Ok(Self::UpdateGroupCall(Box::new(<crate::generated::types::UpdateGroupCallConstructor>::deserialize_depth(input, depth)?))),
            0xbb9bb9a5 => Ok(Self::UpdatePeerHistoryTTL(Box::new(<crate::generated::types::UpdatePeerHistoryTTLConstructor>::deserialize_depth(input, depth)?))),
            0xd087663a => Ok(Self::UpdateChatParticipant(Box::new(<crate::generated::types::UpdateChatParticipantConstructor>::deserialize_depth(input, depth)?))),
            0x985d3abb => Ok(Self::UpdateChannelParticipant(Box::new(<crate::generated::types::UpdateChannelParticipantConstructor>::deserialize_depth(input, depth)?))),
            0xc4870a49 => Ok(Self::UpdateBotStopped(Box::new(<crate::generated::types::UpdateBotStoppedConstructor>::deserialize_depth(input, depth)?))),
            0x0b783982 => Ok(Self::UpdateGroupCallConnection(Box::new(<crate::generated::types::UpdateGroupCallConnectionConstructor>::deserialize_depth(input, depth)?))),
            0x4d712f2e => Ok(Self::UpdateBotCommands(Box::new(<crate::generated::types::UpdateBotCommandsConstructor>::deserialize_depth(input, depth)?))),
            0x7063c3db => Ok(Self::UpdatePendingJoinRequests(Box::new(<crate::generated::types::UpdatePendingJoinRequestsConstructor>::deserialize_depth(input, depth)?))),
            0x11dfa986 => Ok(Self::UpdateBotChatInviteRequester(Box::new(<crate::generated::types::UpdateBotChatInviteRequesterConstructor>::deserialize_depth(input, depth)?))),
            0x1e297bfa => Ok(Self::UpdateMessageReactions(Box::new(<crate::generated::types::UpdateMessageReactionsConstructor>::deserialize_depth(input, depth)?))),
            0x17b7a20b => Ok(Self::UpdateAttachMenuBots(Box::new(<crate::generated::types::UpdateAttachMenuBotsConstructor>::deserialize_depth(input, depth)?))),
            0x1592b79d => Ok(Self::UpdateWebViewResultSent(Box::new(<crate::generated::types::UpdateWebViewResultSentConstructor>::deserialize_depth(input, depth)?))),
            0x14b85813 => Ok(Self::UpdateBotMenuButton(Box::new(<crate::generated::types::UpdateBotMenuButtonConstructor>::deserialize_depth(input, depth)?))),
            0x74d8be99 => Ok(Self::UpdateSavedRingtones(Box::new(<crate::generated::types::UpdateSavedRingtonesConstructor>::deserialize_depth(input, depth)?))),
            0x0084cd5a => Ok(Self::UpdateTranscribedAudio(Box::new(<crate::generated::types::UpdateTranscribedAudioConstructor>::deserialize_depth(input, depth)?))),
            0xfb4c496c => Ok(Self::UpdateReadFeaturedEmojiStickers(Box::new(<crate::generated::types::UpdateReadFeaturedEmojiStickersConstructor>::deserialize_depth(input, depth)?))),
            0x28373599 => Ok(Self::UpdateUserEmojiStatus(Box::new(<crate::generated::types::UpdateUserEmojiStatusConstructor>::deserialize_depth(input, depth)?))),
            0x30f443db => Ok(Self::UpdateRecentEmojiStatuses(Box::new(<crate::generated::types::UpdateRecentEmojiStatusesConstructor>::deserialize_depth(input, depth)?))),
            0x6f7863f4 => Ok(Self::UpdateRecentReactions(Box::new(<crate::generated::types::UpdateRecentReactionsConstructor>::deserialize_depth(input, depth)?))),
            0x86fccf85 => Ok(Self::UpdateMoveStickerSetToTop(Box::new(<crate::generated::types::UpdateMoveStickerSetToTopConstructor>::deserialize_depth(input, depth)?))),
            0xd5a41724 => Ok(Self::UpdateMessageExtendedMedia(Box::new(<crate::generated::types::UpdateMessageExtendedMediaConstructor>::deserialize_depth(input, depth)?))),
            0x20529438 => Ok(Self::UpdateUser(Box::new(<crate::generated::types::UpdateUserConstructor>::deserialize_depth(input, depth)?))),
            0xec05b097 => Ok(Self::UpdateAutoSaveSettings(Box::new(<crate::generated::types::UpdateAutoSaveSettingsConstructor>::deserialize_depth(input, depth)?))),
            0x75b3b798 => Ok(Self::UpdateStory(Box::new(<crate::generated::types::UpdateStoryConstructor>::deserialize_depth(input, depth)?))),
            0xf74e932b => Ok(Self::UpdateReadStories(Box::new(<crate::generated::types::UpdateReadStoriesConstructor>::deserialize_depth(input, depth)?))),
            0x1bf335b9 => Ok(Self::UpdateStoryID(Box::new(<crate::generated::types::UpdateStoryIDConstructor>::deserialize_depth(input, depth)?))),
            0x2c084dc1 => Ok(Self::UpdateStoriesStealthMode(Box::new(<crate::generated::types::UpdateStoriesStealthModeConstructor>::deserialize_depth(input, depth)?))),
            0x7d627683 => Ok(Self::UpdateSentStoryReaction(Box::new(<crate::generated::types::UpdateSentStoryReactionConstructor>::deserialize_depth(input, depth)?))),
            0x904dd49c => Ok(Self::UpdateBotChatBoost(Box::new(<crate::generated::types::UpdateBotChatBoostConstructor>::deserialize_depth(input, depth)?))),
            0x07b68920 => Ok(Self::UpdateChannelViewForumAsMessages(Box::new(<crate::generated::types::UpdateChannelViewForumAsMessagesConstructor>::deserialize_depth(input, depth)?))),
            0xae3f101d => Ok(Self::UpdatePeerWallpaper(Box::new(<crate::generated::types::UpdatePeerWallpaperConstructor>::deserialize_depth(input, depth)?))),
            0xac21d3ce => Ok(Self::UpdateBotMessageReaction(Box::new(<crate::generated::types::UpdateBotMessageReactionConstructor>::deserialize_depth(input, depth)?))),
            0x09cb7759 => Ok(Self::UpdateBotMessageReactions(Box::new(<crate::generated::types::UpdateBotMessageReactionsConstructor>::deserialize_depth(input, depth)?))),
            0xaeaf9e74 => Ok(Self::UpdateSavedDialogPinned(Box::new(<crate::generated::types::UpdateSavedDialogPinnedConstructor>::deserialize_depth(input, depth)?))),
            0x686c85a6 => Ok(Self::UpdatePinnedSavedDialogs(Box::new(<crate::generated::types::UpdatePinnedSavedDialogsConstructor>::deserialize_depth(input, depth)?))),
            0x39c67432 => Ok(Self::UpdateSavedReactionTags(Box::new(<crate::generated::types::UpdateSavedReactionTagsConstructor>::deserialize_depth(input, depth)?))),
            0xf16269d4 => Ok(Self::UpdateSmsJob(Box::new(<crate::generated::types::UpdateSmsJobConstructor>::deserialize_depth(input, depth)?))),
            0xf9470ab2 => Ok(Self::UpdateQuickReplies(Box::new(<crate::generated::types::UpdateQuickRepliesConstructor>::deserialize_depth(input, depth)?))),
            0xf53da717 => Ok(Self::UpdateNewQuickReply(Box::new(<crate::generated::types::UpdateNewQuickReplyConstructor>::deserialize_depth(input, depth)?))),
            0x53e6f1ec => Ok(Self::UpdateDeleteQuickReply(Box::new(<crate::generated::types::UpdateDeleteQuickReplyConstructor>::deserialize_depth(input, depth)?))),
            0x3e050d0f => Ok(Self::UpdateQuickReplyMessage(Box::new(<crate::generated::types::UpdateQuickReplyMessageConstructor>::deserialize_depth(input, depth)?))),
            0x566fe7cd => Ok(Self::UpdateDeleteQuickReplyMessages(Box::new(<crate::generated::types::UpdateDeleteQuickReplyMessagesConstructor>::deserialize_depth(input, depth)?))),
            0x8ae5c97a => Ok(Self::UpdateBotBusinessConnect(Box::new(<crate::generated::types::UpdateBotBusinessConnectConstructor>::deserialize_depth(input, depth)?))),
            0x9ddb347c => Ok(Self::UpdateBotNewBusinessMessage(Box::new(<crate::generated::types::UpdateBotNewBusinessMessageConstructor>::deserialize_depth(input, depth)?))),
            0x07df587c => Ok(Self::UpdateBotEditBusinessMessage(Box::new(<crate::generated::types::UpdateBotEditBusinessMessageConstructor>::deserialize_depth(input, depth)?))),
            0xa02a982e => Ok(Self::UpdateBotDeleteBusinessMessage(Box::new(<crate::generated::types::UpdateBotDeleteBusinessMessageConstructor>::deserialize_depth(input, depth)?))),
            0x1824e40b => Ok(Self::UpdateNewStoryReaction(Box::new(<crate::generated::types::UpdateNewStoryReactionConstructor>::deserialize_depth(input, depth)?))),
            0x4e80a379 => Ok(Self::UpdateStarsBalance(Box::new(<crate::generated::types::UpdateStarsBalanceConstructor>::deserialize_depth(input, depth)?))),
            0x1ea2fda7 => Ok(Self::UpdateBusinessBotCallbackQuery(Box::new(<crate::generated::types::UpdateBusinessBotCallbackQueryConstructor>::deserialize_depth(input, depth)?))),
            0xa584b019 => Ok(Self::UpdateStarsRevenueStatus(Box::new(<crate::generated::types::UpdateStarsRevenueStatusConstructor>::deserialize_depth(input, depth)?))),
            0x283bd312 => Ok(Self::UpdateBotPurchasedPaidMedia(Box::new(<crate::generated::types::UpdateBotPurchasedPaidMediaConstructor>::deserialize_depth(input, depth)?))),
            0x8b725fce => Ok(Self::UpdatePaidReactionPrivacy(Box::new(<crate::generated::types::UpdatePaidReactionPrivacyConstructor>::deserialize_depth(input, depth)?))),
            0x504aa18f => Ok(Self::UpdateSentPhoneCode(Box::new(<crate::generated::types::UpdateSentPhoneCodeConstructor>::deserialize_depth(input, depth)?))),
            0xa477288f => Ok(Self::UpdateGroupCallChainBlocks(Box::new(<crate::generated::types::UpdateGroupCallChainBlocksConstructor>::deserialize_depth(input, depth)?))),
            0x77b0e372 => Ok(Self::UpdateReadMonoForumInbox(Box::new(<crate::generated::types::UpdateReadMonoForumInboxConstructor>::deserialize_depth(input, depth)?))),
            0xa4a79376 => Ok(Self::UpdateReadMonoForumOutbox(Box::new(<crate::generated::types::UpdateReadMonoForumOutboxConstructor>::deserialize_depth(input, depth)?))),
            0x9f812b08 => Ok(Self::UpdateMonoForumNoPaidException(Box::new(<crate::generated::types::UpdateMonoForumNoPaidExceptionConstructor>::deserialize_depth(input, depth)?))),
            0xd8326f0d => Ok(Self::UpdateGroupCallMessage(Box::new(<crate::generated::types::UpdateGroupCallMessageConstructor>::deserialize_depth(input, depth)?))),
            0xc957a766 => Ok(Self::UpdateGroupCallEncryptedMessage(Box::new(<crate::generated::types::UpdateGroupCallEncryptedMessageConstructor>::deserialize_depth(input, depth)?))),
            0x683b2c52 => Ok(Self::UpdatePinnedForumTopic(Box::new(<crate::generated::types::UpdatePinnedForumTopicConstructor>::deserialize_depth(input, depth)?))),
            0xdef143d0 => Ok(Self::UpdatePinnedForumTopics(Box::new(<crate::generated::types::UpdatePinnedForumTopicsConstructor>::deserialize_depth(input, depth)?))),
            0x3e85e92c => Ok(Self::UpdateDeleteGroupCallMessages(Box::new(<crate::generated::types::UpdateDeleteGroupCallMessagesConstructor>::deserialize_depth(input, depth)?))),
            0x48e246c2 => Ok(Self::UpdateStarGiftAuctionState(Box::new(<crate::generated::types::UpdateStarGiftAuctionStateConstructor>::deserialize_depth(input, depth)?))),
            0xdc58f31e => Ok(Self::UpdateStarGiftAuctionUserState(Box::new(<crate::generated::types::UpdateStarGiftAuctionUserStateConstructor>::deserialize_depth(input, depth)?))),
            0xfb9c547a => Ok(Self::UpdateEmojiGameInfo(Box::new(<crate::generated::types::UpdateEmojiGameInfoConstructor>::deserialize_depth(input, depth)?))),
            0xac072444 => Ok(Self::UpdateStarGiftCraftFail(Box::new(<crate::generated::types::UpdateStarGiftCraftFailConstructor>::deserialize_depth(input, depth)?))),
            0xbd8367b9 => Ok(Self::UpdateChatParticipantRank(Box::new(<crate::generated::types::UpdateChatParticipantRankConstructor>::deserialize_depth(input, depth)?))),
            0x4880ed9a => Ok(Self::UpdateManagedBot(Box::new(<crate::generated::types::UpdateManagedBotConstructor>::deserialize_depth(input, depth)?))),
            0xcdd4093d => Ok(Self::UpdateBotGuestChatQuery(Box::new(<crate::generated::types::UpdateBotGuestChatQueryConstructor>::deserialize_depth(input, depth)?))),
            0x8c0f91fb => Ok(Self::UpdateAiComposeTones(Box::new(<crate::generated::types::UpdateAiComposeTonesConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `Updates` type.
#[derive(Clone, PartialEq)]
pub enum Updates {
    /// `updatesTooLong`.
    UpdatesTooLong(Box<crate::generated::types::UpdatesTooLongConstructor>),
    /// `updateShortMessage`.
    UpdateShortMessage(Box<crate::generated::types::UpdateShortMessageConstructor>),
    /// `updateShortChatMessage`.
    UpdateShortChatMessage(Box<crate::generated::types::UpdateShortChatMessageConstructor>),
    /// `updateShort`.
    UpdateShort(Box<crate::generated::types::UpdateShortConstructor>),
    /// `updatesCombined`.
    UpdatesCombined(Box<crate::generated::types::UpdatesCombinedConstructor>),
    /// `updates`.
    Updates(Box<crate::generated::types::UpdatesConstructor>),
    /// `updateShortSentMessage`.
    UpdateShortSentMessage(Box<crate::generated::types::UpdateShortSentMessageConstructor>),
}
impl std::fmt::Debug for Updates {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UpdatesTooLong(v) => f.debug_tuple("UpdatesTooLong").field(v).finish(),
            Self::UpdateShortMessage(v) => f.debug_tuple("UpdateShortMessage").field(v).finish(),
            Self::UpdateShortChatMessage(v) => f.debug_tuple("UpdateShortChatMessage").field(v).finish(),
            Self::UpdateShort(v) => f.debug_tuple("UpdateShort").field(v).finish(),
            Self::UpdatesCombined(v) => f.debug_tuple("UpdatesCombined").field(v).finish(),
            Self::Updates(v) => f.debug_tuple("Updates").field(v).finish(),
            Self::UpdateShortSentMessage(v) => f.debug_tuple("UpdateShortSentMessage").field(v).finish(),
        }
    }
}
impl crate::Serialize for Updates {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::UpdatesTooLong(v) => v.serialize(out),
            Self::UpdateShortMessage(v) => v.serialize(out),
            Self::UpdateShortChatMessage(v) => v.serialize(out),
            Self::UpdateShort(v) => v.serialize(out),
            Self::UpdatesCombined(v) => v.serialize(out),
            Self::Updates(v) => v.serialize(out),
            Self::UpdateShortSentMessage(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for Updates {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe317af7e => Ok(Self::UpdatesTooLong(Box::new(<crate::generated::types::UpdatesTooLongConstructor>::deserialize_depth(input, depth)?))),
            0x313bc7f8 => Ok(Self::UpdateShortMessage(Box::new(<crate::generated::types::UpdateShortMessageConstructor>::deserialize_depth(input, depth)?))),
            0x4d6deea5 => Ok(Self::UpdateShortChatMessage(Box::new(<crate::generated::types::UpdateShortChatMessageConstructor>::deserialize_depth(input, depth)?))),
            0x78d4dec1 => Ok(Self::UpdateShort(Box::new(<crate::generated::types::UpdateShortConstructor>::deserialize_depth(input, depth)?))),
            0x725b04c3 => Ok(Self::UpdatesCombined(Box::new(<crate::generated::types::UpdatesCombinedConstructor>::deserialize_depth(input, depth)?))),
            0x74ae4240 => Ok(Self::Updates(Box::new(<crate::generated::types::UpdatesConstructor>::deserialize_depth(input, depth)?))),
            0x9015e101 => Ok(Self::UpdateShortSentMessage(Box::new(<crate::generated::types::UpdateShortSentMessageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `UrlAuthResult` type.
#[derive(Clone, PartialEq)]
pub enum UrlAuthResult {
    /// `urlAuthResultRequest`.
    UrlAuthResultRequest(Box<crate::generated::types::UrlAuthResultRequestConstructor>),
    /// `urlAuthResultAccepted`.
    UrlAuthResultAccepted(Box<crate::generated::types::UrlAuthResultAcceptedConstructor>),
    /// `urlAuthResultDefault`.
    UrlAuthResultDefault(Box<crate::generated::types::UrlAuthResultDefaultConstructor>),
}
impl std::fmt::Debug for UrlAuthResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UrlAuthResultRequest(v) => f.debug_tuple("UrlAuthResultRequest").field(v).finish(),
            Self::UrlAuthResultAccepted(v) => f.debug_tuple("UrlAuthResultAccepted").field(v).finish(),
            Self::UrlAuthResultDefault(v) => f.debug_tuple("UrlAuthResultDefault").field(v).finish(),
        }
    }
}
impl crate::Serialize for UrlAuthResult {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::UrlAuthResultRequest(v) => v.serialize(out),
            Self::UrlAuthResultAccepted(v) => v.serialize(out),
            Self::UrlAuthResultDefault(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for UrlAuthResult {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3cd623ec => Ok(Self::UrlAuthResultRequest(Box::new(<crate::generated::types::UrlAuthResultRequestConstructor>::deserialize_depth(input, depth)?))),
            0x623a8fa0 => Ok(Self::UrlAuthResultAccepted(Box::new(<crate::generated::types::UrlAuthResultAcceptedConstructor>::deserialize_depth(input, depth)?))),
            0xa9d6db1f => Ok(Self::UrlAuthResultDefault(Box::new(<crate::generated::types::UrlAuthResultDefaultConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `User` type.
#[derive(Clone, PartialEq)]
pub enum User {
    /// `userEmpty`.
    UserEmpty(Box<crate::generated::types::UserEmptyConstructor>),
    /// `user`.
    User(Box<crate::generated::types::UserConstructor>),
}
impl std::fmt::Debug for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UserEmpty(v) => f.debug_tuple("UserEmpty").field(v).finish(),
            Self::User(v) => f.debug_tuple("User").field(v).finish(),
        }
    }
}
impl crate::Serialize for User {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::UserEmpty(v) => v.serialize(out),
            Self::User(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for User {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xd3bc4b7a => Ok(Self::UserEmpty(Box::new(<crate::generated::types::UserEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x31774388 => Ok(Self::User(Box::new(<crate::generated::types::UserConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `UserFull` type.
#[derive(Clone, PartialEq)]
pub enum UserFull {
    /// `userFull`.
    UserFull(Box<crate::generated::types::UserFullConstructor>),
}
impl std::fmt::Debug for UserFull {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UserFull(v) => f.debug_tuple("UserFull").field(v).finish(),
        }
    }
}
impl crate::Serialize for UserFull {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::UserFull(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::UserFull(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for UserFull {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x06cbe645 => Ok(Self::UserFull(Box::new(<crate::generated::types::UserFullConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::UserFull(Box::new(<crate::generated::types::UserFullConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `UserProfilePhoto` type.
#[derive(Clone, PartialEq)]
pub enum UserProfilePhoto {
    /// `userProfilePhotoEmpty`.
    UserProfilePhotoEmpty(Box<crate::generated::types::UserProfilePhotoEmptyConstructor>),
    /// `userProfilePhoto`.
    UserProfilePhoto(Box<crate::generated::types::UserProfilePhotoConstructor>),
}
impl std::fmt::Debug for UserProfilePhoto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UserProfilePhotoEmpty(v) => f.debug_tuple("UserProfilePhotoEmpty").field(v).finish(),
            Self::UserProfilePhoto(v) => f.debug_tuple("UserProfilePhoto").field(v).finish(),
        }
    }
}
impl crate::Serialize for UserProfilePhoto {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::UserProfilePhotoEmpty(v) => v.serialize(out),
            Self::UserProfilePhoto(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for UserProfilePhoto {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4f11bae1 => Ok(Self::UserProfilePhotoEmpty(Box::new(<crate::generated::types::UserProfilePhotoEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x82d1f706 => Ok(Self::UserProfilePhoto(Box::new(<crate::generated::types::UserProfilePhotoConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `UserStatus` type.
#[derive(Clone, PartialEq)]
pub enum UserStatus {
    /// `userStatusEmpty`.
    UserStatusEmpty(Box<crate::generated::types::UserStatusEmptyConstructor>),
    /// `userStatusOnline`.
    UserStatusOnline(Box<crate::generated::types::UserStatusOnlineConstructor>),
    /// `userStatusOffline`.
    UserStatusOffline(Box<crate::generated::types::UserStatusOfflineConstructor>),
    /// `userStatusRecently`.
    UserStatusRecently(Box<crate::generated::types::UserStatusRecentlyConstructor>),
    /// `userStatusLastWeek`.
    UserStatusLastWeek(Box<crate::generated::types::UserStatusLastWeekConstructor>),
    /// `userStatusLastMonth`.
    UserStatusLastMonth(Box<crate::generated::types::UserStatusLastMonthConstructor>),
}
impl std::fmt::Debug for UserStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UserStatusEmpty(v) => f.debug_tuple("UserStatusEmpty").field(v).finish(),
            Self::UserStatusOnline(v) => f.debug_tuple("UserStatusOnline").field(v).finish(),
            Self::UserStatusOffline(v) => f.debug_tuple("UserStatusOffline").field(v).finish(),
            Self::UserStatusRecently(v) => f.debug_tuple("UserStatusRecently").field(v).finish(),
            Self::UserStatusLastWeek(v) => f.debug_tuple("UserStatusLastWeek").field(v).finish(),
            Self::UserStatusLastMonth(v) => f.debug_tuple("UserStatusLastMonth").field(v).finish(),
        }
    }
}
impl crate::Serialize for UserStatus {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::UserStatusEmpty(v) => v.serialize(out),
            Self::UserStatusOnline(v) => v.serialize(out),
            Self::UserStatusOffline(v) => v.serialize(out),
            Self::UserStatusRecently(v) => v.serialize(out),
            Self::UserStatusLastWeek(v) => v.serialize(out),
            Self::UserStatusLastMonth(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for UserStatus {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x09d05049 => Ok(Self::UserStatusEmpty(Box::new(<crate::generated::types::UserStatusEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xedb93949 => Ok(Self::UserStatusOnline(Box::new(<crate::generated::types::UserStatusOnlineConstructor>::deserialize_depth(input, depth)?))),
            0x008c703f => Ok(Self::UserStatusOffline(Box::new(<crate::generated::types::UserStatusOfflineConstructor>::deserialize_depth(input, depth)?))),
            0x7b197dc8 => Ok(Self::UserStatusRecently(Box::new(<crate::generated::types::UserStatusRecentlyConstructor>::deserialize_depth(input, depth)?))),
            0x541a1d1a => Ok(Self::UserStatusLastWeek(Box::new(<crate::generated::types::UserStatusLastWeekConstructor>::deserialize_depth(input, depth)?))),
            0x65899777 => Ok(Self::UserStatusLastMonth(Box::new(<crate::generated::types::UserStatusLastMonthConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `Username` type.
#[derive(Clone, PartialEq)]
pub enum Username {
    /// `username`.
    Username(Box<crate::generated::types::UsernameConstructor>),
}
impl std::fmt::Debug for Username {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Username(v) => f.debug_tuple("Username").field(v).finish(),
        }
    }
}
impl crate::Serialize for Username {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Username(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Username(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Username {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb4073647 => Ok(Self::Username(Box::new(<crate::generated::types::UsernameConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Username(Box::new(<crate::generated::types::UsernameConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `VideoSize` type.
#[derive(Clone, PartialEq)]
pub enum VideoSize {
    /// `videoSize`.
    VideoSize(Box<crate::generated::types::VideoSizeConstructor>),
    /// `videoSizeEmojiMarkup`.
    VideoSizeEmojiMarkup(Box<crate::generated::types::VideoSizeEmojiMarkupConstructor>),
    /// `videoSizeStickerMarkup`.
    VideoSizeStickerMarkup(Box<crate::generated::types::VideoSizeStickerMarkupConstructor>),
}
impl std::fmt::Debug for VideoSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::VideoSize(v) => f.debug_tuple("VideoSize").field(v).finish(),
            Self::VideoSizeEmojiMarkup(v) => f.debug_tuple("VideoSizeEmojiMarkup").field(v).finish(),
            Self::VideoSizeStickerMarkup(v) => f.debug_tuple("VideoSizeStickerMarkup").field(v).finish(),
        }
    }
}
impl crate::Serialize for VideoSize {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::VideoSize(v) => v.serialize(out),
            Self::VideoSizeEmojiMarkup(v) => v.serialize(out),
            Self::VideoSizeStickerMarkup(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for VideoSize {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xde33b094 => Ok(Self::VideoSize(Box::new(<crate::generated::types::VideoSizeConstructor>::deserialize_depth(input, depth)?))),
            0xf85c413c => Ok(Self::VideoSizeEmojiMarkup(Box::new(<crate::generated::types::VideoSizeEmojiMarkupConstructor>::deserialize_depth(input, depth)?))),
            0x0da082fe => Ok(Self::VideoSizeStickerMarkup(Box::new(<crate::generated::types::VideoSizeStickerMarkupConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `WallPaper` type.
#[derive(Clone, PartialEq)]
pub enum WallPaper {
    /// `wallPaper`.
    WallPaper(Box<crate::generated::types::WallPaperConstructor>),
    /// `wallPaperNoFile`.
    WallPaperNoFile(Box<crate::generated::types::WallPaperNoFileConstructor>),
}
impl std::fmt::Debug for WallPaper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WallPaper(v) => f.debug_tuple("WallPaper").field(v).finish(),
            Self::WallPaperNoFile(v) => f.debug_tuple("WallPaperNoFile").field(v).finish(),
        }
    }
}
impl crate::Serialize for WallPaper {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::WallPaper(v) => v.serialize(out),
            Self::WallPaperNoFile(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for WallPaper {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xa437c3ed => Ok(Self::WallPaper(Box::new(<crate::generated::types::WallPaperConstructor>::deserialize_depth(input, depth)?))),
            0xe0804116 => Ok(Self::WallPaperNoFile(Box::new(<crate::generated::types::WallPaperNoFileConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `WallPaperSettings` type.
#[derive(Clone, PartialEq)]
pub enum WallPaperSettings {
    /// `wallPaperSettings`.
    WallPaperSettings(Box<crate::generated::types::WallPaperSettingsConstructor>),
}
impl std::fmt::Debug for WallPaperSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WallPaperSettings(v) => f.debug_tuple("WallPaperSettings").field(v).finish(),
        }
    }
}
impl crate::Serialize for WallPaperSettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::WallPaperSettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::WallPaperSettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for WallPaperSettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x372efcd0 => Ok(Self::WallPaperSettings(Box::new(<crate::generated::types::WallPaperSettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::WallPaperSettings(Box::new(<crate::generated::types::WallPaperSettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `WebAuthorization` type.
#[derive(Clone, PartialEq)]
pub enum WebAuthorization {
    /// `webAuthorization`.
    WebAuthorization(Box<crate::generated::types::WebAuthorizationConstructor>),
}
impl std::fmt::Debug for WebAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WebAuthorization(v) => f.debug_tuple("WebAuthorization").field(v).finish(),
        }
    }
}
impl crate::Serialize for WebAuthorization {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::WebAuthorization(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::WebAuthorization(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for WebAuthorization {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xa6f8f452 => Ok(Self::WebAuthorization(Box::new(<crate::generated::types::WebAuthorizationConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::WebAuthorization(Box::new(<crate::generated::types::WebAuthorizationConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `WebDocument` type.
#[derive(Clone, PartialEq)]
pub enum WebDocument {
    /// `webDocument`.
    WebDocument(Box<crate::generated::types::WebDocumentConstructor>),
    /// `webDocumentNoProxy`.
    WebDocumentNoProxy(Box<crate::generated::types::WebDocumentNoProxyConstructor>),
}
impl std::fmt::Debug for WebDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WebDocument(v) => f.debug_tuple("WebDocument").field(v).finish(),
            Self::WebDocumentNoProxy(v) => f.debug_tuple("WebDocumentNoProxy").field(v).finish(),
        }
    }
}
impl crate::Serialize for WebDocument {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::WebDocument(v) => v.serialize(out),
            Self::WebDocumentNoProxy(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for WebDocument {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1c570ed1 => Ok(Self::WebDocument(Box::new(<crate::generated::types::WebDocumentConstructor>::deserialize_depth(input, depth)?))),
            0xf9c8bcc6 => Ok(Self::WebDocumentNoProxy(Box::new(<crate::generated::types::WebDocumentNoProxyConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `WebPage` type.
#[derive(Clone, PartialEq)]
pub enum WebPage {
    /// `webPageEmpty`.
    WebPageEmpty(Box<crate::generated::types::WebPageEmptyConstructor>),
    /// `webPagePending`.
    WebPagePending(Box<crate::generated::types::WebPagePendingConstructor>),
    /// `webPage`.
    WebPage(Box<crate::generated::types::WebPageConstructor>),
    /// `webPageNotModified`.
    WebPageNotModified(Box<crate::generated::types::WebPageNotModifiedConstructor>),
}
impl std::fmt::Debug for WebPage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WebPageEmpty(v) => f.debug_tuple("WebPageEmpty").field(v).finish(),
            Self::WebPagePending(v) => f.debug_tuple("WebPagePending").field(v).finish(),
            Self::WebPage(v) => f.debug_tuple("WebPage").field(v).finish(),
            Self::WebPageNotModified(v) => f.debug_tuple("WebPageNotModified").field(v).finish(),
        }
    }
}
impl crate::Serialize for WebPage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::WebPageEmpty(v) => v.serialize(out),
            Self::WebPagePending(v) => v.serialize(out),
            Self::WebPage(v) => v.serialize(out),
            Self::WebPageNotModified(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for WebPage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x211a1788 => Ok(Self::WebPageEmpty(Box::new(<crate::generated::types::WebPageEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xb0d13e47 => Ok(Self::WebPagePending(Box::new(<crate::generated::types::WebPagePendingConstructor>::deserialize_depth(input, depth)?))),
            0xe89c45b2 => Ok(Self::WebPage(Box::new(<crate::generated::types::WebPageConstructor>::deserialize_depth(input, depth)?))),
            0x7311ca11 => Ok(Self::WebPageNotModified(Box::new(<crate::generated::types::WebPageNotModifiedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `WebPageAttribute` type.
#[derive(Clone, PartialEq)]
pub enum WebPageAttribute {
    /// `webPageAttributeTheme`.
    WebPageAttributeTheme(Box<crate::generated::types::WebPageAttributeThemeConstructor>),
    /// `webPageAttributeStory`.
    WebPageAttributeStory(Box<crate::generated::types::WebPageAttributeStoryConstructor>),
    /// `webPageAttributeStickerSet`.
    WebPageAttributeStickerSet(Box<crate::generated::types::WebPageAttributeStickerSetConstructor>),
    /// `webPageAttributeUniqueStarGift`.
    WebPageAttributeUniqueStarGift(Box<crate::generated::types::WebPageAttributeUniqueStarGiftConstructor>),
    /// `webPageAttributeStarGiftCollection`.
    WebPageAttributeStarGiftCollection(Box<crate::generated::types::WebPageAttributeStarGiftCollectionConstructor>),
    /// `webPageAttributeStarGiftAuction`.
    WebPageAttributeStarGiftAuction(Box<crate::generated::types::WebPageAttributeStarGiftAuctionConstructor>),
    /// `webPageAttributeAiComposeTone`.
    WebPageAttributeAiComposeTone(Box<crate::generated::types::WebPageAttributeAiComposeToneConstructor>),
}
impl std::fmt::Debug for WebPageAttribute {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WebPageAttributeTheme(v) => f.debug_tuple("WebPageAttributeTheme").field(v).finish(),
            Self::WebPageAttributeStory(v) => f.debug_tuple("WebPageAttributeStory").field(v).finish(),
            Self::WebPageAttributeStickerSet(v) => f.debug_tuple("WebPageAttributeStickerSet").field(v).finish(),
            Self::WebPageAttributeUniqueStarGift(v) => f.debug_tuple("WebPageAttributeUniqueStarGift").field(v).finish(),
            Self::WebPageAttributeStarGiftCollection(v) => f.debug_tuple("WebPageAttributeStarGiftCollection").field(v).finish(),
            Self::WebPageAttributeStarGiftAuction(v) => f.debug_tuple("WebPageAttributeStarGiftAuction").field(v).finish(),
            Self::WebPageAttributeAiComposeTone(v) => f.debug_tuple("WebPageAttributeAiComposeTone").field(v).finish(),
        }
    }
}
impl crate::Serialize for WebPageAttribute {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::WebPageAttributeTheme(v) => v.serialize(out),
            Self::WebPageAttributeStory(v) => v.serialize(out),
            Self::WebPageAttributeStickerSet(v) => v.serialize(out),
            Self::WebPageAttributeUniqueStarGift(v) => v.serialize(out),
            Self::WebPageAttributeStarGiftCollection(v) => v.serialize(out),
            Self::WebPageAttributeStarGiftAuction(v) => v.serialize(out),
            Self::WebPageAttributeAiComposeTone(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for WebPageAttribute {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x54b56617 => Ok(Self::WebPageAttributeTheme(Box::new(<crate::generated::types::WebPageAttributeThemeConstructor>::deserialize_depth(input, depth)?))),
            0x2e94c3e7 => Ok(Self::WebPageAttributeStory(Box::new(<crate::generated::types::WebPageAttributeStoryConstructor>::deserialize_depth(input, depth)?))),
            0x50cc03d3 => Ok(Self::WebPageAttributeStickerSet(Box::new(<crate::generated::types::WebPageAttributeStickerSetConstructor>::deserialize_depth(input, depth)?))),
            0xcf6f6db8 => Ok(Self::WebPageAttributeUniqueStarGift(Box::new(<crate::generated::types::WebPageAttributeUniqueStarGiftConstructor>::deserialize_depth(input, depth)?))),
            0x31cad303 => Ok(Self::WebPageAttributeStarGiftCollection(Box::new(<crate::generated::types::WebPageAttributeStarGiftCollectionConstructor>::deserialize_depth(input, depth)?))),
            0x01c641c2 => Ok(Self::WebPageAttributeStarGiftAuction(Box::new(<crate::generated::types::WebPageAttributeStarGiftAuctionConstructor>::deserialize_depth(input, depth)?))),
            0x7781fe18 => Ok(Self::WebPageAttributeAiComposeTone(Box::new(<crate::generated::types::WebPageAttributeAiComposeToneConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `WebViewMessageSent` type.
#[derive(Clone, PartialEq)]
pub enum WebViewMessageSent {
    /// `webViewMessageSent`.
    WebViewMessageSent(Box<crate::generated::types::WebViewMessageSentConstructor>),
}
impl std::fmt::Debug for WebViewMessageSent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WebViewMessageSent(v) => f.debug_tuple("WebViewMessageSent").field(v).finish(),
        }
    }
}
impl crate::Serialize for WebViewMessageSent {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::WebViewMessageSent(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::WebViewMessageSent(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for WebViewMessageSent {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x0c94511c => Ok(Self::WebViewMessageSent(Box::new(<crate::generated::types::WebViewMessageSentConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::WebViewMessageSent(Box::new(<crate::generated::types::WebViewMessageSentConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `WebViewResult` type.
#[derive(Clone, PartialEq)]
pub enum WebViewResult {
    /// `webViewResultUrl`.
    WebViewResultUrl(Box<crate::generated::types::WebViewResultUrlConstructor>),
}
impl std::fmt::Debug for WebViewResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WebViewResultUrl(v) => f.debug_tuple("WebViewResultUrl").field(v).finish(),
        }
    }
}
impl crate::Serialize for WebViewResult {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::WebViewResultUrl(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::WebViewResultUrl(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for WebViewResult {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4d22ff98 => Ok(Self::WebViewResultUrl(Box::new(<crate::generated::types::WebViewResultUrlConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::WebViewResultUrl(Box::new(<crate::generated::types::WebViewResultUrlConstructor>::deserialize_bare(input, depth)?)))
    }
}

