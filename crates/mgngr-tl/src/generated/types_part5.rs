/// `InputGeoPoint` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputGeoPoint {
    /// `inputGeoPointEmpty`.
    InputGeoPointEmpty(Box<crate::generated::types::InputGeoPointEmptyConstructor>),
    /// `inputGeoPoint`.
    InputGeoPoint(Box<crate::generated::types::InputGeoPointConstructor>),
}
impl crate::Serialize for InputGeoPoint {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputGeoPointEmpty(v) => v.serialize(out),
            Self::InputGeoPoint(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputGeoPoint {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe4c123d6 => Ok(Self::InputGeoPointEmpty(Box::new(<crate::generated::types::InputGeoPointEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x48222faf => Ok(Self::InputGeoPoint(Box::new(<crate::generated::types::InputGeoPointConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputGroupCall` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputGroupCall {
    /// `inputGroupCall`.
    InputGroupCall(Box<crate::generated::types::InputGroupCallConstructor>),
    /// `inputGroupCallSlug`.
    InputGroupCallSlug(Box<crate::generated::types::InputGroupCallSlugConstructor>),
    /// `inputGroupCallInviteMessage`.
    InputGroupCallInviteMessage(Box<crate::generated::types::InputGroupCallInviteMessageConstructor>),
}
impl crate::Serialize for InputGroupCall {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputGroupCall(v) => v.serialize(out),
            Self::InputGroupCallSlug(v) => v.serialize(out),
            Self::InputGroupCallInviteMessage(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputGroupCall {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xd8aa840f => Ok(Self::InputGroupCall(Box::new(<crate::generated::types::InputGroupCallConstructor>::deserialize_depth(input, depth)?))),
            0xfe06823f => Ok(Self::InputGroupCallSlug(Box::new(<crate::generated::types::InputGroupCallSlugConstructor>::deserialize_depth(input, depth)?))),
            0x8c10603f => Ok(Self::InputGroupCallInviteMessage(Box::new(<crate::generated::types::InputGroupCallInviteMessageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputInvoice` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputInvoice {
    /// `inputInvoiceMessage`.
    InputInvoiceMessage(Box<crate::generated::types::InputInvoiceMessageConstructor>),
    /// `inputInvoiceSlug`.
    InputInvoiceSlug(Box<crate::generated::types::InputInvoiceSlugConstructor>),
    /// `inputInvoicePremiumGiftCode`.
    InputInvoicePremiumGiftCode(Box<crate::generated::types::InputInvoicePremiumGiftCodeConstructor>),
    /// `inputInvoiceStars`.
    InputInvoiceStars(Box<crate::generated::types::InputInvoiceStarsConstructor>),
    /// `inputInvoiceChatInviteSubscription`.
    InputInvoiceChatInviteSubscription(Box<crate::generated::types::InputInvoiceChatInviteSubscriptionConstructor>),
    /// `inputInvoiceStarGift`.
    InputInvoiceStarGift(Box<crate::generated::types::InputInvoiceStarGiftConstructor>),
    /// `inputInvoiceStarGiftUpgrade`.
    InputInvoiceStarGiftUpgrade(Box<crate::generated::types::InputInvoiceStarGiftUpgradeConstructor>),
    /// `inputInvoiceStarGiftTransfer`.
    InputInvoiceStarGiftTransfer(Box<crate::generated::types::InputInvoiceStarGiftTransferConstructor>),
    /// `inputInvoicePremiumGiftStars`.
    InputInvoicePremiumGiftStars(Box<crate::generated::types::InputInvoicePremiumGiftStarsConstructor>),
    /// `inputInvoiceBusinessBotTransferStars`.
    InputInvoiceBusinessBotTransferStars(Box<crate::generated::types::InputInvoiceBusinessBotTransferStarsConstructor>),
    /// `inputInvoiceStarGiftResale`.
    InputInvoiceStarGiftResale(Box<crate::generated::types::InputInvoiceStarGiftResaleConstructor>),
    /// `inputInvoiceStarGiftPrepaidUpgrade`.
    InputInvoiceStarGiftPrepaidUpgrade(Box<crate::generated::types::InputInvoiceStarGiftPrepaidUpgradeConstructor>),
    /// `inputInvoicePremiumAuthCode`.
    InputInvoicePremiumAuthCode(Box<crate::generated::types::InputInvoicePremiumAuthCodeConstructor>),
    /// `inputInvoiceStarGiftDropOriginalDetails`.
    InputInvoiceStarGiftDropOriginalDetails(Box<crate::generated::types::InputInvoiceStarGiftDropOriginalDetailsConstructor>),
    /// `inputInvoiceStarGiftAuctionBid`.
    InputInvoiceStarGiftAuctionBid(Box<crate::generated::types::InputInvoiceStarGiftAuctionBidConstructor>),
}
impl crate::Serialize for InputInvoice {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputInvoiceMessage(v) => v.serialize(out),
            Self::InputInvoiceSlug(v) => v.serialize(out),
            Self::InputInvoicePremiumGiftCode(v) => v.serialize(out),
            Self::InputInvoiceStars(v) => v.serialize(out),
            Self::InputInvoiceChatInviteSubscription(v) => v.serialize(out),
            Self::InputInvoiceStarGift(v) => v.serialize(out),
            Self::InputInvoiceStarGiftUpgrade(v) => v.serialize(out),
            Self::InputInvoiceStarGiftTransfer(v) => v.serialize(out),
            Self::InputInvoicePremiumGiftStars(v) => v.serialize(out),
            Self::InputInvoiceBusinessBotTransferStars(v) => v.serialize(out),
            Self::InputInvoiceStarGiftResale(v) => v.serialize(out),
            Self::InputInvoiceStarGiftPrepaidUpgrade(v) => v.serialize(out),
            Self::InputInvoicePremiumAuthCode(v) => v.serialize(out),
            Self::InputInvoiceStarGiftDropOriginalDetails(v) => v.serialize(out),
            Self::InputInvoiceStarGiftAuctionBid(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputInvoice {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc5b56859 => Ok(Self::InputInvoiceMessage(Box::new(<crate::generated::types::InputInvoiceMessageConstructor>::deserialize_depth(input, depth)?))),
            0xc326caef => Ok(Self::InputInvoiceSlug(Box::new(<crate::generated::types::InputInvoiceSlugConstructor>::deserialize_depth(input, depth)?))),
            0x98986c0d => Ok(Self::InputInvoicePremiumGiftCode(Box::new(<crate::generated::types::InputInvoicePremiumGiftCodeConstructor>::deserialize_depth(input, depth)?))),
            0x65f00ce3 => Ok(Self::InputInvoiceStars(Box::new(<crate::generated::types::InputInvoiceStarsConstructor>::deserialize_depth(input, depth)?))),
            0x34e793f1 => Ok(Self::InputInvoiceChatInviteSubscription(Box::new(<crate::generated::types::InputInvoiceChatInviteSubscriptionConstructor>::deserialize_depth(input, depth)?))),
            0xe8625e92 => Ok(Self::InputInvoiceStarGift(Box::new(<crate::generated::types::InputInvoiceStarGiftConstructor>::deserialize_depth(input, depth)?))),
            0x4d818d5d => Ok(Self::InputInvoiceStarGiftUpgrade(Box::new(<crate::generated::types::InputInvoiceStarGiftUpgradeConstructor>::deserialize_depth(input, depth)?))),
            0x4a5f5bd9 => Ok(Self::InputInvoiceStarGiftTransfer(Box::new(<crate::generated::types::InputInvoiceStarGiftTransferConstructor>::deserialize_depth(input, depth)?))),
            0xdabab2ef => Ok(Self::InputInvoicePremiumGiftStars(Box::new(<crate::generated::types::InputInvoicePremiumGiftStarsConstructor>::deserialize_depth(input, depth)?))),
            0xf4997e42 => Ok(Self::InputInvoiceBusinessBotTransferStars(Box::new(<crate::generated::types::InputInvoiceBusinessBotTransferStarsConstructor>::deserialize_depth(input, depth)?))),
            0xc39f5324 => Ok(Self::InputInvoiceStarGiftResale(Box::new(<crate::generated::types::InputInvoiceStarGiftResaleConstructor>::deserialize_depth(input, depth)?))),
            0x9a0b48b8 => Ok(Self::InputInvoiceStarGiftPrepaidUpgrade(Box::new(<crate::generated::types::InputInvoiceStarGiftPrepaidUpgradeConstructor>::deserialize_depth(input, depth)?))),
            0x3e77f614 => Ok(Self::InputInvoicePremiumAuthCode(Box::new(<crate::generated::types::InputInvoicePremiumAuthCodeConstructor>::deserialize_depth(input, depth)?))),
            0x0923d8d1 => Ok(Self::InputInvoiceStarGiftDropOriginalDetails(Box::new(<crate::generated::types::InputInvoiceStarGiftDropOriginalDetailsConstructor>::deserialize_depth(input, depth)?))),
            0x1ecafa10 => Ok(Self::InputInvoiceStarGiftAuctionBid(Box::new(<crate::generated::types::InputInvoiceStarGiftAuctionBidConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputMedia` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputMedia {
    /// `inputMediaEmpty`.
    InputMediaEmpty(Box<crate::generated::types::InputMediaEmptyConstructor>),
    /// `inputMediaUploadedPhoto`.
    InputMediaUploadedPhoto(Box<crate::generated::types::InputMediaUploadedPhotoConstructor>),
    /// `inputMediaPhoto`.
    InputMediaPhoto(Box<crate::generated::types::InputMediaPhotoConstructor>),
    /// `inputMediaGeoPoint`.
    InputMediaGeoPoint(Box<crate::generated::types::InputMediaGeoPointConstructor>),
    /// `inputMediaContact`.
    InputMediaContact(Box<crate::generated::types::InputMediaContactConstructor>),
    /// `inputMediaUploadedDocument`.
    InputMediaUploadedDocument(Box<crate::generated::types::InputMediaUploadedDocumentConstructor>),
    /// `inputMediaDocument`.
    InputMediaDocument(Box<crate::generated::types::InputMediaDocumentConstructor>),
    /// `inputMediaVenue`.
    InputMediaVenue(Box<crate::generated::types::InputMediaVenueConstructor>),
    /// `inputMediaPhotoExternal`.
    InputMediaPhotoExternal(Box<crate::generated::types::InputMediaPhotoExternalConstructor>),
    /// `inputMediaDocumentExternal`.
    InputMediaDocumentExternal(Box<crate::generated::types::InputMediaDocumentExternalConstructor>),
    /// `inputMediaGame`.
    InputMediaGame(Box<crate::generated::types::InputMediaGameConstructor>),
    /// `inputMediaInvoice`.
    InputMediaInvoice(Box<crate::generated::types::InputMediaInvoiceConstructor>),
    /// `inputMediaGeoLive`.
    InputMediaGeoLive(Box<crate::generated::types::InputMediaGeoLiveConstructor>),
    /// `inputMediaPoll`.
    InputMediaPoll(Box<crate::generated::types::InputMediaPollConstructor>),
    /// `inputMediaDice`.
    InputMediaDice(Box<crate::generated::types::InputMediaDiceConstructor>),
    /// `inputMediaStory`.
    InputMediaStory(Box<crate::generated::types::InputMediaStoryConstructor>),
    /// `inputMediaWebPage`.
    InputMediaWebPage(Box<crate::generated::types::InputMediaWebPageConstructor>),
    /// `inputMediaPaidMedia`.
    InputMediaPaidMedia(Box<crate::generated::types::InputMediaPaidMediaConstructor>),
    /// `inputMediaTodo`.
    InputMediaTodo(Box<crate::generated::types::InputMediaTodoConstructor>),
    /// `inputMediaStakeDice`.
    InputMediaStakeDice(Box<crate::generated::types::InputMediaStakeDiceConstructor>),
}
impl crate::Serialize for InputMedia {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputMediaEmpty(v) => v.serialize(out),
            Self::InputMediaUploadedPhoto(v) => v.serialize(out),
            Self::InputMediaPhoto(v) => v.serialize(out),
            Self::InputMediaGeoPoint(v) => v.serialize(out),
            Self::InputMediaContact(v) => v.serialize(out),
            Self::InputMediaUploadedDocument(v) => v.serialize(out),
            Self::InputMediaDocument(v) => v.serialize(out),
            Self::InputMediaVenue(v) => v.serialize(out),
            Self::InputMediaPhotoExternal(v) => v.serialize(out),
            Self::InputMediaDocumentExternal(v) => v.serialize(out),
            Self::InputMediaGame(v) => v.serialize(out),
            Self::InputMediaInvoice(v) => v.serialize(out),
            Self::InputMediaGeoLive(v) => v.serialize(out),
            Self::InputMediaPoll(v) => v.serialize(out),
            Self::InputMediaDice(v) => v.serialize(out),
            Self::InputMediaStory(v) => v.serialize(out),
            Self::InputMediaWebPage(v) => v.serialize(out),
            Self::InputMediaPaidMedia(v) => v.serialize(out),
            Self::InputMediaTodo(v) => v.serialize(out),
            Self::InputMediaStakeDice(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputMedia {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x9664f57f => Ok(Self::InputMediaEmpty(Box::new(<crate::generated::types::InputMediaEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x7d8375da => Ok(Self::InputMediaUploadedPhoto(Box::new(<crate::generated::types::InputMediaUploadedPhotoConstructor>::deserialize_depth(input, depth)?))),
            0xe3af4434 => Ok(Self::InputMediaPhoto(Box::new(<crate::generated::types::InputMediaPhotoConstructor>::deserialize_depth(input, depth)?))),
            0xf9c44144 => Ok(Self::InputMediaGeoPoint(Box::new(<crate::generated::types::InputMediaGeoPointConstructor>::deserialize_depth(input, depth)?))),
            0xf8ab7dfb => Ok(Self::InputMediaContact(Box::new(<crate::generated::types::InputMediaContactConstructor>::deserialize_depth(input, depth)?))),
            0x037c9330 => Ok(Self::InputMediaUploadedDocument(Box::new(<crate::generated::types::InputMediaUploadedDocumentConstructor>::deserialize_depth(input, depth)?))),
            0xa8763ab5 => Ok(Self::InputMediaDocument(Box::new(<crate::generated::types::InputMediaDocumentConstructor>::deserialize_depth(input, depth)?))),
            0xc13d1c11 => Ok(Self::InputMediaVenue(Box::new(<crate::generated::types::InputMediaVenueConstructor>::deserialize_depth(input, depth)?))),
            0xe5bbfe1a => Ok(Self::InputMediaPhotoExternal(Box::new(<crate::generated::types::InputMediaPhotoExternalConstructor>::deserialize_depth(input, depth)?))),
            0x779600f9 => Ok(Self::InputMediaDocumentExternal(Box::new(<crate::generated::types::InputMediaDocumentExternalConstructor>::deserialize_depth(input, depth)?))),
            0xd33f43f3 => Ok(Self::InputMediaGame(Box::new(<crate::generated::types::InputMediaGameConstructor>::deserialize_depth(input, depth)?))),
            0x405fef0d => Ok(Self::InputMediaInvoice(Box::new(<crate::generated::types::InputMediaInvoiceConstructor>::deserialize_depth(input, depth)?))),
            0x971fa843 => Ok(Self::InputMediaGeoLive(Box::new(<crate::generated::types::InputMediaGeoLiveConstructor>::deserialize_depth(input, depth)?))),
            0x883a4108 => Ok(Self::InputMediaPoll(Box::new(<crate::generated::types::InputMediaPollConstructor>::deserialize_depth(input, depth)?))),
            0xe66fbf7b => Ok(Self::InputMediaDice(Box::new(<crate::generated::types::InputMediaDiceConstructor>::deserialize_depth(input, depth)?))),
            0x89fdd778 => Ok(Self::InputMediaStory(Box::new(<crate::generated::types::InputMediaStoryConstructor>::deserialize_depth(input, depth)?))),
            0xc21b8849 => Ok(Self::InputMediaWebPage(Box::new(<crate::generated::types::InputMediaWebPageConstructor>::deserialize_depth(input, depth)?))),
            0xc4103386 => Ok(Self::InputMediaPaidMedia(Box::new(<crate::generated::types::InputMediaPaidMediaConstructor>::deserialize_depth(input, depth)?))),
            0x9fc55fde => Ok(Self::InputMediaTodo(Box::new(<crate::generated::types::InputMediaTodoConstructor>::deserialize_depth(input, depth)?))),
            0xf3a9244a => Ok(Self::InputMediaStakeDice(Box::new(<crate::generated::types::InputMediaStakeDiceConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputMessage` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputMessage {
    /// `inputMessageID`.
    InputMessageID(Box<crate::generated::types::InputMessageIDConstructor>),
    /// `inputMessageReplyTo`.
    InputMessageReplyTo(Box<crate::generated::types::InputMessageReplyToConstructor>),
    /// `inputMessagePinned`.
    InputMessagePinned(Box<crate::generated::types::InputMessagePinnedConstructor>),
    /// `inputMessageCallbackQuery`.
    InputMessageCallbackQuery(Box<crate::generated::types::InputMessageCallbackQueryConstructor>),
}
impl crate::Serialize for InputMessage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputMessageID(v) => v.serialize(out),
            Self::InputMessageReplyTo(v) => v.serialize(out),
            Self::InputMessagePinned(v) => v.serialize(out),
            Self::InputMessageCallbackQuery(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputMessage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xa676a322 => Ok(Self::InputMessageID(Box::new(<crate::generated::types::InputMessageIDConstructor>::deserialize_depth(input, depth)?))),
            0xbad88395 => Ok(Self::InputMessageReplyTo(Box::new(<crate::generated::types::InputMessageReplyToConstructor>::deserialize_depth(input, depth)?))),
            0x86872538 => Ok(Self::InputMessagePinned(Box::new(<crate::generated::types::InputMessagePinnedConstructor>::deserialize_depth(input, depth)?))),
            0xacfa1a7e => Ok(Self::InputMessageCallbackQuery(Box::new(<crate::generated::types::InputMessageCallbackQueryConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputMessageReadMetric` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputMessageReadMetric {
    /// `inputMessageReadMetric`.
    InputMessageReadMetric(Box<crate::generated::types::InputMessageReadMetricConstructor>),
}
impl crate::Serialize for InputMessageReadMetric {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputMessageReadMetric(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::InputMessageReadMetric(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for InputMessageReadMetric {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x402b4495 => Ok(Self::InputMessageReadMetric(Box::new(<crate::generated::types::InputMessageReadMetricConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::InputMessageReadMetric(Box::new(<crate::generated::types::InputMessageReadMetricConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `InputNotifyPeer` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputNotifyPeer {
    /// `inputNotifyPeer`.
    InputNotifyPeer(Box<crate::generated::types::InputNotifyPeerConstructor>),
    /// `inputNotifyUsers`.
    InputNotifyUsers(Box<crate::generated::types::InputNotifyUsersConstructor>),
    /// `inputNotifyChats`.
    InputNotifyChats(Box<crate::generated::types::InputNotifyChatsConstructor>),
    /// `inputNotifyBroadcasts`.
    InputNotifyBroadcasts(Box<crate::generated::types::InputNotifyBroadcastsConstructor>),
    /// `inputNotifyForumTopic`.
    InputNotifyForumTopic(Box<crate::generated::types::InputNotifyForumTopicConstructor>),
}
impl crate::Serialize for InputNotifyPeer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputNotifyPeer(v) => v.serialize(out),
            Self::InputNotifyUsers(v) => v.serialize(out),
            Self::InputNotifyChats(v) => v.serialize(out),
            Self::InputNotifyBroadcasts(v) => v.serialize(out),
            Self::InputNotifyForumTopic(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputNotifyPeer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb8bc5b0c => Ok(Self::InputNotifyPeer(Box::new(<crate::generated::types::InputNotifyPeerConstructor>::deserialize_depth(input, depth)?))),
            0x193b4417 => Ok(Self::InputNotifyUsers(Box::new(<crate::generated::types::InputNotifyUsersConstructor>::deserialize_depth(input, depth)?))),
            0x4a95e84e => Ok(Self::InputNotifyChats(Box::new(<crate::generated::types::InputNotifyChatsConstructor>::deserialize_depth(input, depth)?))),
            0xb1db7c7e => Ok(Self::InputNotifyBroadcasts(Box::new(<crate::generated::types::InputNotifyBroadcastsConstructor>::deserialize_depth(input, depth)?))),
            0x5c467992 => Ok(Self::InputNotifyForumTopic(Box::new(<crate::generated::types::InputNotifyForumTopicConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputPasskeyCredential` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputPasskeyCredential {
    /// `inputPasskeyCredentialPublicKey`.
    InputPasskeyCredentialPublicKey(Box<crate::generated::types::InputPasskeyCredentialPublicKeyConstructor>),
}
impl crate::Serialize for InputPasskeyCredential {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputPasskeyCredentialPublicKey(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::InputPasskeyCredentialPublicKey(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for InputPasskeyCredential {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3c27b78f => Ok(Self::InputPasskeyCredentialPublicKey(Box::new(<crate::generated::types::InputPasskeyCredentialPublicKeyConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::InputPasskeyCredentialPublicKey(Box::new(<crate::generated::types::InputPasskeyCredentialPublicKeyConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `InputPasskeyResponse` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputPasskeyResponse {
    /// `inputPasskeyResponseRegister`.
    InputPasskeyResponseRegister(Box<crate::generated::types::InputPasskeyResponseRegisterConstructor>),
    /// `inputPasskeyResponseLogin`.
    InputPasskeyResponseLogin(Box<crate::generated::types::InputPasskeyResponseLoginConstructor>),
}
impl crate::Serialize for InputPasskeyResponse {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputPasskeyResponseRegister(v) => v.serialize(out),
            Self::InputPasskeyResponseLogin(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputPasskeyResponse {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3e63935c => Ok(Self::InputPasskeyResponseRegister(Box::new(<crate::generated::types::InputPasskeyResponseRegisterConstructor>::deserialize_depth(input, depth)?))),
            0xc31fc14a => Ok(Self::InputPasskeyResponseLogin(Box::new(<crate::generated::types::InputPasskeyResponseLoginConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputPaymentCredentials` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputPaymentCredentials {
    /// `inputPaymentCredentialsSaved`.
    InputPaymentCredentialsSaved(Box<crate::generated::types::InputPaymentCredentialsSavedConstructor>),
    /// `inputPaymentCredentials`.
    InputPaymentCredentials(Box<crate::generated::types::InputPaymentCredentialsConstructor>),
    /// `inputPaymentCredentialsApplePay`.
    InputPaymentCredentialsApplePay(Box<crate::generated::types::InputPaymentCredentialsApplePayConstructor>),
    /// `inputPaymentCredentialsGooglePay`.
    InputPaymentCredentialsGooglePay(Box<crate::generated::types::InputPaymentCredentialsGooglePayConstructor>),
}
impl crate::Serialize for InputPaymentCredentials {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputPaymentCredentialsSaved(v) => v.serialize(out),
            Self::InputPaymentCredentials(v) => v.serialize(out),
            Self::InputPaymentCredentialsApplePay(v) => v.serialize(out),
            Self::InputPaymentCredentialsGooglePay(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputPaymentCredentials {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc10eb2cf => Ok(Self::InputPaymentCredentialsSaved(Box::new(<crate::generated::types::InputPaymentCredentialsSavedConstructor>::deserialize_depth(input, depth)?))),
            0x3417d728 => Ok(Self::InputPaymentCredentials(Box::new(<crate::generated::types::InputPaymentCredentialsConstructor>::deserialize_depth(input, depth)?))),
            0x0aa1c39f => Ok(Self::InputPaymentCredentialsApplePay(Box::new(<crate::generated::types::InputPaymentCredentialsApplePayConstructor>::deserialize_depth(input, depth)?))),
            0x8ac32801 => Ok(Self::InputPaymentCredentialsGooglePay(Box::new(<crate::generated::types::InputPaymentCredentialsGooglePayConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputPeer` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputPeer {
    /// `inputPeerEmpty`.
    InputPeerEmpty(Box<crate::generated::types::InputPeerEmptyConstructor>),
    /// `inputPeerSelf`.
    InputPeerSelf(Box<crate::generated::types::InputPeerSelfConstructor>),
    /// `inputPeerChat`.
    InputPeerChat(Box<crate::generated::types::InputPeerChatConstructor>),
    /// `inputPeerUser`.
    InputPeerUser(Box<crate::generated::types::InputPeerUserConstructor>),
    /// `inputPeerChannel`.
    InputPeerChannel(Box<crate::generated::types::InputPeerChannelConstructor>),
    /// `inputPeerUserFromMessage`.
    InputPeerUserFromMessage(Box<crate::generated::types::InputPeerUserFromMessageConstructor>),
    /// `inputPeerChannelFromMessage`.
    InputPeerChannelFromMessage(Box<crate::generated::types::InputPeerChannelFromMessageConstructor>),
}
impl crate::Serialize for InputPeer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputPeerEmpty(v) => v.serialize(out),
            Self::InputPeerSelf(v) => v.serialize(out),
            Self::InputPeerChat(v) => v.serialize(out),
            Self::InputPeerUser(v) => v.serialize(out),
            Self::InputPeerChannel(v) => v.serialize(out),
            Self::InputPeerUserFromMessage(v) => v.serialize(out),
            Self::InputPeerChannelFromMessage(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputPeer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x7f3b18ea => Ok(Self::InputPeerEmpty(Box::new(<crate::generated::types::InputPeerEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x7da07ec9 => Ok(Self::InputPeerSelf(Box::new(<crate::generated::types::InputPeerSelfConstructor>::deserialize_depth(input, depth)?))),
            0x35a95cb9 => Ok(Self::InputPeerChat(Box::new(<crate::generated::types::InputPeerChatConstructor>::deserialize_depth(input, depth)?))),
            0xdde8a54c => Ok(Self::InputPeerUser(Box::new(<crate::generated::types::InputPeerUserConstructor>::deserialize_depth(input, depth)?))),
            0x27bcbbfc => Ok(Self::InputPeerChannel(Box::new(<crate::generated::types::InputPeerChannelConstructor>::deserialize_depth(input, depth)?))),
            0xa87b0a1c => Ok(Self::InputPeerUserFromMessage(Box::new(<crate::generated::types::InputPeerUserFromMessageConstructor>::deserialize_depth(input, depth)?))),
            0xbd2a0840 => Ok(Self::InputPeerChannelFromMessage(Box::new(<crate::generated::types::InputPeerChannelFromMessageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputPeerNotifySettings` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputPeerNotifySettings {
    /// `inputPeerNotifySettings`.
    InputPeerNotifySettings(Box<crate::generated::types::InputPeerNotifySettingsConstructor>),
}
impl crate::Serialize for InputPeerNotifySettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputPeerNotifySettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::InputPeerNotifySettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for InputPeerNotifySettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcacb6ae2 => Ok(Self::InputPeerNotifySettings(Box::new(<crate::generated::types::InputPeerNotifySettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::InputPeerNotifySettings(Box::new(<crate::generated::types::InputPeerNotifySettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `InputPhoneCall` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputPhoneCall {
    /// `inputPhoneCall`.
    InputPhoneCall(Box<crate::generated::types::InputPhoneCallConstructor>),
}
impl crate::Serialize for InputPhoneCall {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputPhoneCall(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::InputPhoneCall(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for InputPhoneCall {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1e36fded => Ok(Self::InputPhoneCall(Box::new(<crate::generated::types::InputPhoneCallConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::InputPhoneCall(Box::new(<crate::generated::types::InputPhoneCallConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `InputPhoto` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputPhoto {
    /// `inputPhotoEmpty`.
    InputPhotoEmpty(Box<crate::generated::types::InputPhotoEmptyConstructor>),
    /// `inputPhoto`.
    InputPhoto(Box<crate::generated::types::InputPhotoConstructor>),
}
impl crate::Serialize for InputPhoto {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputPhotoEmpty(v) => v.serialize(out),
            Self::InputPhoto(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputPhoto {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1cd7bf0d => Ok(Self::InputPhotoEmpty(Box::new(<crate::generated::types::InputPhotoEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x3bb3b94a => Ok(Self::InputPhoto(Box::new(<crate::generated::types::InputPhotoConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputPrivacyKey` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputPrivacyKey {
    /// `inputPrivacyKeyStatusTimestamp`.
    InputPrivacyKeyStatusTimestamp(Box<crate::generated::types::InputPrivacyKeyStatusTimestampConstructor>),
    /// `inputPrivacyKeyChatInvite`.
    InputPrivacyKeyChatInvite(Box<crate::generated::types::InputPrivacyKeyChatInviteConstructor>),
    /// `inputPrivacyKeyPhoneCall`.
    InputPrivacyKeyPhoneCall(Box<crate::generated::types::InputPrivacyKeyPhoneCallConstructor>),
    /// `inputPrivacyKeyPhoneP2P`.
    InputPrivacyKeyPhoneP2P(Box<crate::generated::types::InputPrivacyKeyPhoneP2PConstructor>),
    /// `inputPrivacyKeyForwards`.
    InputPrivacyKeyForwards(Box<crate::generated::types::InputPrivacyKeyForwardsConstructor>),
    /// `inputPrivacyKeyProfilePhoto`.
    InputPrivacyKeyProfilePhoto(Box<crate::generated::types::InputPrivacyKeyProfilePhotoConstructor>),
    /// `inputPrivacyKeyPhoneNumber`.
    InputPrivacyKeyPhoneNumber(Box<crate::generated::types::InputPrivacyKeyPhoneNumberConstructor>),
    /// `inputPrivacyKeyAddedByPhone`.
    InputPrivacyKeyAddedByPhone(Box<crate::generated::types::InputPrivacyKeyAddedByPhoneConstructor>),
    /// `inputPrivacyKeyVoiceMessages`.
    InputPrivacyKeyVoiceMessages(Box<crate::generated::types::InputPrivacyKeyVoiceMessagesConstructor>),
    /// `inputPrivacyKeyAbout`.
    InputPrivacyKeyAbout(Box<crate::generated::types::InputPrivacyKeyAboutConstructor>),
    /// `inputPrivacyKeyBirthday`.
    InputPrivacyKeyBirthday(Box<crate::generated::types::InputPrivacyKeyBirthdayConstructor>),
    /// `inputPrivacyKeyStarGiftsAutoSave`.
    InputPrivacyKeyStarGiftsAutoSave(Box<crate::generated::types::InputPrivacyKeyStarGiftsAutoSaveConstructor>),
    /// `inputPrivacyKeyNoPaidMessages`.
    InputPrivacyKeyNoPaidMessages(Box<crate::generated::types::InputPrivacyKeyNoPaidMessagesConstructor>),
    /// `inputPrivacyKeySavedMusic`.
    InputPrivacyKeySavedMusic(Box<crate::generated::types::InputPrivacyKeySavedMusicConstructor>),
}
impl crate::Serialize for InputPrivacyKey {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputPrivacyKeyStatusTimestamp(v) => v.serialize(out),
            Self::InputPrivacyKeyChatInvite(v) => v.serialize(out),
            Self::InputPrivacyKeyPhoneCall(v) => v.serialize(out),
            Self::InputPrivacyKeyPhoneP2P(v) => v.serialize(out),
            Self::InputPrivacyKeyForwards(v) => v.serialize(out),
            Self::InputPrivacyKeyProfilePhoto(v) => v.serialize(out),
            Self::InputPrivacyKeyPhoneNumber(v) => v.serialize(out),
            Self::InputPrivacyKeyAddedByPhone(v) => v.serialize(out),
            Self::InputPrivacyKeyVoiceMessages(v) => v.serialize(out),
            Self::InputPrivacyKeyAbout(v) => v.serialize(out),
            Self::InputPrivacyKeyBirthday(v) => v.serialize(out),
            Self::InputPrivacyKeyStarGiftsAutoSave(v) => v.serialize(out),
            Self::InputPrivacyKeyNoPaidMessages(v) => v.serialize(out),
            Self::InputPrivacyKeySavedMusic(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputPrivacyKey {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4f96cb18 => Ok(Self::InputPrivacyKeyStatusTimestamp(Box::new(<crate::generated::types::InputPrivacyKeyStatusTimestampConstructor>::deserialize_depth(input, depth)?))),
            0xbdfb0426 => Ok(Self::InputPrivacyKeyChatInvite(Box::new(<crate::generated::types::InputPrivacyKeyChatInviteConstructor>::deserialize_depth(input, depth)?))),
            0xfabadc5f => Ok(Self::InputPrivacyKeyPhoneCall(Box::new(<crate::generated::types::InputPrivacyKeyPhoneCallConstructor>::deserialize_depth(input, depth)?))),
            0xdb9e70d2 => Ok(Self::InputPrivacyKeyPhoneP2P(Box::new(<crate::generated::types::InputPrivacyKeyPhoneP2PConstructor>::deserialize_depth(input, depth)?))),
            0xa4dd4c08 => Ok(Self::InputPrivacyKeyForwards(Box::new(<crate::generated::types::InputPrivacyKeyForwardsConstructor>::deserialize_depth(input, depth)?))),
            0x5719bacc => Ok(Self::InputPrivacyKeyProfilePhoto(Box::new(<crate::generated::types::InputPrivacyKeyProfilePhotoConstructor>::deserialize_depth(input, depth)?))),
            0x0352dafa => Ok(Self::InputPrivacyKeyPhoneNumber(Box::new(<crate::generated::types::InputPrivacyKeyPhoneNumberConstructor>::deserialize_depth(input, depth)?))),
            0xd1219bdd => Ok(Self::InputPrivacyKeyAddedByPhone(Box::new(<crate::generated::types::InputPrivacyKeyAddedByPhoneConstructor>::deserialize_depth(input, depth)?))),
            0xaee69d68 => Ok(Self::InputPrivacyKeyVoiceMessages(Box::new(<crate::generated::types::InputPrivacyKeyVoiceMessagesConstructor>::deserialize_depth(input, depth)?))),
            0x3823cc40 => Ok(Self::InputPrivacyKeyAbout(Box::new(<crate::generated::types::InputPrivacyKeyAboutConstructor>::deserialize_depth(input, depth)?))),
            0xd65a11cc => Ok(Self::InputPrivacyKeyBirthday(Box::new(<crate::generated::types::InputPrivacyKeyBirthdayConstructor>::deserialize_depth(input, depth)?))),
            0xe1732341 => Ok(Self::InputPrivacyKeyStarGiftsAutoSave(Box::new(<crate::generated::types::InputPrivacyKeyStarGiftsAutoSaveConstructor>::deserialize_depth(input, depth)?))),
            0xbdc597b4 => Ok(Self::InputPrivacyKeyNoPaidMessages(Box::new(<crate::generated::types::InputPrivacyKeyNoPaidMessagesConstructor>::deserialize_depth(input, depth)?))),
            0x4dbe9226 => Ok(Self::InputPrivacyKeySavedMusic(Box::new(<crate::generated::types::InputPrivacyKeySavedMusicConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputPrivacyRule` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputPrivacyRule {
    /// `inputPrivacyValueAllowContacts`.
    InputPrivacyValueAllowContacts(Box<crate::generated::types::InputPrivacyValueAllowContactsConstructor>),
    /// `inputPrivacyValueAllowAll`.
    InputPrivacyValueAllowAll(Box<crate::generated::types::InputPrivacyValueAllowAllConstructor>),
    /// `inputPrivacyValueAllowUsers`.
    InputPrivacyValueAllowUsers(Box<crate::generated::types::InputPrivacyValueAllowUsersConstructor>),
    /// `inputPrivacyValueDisallowContacts`.
    InputPrivacyValueDisallowContacts(Box<crate::generated::types::InputPrivacyValueDisallowContactsConstructor>),
    /// `inputPrivacyValueDisallowAll`.
    InputPrivacyValueDisallowAll(Box<crate::generated::types::InputPrivacyValueDisallowAllConstructor>),
    /// `inputPrivacyValueDisallowUsers`.
    InputPrivacyValueDisallowUsers(Box<crate::generated::types::InputPrivacyValueDisallowUsersConstructor>),
    /// `inputPrivacyValueAllowChatParticipants`.
    InputPrivacyValueAllowChatParticipants(Box<crate::generated::types::InputPrivacyValueAllowChatParticipantsConstructor>),
    /// `inputPrivacyValueDisallowChatParticipants`.
    InputPrivacyValueDisallowChatParticipants(Box<crate::generated::types::InputPrivacyValueDisallowChatParticipantsConstructor>),
    /// `inputPrivacyValueAllowCloseFriends`.
    InputPrivacyValueAllowCloseFriends(Box<crate::generated::types::InputPrivacyValueAllowCloseFriendsConstructor>),
    /// `inputPrivacyValueAllowPremium`.
    InputPrivacyValueAllowPremium(Box<crate::generated::types::InputPrivacyValueAllowPremiumConstructor>),
    /// `inputPrivacyValueAllowBots`.
    InputPrivacyValueAllowBots(Box<crate::generated::types::InputPrivacyValueAllowBotsConstructor>),
    /// `inputPrivacyValueDisallowBots`.
    InputPrivacyValueDisallowBots(Box<crate::generated::types::InputPrivacyValueDisallowBotsConstructor>),
}
impl crate::Serialize for InputPrivacyRule {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputPrivacyValueAllowContacts(v) => v.serialize(out),
            Self::InputPrivacyValueAllowAll(v) => v.serialize(out),
            Self::InputPrivacyValueAllowUsers(v) => v.serialize(out),
            Self::InputPrivacyValueDisallowContacts(v) => v.serialize(out),
            Self::InputPrivacyValueDisallowAll(v) => v.serialize(out),
            Self::InputPrivacyValueDisallowUsers(v) => v.serialize(out),
            Self::InputPrivacyValueAllowChatParticipants(v) => v.serialize(out),
            Self::InputPrivacyValueDisallowChatParticipants(v) => v.serialize(out),
            Self::InputPrivacyValueAllowCloseFriends(v) => v.serialize(out),
            Self::InputPrivacyValueAllowPremium(v) => v.serialize(out),
            Self::InputPrivacyValueAllowBots(v) => v.serialize(out),
            Self::InputPrivacyValueDisallowBots(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputPrivacyRule {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x0d09e07b => Ok(Self::InputPrivacyValueAllowContacts(Box::new(<crate::generated::types::InputPrivacyValueAllowContactsConstructor>::deserialize_depth(input, depth)?))),
            0x184b35ce => Ok(Self::InputPrivacyValueAllowAll(Box::new(<crate::generated::types::InputPrivacyValueAllowAllConstructor>::deserialize_depth(input, depth)?))),
            0x131cc67f => Ok(Self::InputPrivacyValueAllowUsers(Box::new(<crate::generated::types::InputPrivacyValueAllowUsersConstructor>::deserialize_depth(input, depth)?))),
            0x0ba52007 => Ok(Self::InputPrivacyValueDisallowContacts(Box::new(<crate::generated::types::InputPrivacyValueDisallowContactsConstructor>::deserialize_depth(input, depth)?))),
            0xd66b66c9 => Ok(Self::InputPrivacyValueDisallowAll(Box::new(<crate::generated::types::InputPrivacyValueDisallowAllConstructor>::deserialize_depth(input, depth)?))),
            0x90110467 => Ok(Self::InputPrivacyValueDisallowUsers(Box::new(<crate::generated::types::InputPrivacyValueDisallowUsersConstructor>::deserialize_depth(input, depth)?))),
            0x840649cf => Ok(Self::InputPrivacyValueAllowChatParticipants(Box::new(<crate::generated::types::InputPrivacyValueAllowChatParticipantsConstructor>::deserialize_depth(input, depth)?))),
            0xe94f0f86 => Ok(Self::InputPrivacyValueDisallowChatParticipants(Box::new(<crate::generated::types::InputPrivacyValueDisallowChatParticipantsConstructor>::deserialize_depth(input, depth)?))),
            0x2f453e49 => Ok(Self::InputPrivacyValueAllowCloseFriends(Box::new(<crate::generated::types::InputPrivacyValueAllowCloseFriendsConstructor>::deserialize_depth(input, depth)?))),
            0x77cdc9f1 => Ok(Self::InputPrivacyValueAllowPremium(Box::new(<crate::generated::types::InputPrivacyValueAllowPremiumConstructor>::deserialize_depth(input, depth)?))),
            0x5a4fcce5 => Ok(Self::InputPrivacyValueAllowBots(Box::new(<crate::generated::types::InputPrivacyValueAllowBotsConstructor>::deserialize_depth(input, depth)?))),
            0xc4e57915 => Ok(Self::InputPrivacyValueDisallowBots(Box::new(<crate::generated::types::InputPrivacyValueDisallowBotsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputQuickReplyShortcut` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputQuickReplyShortcut {
    /// `inputQuickReplyShortcut`.
    InputQuickReplyShortcut(Box<crate::generated::types::InputQuickReplyShortcutConstructor>),
    /// `inputQuickReplyShortcutId`.
    InputQuickReplyShortcutId(Box<crate::generated::types::InputQuickReplyShortcutIdConstructor>),
}
impl crate::Serialize for InputQuickReplyShortcut {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputQuickReplyShortcut(v) => v.serialize(out),
            Self::InputQuickReplyShortcutId(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputQuickReplyShortcut {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x24596d41 => Ok(Self::InputQuickReplyShortcut(Box::new(<crate::generated::types::InputQuickReplyShortcutConstructor>::deserialize_depth(input, depth)?))),
            0x01190cf1 => Ok(Self::InputQuickReplyShortcutId(Box::new(<crate::generated::types::InputQuickReplyShortcutIdConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputReplyTo` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputReplyTo {
    /// `inputReplyToMessage`.
    InputReplyToMessage(Box<crate::generated::types::InputReplyToMessageConstructor>),
    /// `inputReplyToStory`.
    InputReplyToStory(Box<crate::generated::types::InputReplyToStoryConstructor>),
    /// `inputReplyToMonoForum`.
    InputReplyToMonoForum(Box<crate::generated::types::InputReplyToMonoForumConstructor>),
}
impl crate::Serialize for InputReplyTo {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputReplyToMessage(v) => v.serialize(out),
            Self::InputReplyToStory(v) => v.serialize(out),
            Self::InputReplyToMonoForum(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputReplyTo {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3bd4b7c2 => Ok(Self::InputReplyToMessage(Box::new(<crate::generated::types::InputReplyToMessageConstructor>::deserialize_depth(input, depth)?))),
            0x5881323a => Ok(Self::InputReplyToStory(Box::new(<crate::generated::types::InputReplyToStoryConstructor>::deserialize_depth(input, depth)?))),
            0x69d66c45 => Ok(Self::InputReplyToMonoForum(Box::new(<crate::generated::types::InputReplyToMonoForumConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputSavedStarGift` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputSavedStarGift {
    /// `inputSavedStarGiftUser`.
    InputSavedStarGiftUser(Box<crate::generated::types::InputSavedStarGiftUserConstructor>),
    /// `inputSavedStarGiftChat`.
    InputSavedStarGiftChat(Box<crate::generated::types::InputSavedStarGiftChatConstructor>),
    /// `inputSavedStarGiftSlug`.
    InputSavedStarGiftSlug(Box<crate::generated::types::InputSavedStarGiftSlugConstructor>),
}
impl crate::Serialize for InputSavedStarGift {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputSavedStarGiftUser(v) => v.serialize(out),
            Self::InputSavedStarGiftChat(v) => v.serialize(out),
            Self::InputSavedStarGiftSlug(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputSavedStarGift {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x69279795 => Ok(Self::InputSavedStarGiftUser(Box::new(<crate::generated::types::InputSavedStarGiftUserConstructor>::deserialize_depth(input, depth)?))),
            0xf101aa7f => Ok(Self::InputSavedStarGiftChat(Box::new(<crate::generated::types::InputSavedStarGiftChatConstructor>::deserialize_depth(input, depth)?))),
            0x2085c238 => Ok(Self::InputSavedStarGiftSlug(Box::new(<crate::generated::types::InputSavedStarGiftSlugConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputSecureFile` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputSecureFile {
    /// `inputSecureFileUploaded`.
    InputSecureFileUploaded(Box<crate::generated::types::InputSecureFileUploadedConstructor>),
    /// `inputSecureFile`.
    InputSecureFile(Box<crate::generated::types::InputSecureFileConstructor>),
}
impl crate::Serialize for InputSecureFile {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputSecureFileUploaded(v) => v.serialize(out),
            Self::InputSecureFile(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputSecureFile {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3334b0f0 => Ok(Self::InputSecureFileUploaded(Box::new(<crate::generated::types::InputSecureFileUploadedConstructor>::deserialize_depth(input, depth)?))),
            0x5367e5be => Ok(Self::InputSecureFile(Box::new(<crate::generated::types::InputSecureFileConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputSecureValue` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputSecureValue {
    /// `inputSecureValue`.
    InputSecureValue(Box<crate::generated::types::InputSecureValueConstructor>),
}
impl crate::Serialize for InputSecureValue {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputSecureValue(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::InputSecureValue(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for InputSecureValue {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xdb21d0a7 => Ok(Self::InputSecureValue(Box::new(<crate::generated::types::InputSecureValueConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::InputSecureValue(Box::new(<crate::generated::types::InputSecureValueConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `InputSingleMedia` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputSingleMedia {
    /// `inputSingleMedia`.
    InputSingleMedia(Box<crate::generated::types::InputSingleMediaConstructor>),
}
impl crate::Serialize for InputSingleMedia {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputSingleMedia(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::InputSingleMedia(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for InputSingleMedia {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1cc6e91f => Ok(Self::InputSingleMedia(Box::new(<crate::generated::types::InputSingleMediaConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::InputSingleMedia(Box::new(<crate::generated::types::InputSingleMediaConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `InputStarGiftAuction` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputStarGiftAuction {
    /// `inputStarGiftAuction`.
    InputStarGiftAuction(Box<crate::generated::types::InputStarGiftAuctionConstructor>),
    /// `inputStarGiftAuctionSlug`.
    InputStarGiftAuctionSlug(Box<crate::generated::types::InputStarGiftAuctionSlugConstructor>),
}
impl crate::Serialize for InputStarGiftAuction {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputStarGiftAuction(v) => v.serialize(out),
            Self::InputStarGiftAuctionSlug(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputStarGiftAuction {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x02e16c98 => Ok(Self::InputStarGiftAuction(Box::new(<crate::generated::types::InputStarGiftAuctionConstructor>::deserialize_depth(input, depth)?))),
            0x7ab58308 => Ok(Self::InputStarGiftAuctionSlug(Box::new(<crate::generated::types::InputStarGiftAuctionSlugConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputStarsTransaction` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputStarsTransaction {
    /// `inputStarsTransaction`.
    InputStarsTransaction(Box<crate::generated::types::InputStarsTransactionConstructor>),
}
impl crate::Serialize for InputStarsTransaction {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputStarsTransaction(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::InputStarsTransaction(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for InputStarsTransaction {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x206ae6d1 => Ok(Self::InputStarsTransaction(Box::new(<crate::generated::types::InputStarsTransactionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::InputStarsTransaction(Box::new(<crate::generated::types::InputStarsTransactionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `InputStickerSet` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputStickerSet {
    /// `inputStickerSetEmpty`.
    InputStickerSetEmpty(Box<crate::generated::types::InputStickerSetEmptyConstructor>),
    /// `inputStickerSetID`.
    InputStickerSetID(Box<crate::generated::types::InputStickerSetIDConstructor>),
    /// `inputStickerSetShortName`.
    InputStickerSetShortName(Box<crate::generated::types::InputStickerSetShortNameConstructor>),
    /// `inputStickerSetAnimatedEmoji`.
    InputStickerSetAnimatedEmoji(Box<crate::generated::types::InputStickerSetAnimatedEmojiConstructor>),
    /// `inputStickerSetDice`.
    InputStickerSetDice(Box<crate::generated::types::InputStickerSetDiceConstructor>),
    /// `inputStickerSetAnimatedEmojiAnimations`.
    InputStickerSetAnimatedEmojiAnimations(Box<crate::generated::types::InputStickerSetAnimatedEmojiAnimationsConstructor>),
    /// `inputStickerSetPremiumGifts`.
    InputStickerSetPremiumGifts(Box<crate::generated::types::InputStickerSetPremiumGiftsConstructor>),
    /// `inputStickerSetEmojiGenericAnimations`.
    InputStickerSetEmojiGenericAnimations(Box<crate::generated::types::InputStickerSetEmojiGenericAnimationsConstructor>),
    /// `inputStickerSetEmojiDefaultStatuses`.
    InputStickerSetEmojiDefaultStatuses(Box<crate::generated::types::InputStickerSetEmojiDefaultStatusesConstructor>),
    /// `inputStickerSetEmojiDefaultTopicIcons`.
    InputStickerSetEmojiDefaultTopicIcons(Box<crate::generated::types::InputStickerSetEmojiDefaultTopicIconsConstructor>),
    /// `inputStickerSetEmojiChannelDefaultStatuses`.
    InputStickerSetEmojiChannelDefaultStatuses(Box<crate::generated::types::InputStickerSetEmojiChannelDefaultStatusesConstructor>),
    /// `inputStickerSetTonGifts`.
    InputStickerSetTonGifts(Box<crate::generated::types::InputStickerSetTonGiftsConstructor>),
}
impl crate::Serialize for InputStickerSet {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputStickerSetEmpty(v) => v.serialize(out),
            Self::InputStickerSetID(v) => v.serialize(out),
            Self::InputStickerSetShortName(v) => v.serialize(out),
            Self::InputStickerSetAnimatedEmoji(v) => v.serialize(out),
            Self::InputStickerSetDice(v) => v.serialize(out),
            Self::InputStickerSetAnimatedEmojiAnimations(v) => v.serialize(out),
            Self::InputStickerSetPremiumGifts(v) => v.serialize(out),
            Self::InputStickerSetEmojiGenericAnimations(v) => v.serialize(out),
            Self::InputStickerSetEmojiDefaultStatuses(v) => v.serialize(out),
            Self::InputStickerSetEmojiDefaultTopicIcons(v) => v.serialize(out),
            Self::InputStickerSetEmojiChannelDefaultStatuses(v) => v.serialize(out),
            Self::InputStickerSetTonGifts(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputStickerSet {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xffb62b95 => Ok(Self::InputStickerSetEmpty(Box::new(<crate::generated::types::InputStickerSetEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x9de7a269 => Ok(Self::InputStickerSetID(Box::new(<crate::generated::types::InputStickerSetIDConstructor>::deserialize_depth(input, depth)?))),
            0x861cc8a0 => Ok(Self::InputStickerSetShortName(Box::new(<crate::generated::types::InputStickerSetShortNameConstructor>::deserialize_depth(input, depth)?))),
            0x028703c8 => Ok(Self::InputStickerSetAnimatedEmoji(Box::new(<crate::generated::types::InputStickerSetAnimatedEmojiConstructor>::deserialize_depth(input, depth)?))),
            0xe67f520e => Ok(Self::InputStickerSetDice(Box::new(<crate::generated::types::InputStickerSetDiceConstructor>::deserialize_depth(input, depth)?))),
            0x0cde3739 => Ok(Self::InputStickerSetAnimatedEmojiAnimations(Box::new(<crate::generated::types::InputStickerSetAnimatedEmojiAnimationsConstructor>::deserialize_depth(input, depth)?))),
            0xc88b3b02 => Ok(Self::InputStickerSetPremiumGifts(Box::new(<crate::generated::types::InputStickerSetPremiumGiftsConstructor>::deserialize_depth(input, depth)?))),
            0x04c4d4ce => Ok(Self::InputStickerSetEmojiGenericAnimations(Box::new(<crate::generated::types::InputStickerSetEmojiGenericAnimationsConstructor>::deserialize_depth(input, depth)?))),
            0x29d0f5ee => Ok(Self::InputStickerSetEmojiDefaultStatuses(Box::new(<crate::generated::types::InputStickerSetEmojiDefaultStatusesConstructor>::deserialize_depth(input, depth)?))),
            0x44c1f8e9 => Ok(Self::InputStickerSetEmojiDefaultTopicIcons(Box::new(<crate::generated::types::InputStickerSetEmojiDefaultTopicIconsConstructor>::deserialize_depth(input, depth)?))),
            0x49748553 => Ok(Self::InputStickerSetEmojiChannelDefaultStatuses(Box::new(<crate::generated::types::InputStickerSetEmojiChannelDefaultStatusesConstructor>::deserialize_depth(input, depth)?))),
            0x1cf671a0 => Ok(Self::InputStickerSetTonGifts(Box::new(<crate::generated::types::InputStickerSetTonGiftsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputStickerSetItem` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputStickerSetItem {
    /// `inputStickerSetItem`.
    InputStickerSetItem(Box<crate::generated::types::InputStickerSetItemConstructor>),
}
impl crate::Serialize for InputStickerSetItem {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputStickerSetItem(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::InputStickerSetItem(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for InputStickerSetItem {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x32da9e9c => Ok(Self::InputStickerSetItem(Box::new(<crate::generated::types::InputStickerSetItemConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::InputStickerSetItem(Box::new(<crate::generated::types::InputStickerSetItemConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `InputStickeredMedia` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputStickeredMedia {
    /// `inputStickeredMediaPhoto`.
    InputStickeredMediaPhoto(Box<crate::generated::types::InputStickeredMediaPhotoConstructor>),
    /// `inputStickeredMediaDocument`.
    InputStickeredMediaDocument(Box<crate::generated::types::InputStickeredMediaDocumentConstructor>),
}
impl crate::Serialize for InputStickeredMedia {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputStickeredMediaPhoto(v) => v.serialize(out),
            Self::InputStickeredMediaDocument(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputStickeredMedia {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4a992157 => Ok(Self::InputStickeredMediaPhoto(Box::new(<crate::generated::types::InputStickeredMediaPhotoConstructor>::deserialize_depth(input, depth)?))),
            0x0438865b => Ok(Self::InputStickeredMediaDocument(Box::new(<crate::generated::types::InputStickeredMediaDocumentConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputStorePaymentPurpose` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputStorePaymentPurpose {
    /// `inputStorePaymentPremiumSubscription`.
    InputStorePaymentPremiumSubscription(Box<crate::generated::types::InputStorePaymentPremiumSubscriptionConstructor>),
    /// `inputStorePaymentGiftPremium`.
    InputStorePaymentGiftPremium(Box<crate::generated::types::InputStorePaymentGiftPremiumConstructor>),
    /// `inputStorePaymentPremiumGiftCode`.
    InputStorePaymentPremiumGiftCode(Box<crate::generated::types::InputStorePaymentPremiumGiftCodeConstructor>),
    /// `inputStorePaymentPremiumGiveaway`.
    InputStorePaymentPremiumGiveaway(Box<crate::generated::types::InputStorePaymentPremiumGiveawayConstructor>),
    /// `inputStorePaymentStarsTopup`.
    InputStorePaymentStarsTopup(Box<crate::generated::types::InputStorePaymentStarsTopupConstructor>),
    /// `inputStorePaymentStarsGift`.
    InputStorePaymentStarsGift(Box<crate::generated::types::InputStorePaymentStarsGiftConstructor>),
    /// `inputStorePaymentStarsGiveaway`.
    InputStorePaymentStarsGiveaway(Box<crate::generated::types::InputStorePaymentStarsGiveawayConstructor>),
    /// `inputStorePaymentAuthCode`.
    InputStorePaymentAuthCode(Box<crate::generated::types::InputStorePaymentAuthCodeConstructor>),
}
impl crate::Serialize for InputStorePaymentPurpose {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputStorePaymentPremiumSubscription(v) => v.serialize(out),
            Self::InputStorePaymentGiftPremium(v) => v.serialize(out),
            Self::InputStorePaymentPremiumGiftCode(v) => v.serialize(out),
            Self::InputStorePaymentPremiumGiveaway(v) => v.serialize(out),
            Self::InputStorePaymentStarsTopup(v) => v.serialize(out),
            Self::InputStorePaymentStarsGift(v) => v.serialize(out),
            Self::InputStorePaymentStarsGiveaway(v) => v.serialize(out),
            Self::InputStorePaymentAuthCode(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputStorePaymentPurpose {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xa6751e66 => Ok(Self::InputStorePaymentPremiumSubscription(Box::new(<crate::generated::types::InputStorePaymentPremiumSubscriptionConstructor>::deserialize_depth(input, depth)?))),
            0x616f7fe8 => Ok(Self::InputStorePaymentGiftPremium(Box::new(<crate::generated::types::InputStorePaymentGiftPremiumConstructor>::deserialize_depth(input, depth)?))),
            0xfb790393 => Ok(Self::InputStorePaymentPremiumGiftCode(Box::new(<crate::generated::types::InputStorePaymentPremiumGiftCodeConstructor>::deserialize_depth(input, depth)?))),
            0x160544ca => Ok(Self::InputStorePaymentPremiumGiveaway(Box::new(<crate::generated::types::InputStorePaymentPremiumGiveawayConstructor>::deserialize_depth(input, depth)?))),
            0xf9a2a6cb => Ok(Self::InputStorePaymentStarsTopup(Box::new(<crate::generated::types::InputStorePaymentStarsTopupConstructor>::deserialize_depth(input, depth)?))),
            0x1d741ef7 => Ok(Self::InputStorePaymentStarsGift(Box::new(<crate::generated::types::InputStorePaymentStarsGiftConstructor>::deserialize_depth(input, depth)?))),
            0x751f08fa => Ok(Self::InputStorePaymentStarsGiveaway(Box::new(<crate::generated::types::InputStorePaymentStarsGiveawayConstructor>::deserialize_depth(input, depth)?))),
            0x3fc18057 => Ok(Self::InputStorePaymentAuthCode(Box::new(<crate::generated::types::InputStorePaymentAuthCodeConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputTheme` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputTheme {
    /// `inputTheme`.
    InputTheme(Box<crate::generated::types::InputThemeConstructor>),
    /// `inputThemeSlug`.
    InputThemeSlug(Box<crate::generated::types::InputThemeSlugConstructor>),
}
impl crate::Serialize for InputTheme {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputTheme(v) => v.serialize(out),
            Self::InputThemeSlug(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputTheme {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3c5693e9 => Ok(Self::InputTheme(Box::new(<crate::generated::types::InputThemeConstructor>::deserialize_depth(input, depth)?))),
            0xf5890df1 => Ok(Self::InputThemeSlug(Box::new(<crate::generated::types::InputThemeSlugConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputThemeSettings` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputThemeSettings {
    /// `inputThemeSettings`.
    InputThemeSettings(Box<crate::generated::types::InputThemeSettingsConstructor>),
}
impl crate::Serialize for InputThemeSettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputThemeSettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::InputThemeSettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for InputThemeSettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x8fde504f => Ok(Self::InputThemeSettings(Box::new(<crate::generated::types::InputThemeSettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::InputThemeSettings(Box::new(<crate::generated::types::InputThemeSettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `InputUser` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputUser {
    /// `inputUserEmpty`.
    InputUserEmpty(Box<crate::generated::types::InputUserEmptyConstructor>),
    /// `inputUserSelf`.
    InputUserSelf(Box<crate::generated::types::InputUserSelfConstructor>),
    /// `inputUser`.
    InputUser(Box<crate::generated::types::InputUserConstructor>),
    /// `inputUserFromMessage`.
    InputUserFromMessage(Box<crate::generated::types::InputUserFromMessageConstructor>),
}
impl crate::Serialize for InputUser {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputUserEmpty(v) => v.serialize(out),
            Self::InputUserSelf(v) => v.serialize(out),
            Self::InputUser(v) => v.serialize(out),
            Self::InputUserFromMessage(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputUser {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb98886cf => Ok(Self::InputUserEmpty(Box::new(<crate::generated::types::InputUserEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xf7c1b13f => Ok(Self::InputUserSelf(Box::new(<crate::generated::types::InputUserSelfConstructor>::deserialize_depth(input, depth)?))),
            0xf21158c6 => Ok(Self::InputUser(Box::new(<crate::generated::types::InputUserConstructor>::deserialize_depth(input, depth)?))),
            0x1da448e2 => Ok(Self::InputUserFromMessage(Box::new(<crate::generated::types::InputUserFromMessageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputWallPaper` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputWallPaper {
    /// `inputWallPaper`.
    InputWallPaper(Box<crate::generated::types::InputWallPaperConstructor>),
    /// `inputWallPaperSlug`.
    InputWallPaperSlug(Box<crate::generated::types::InputWallPaperSlugConstructor>),
    /// `inputWallPaperNoFile`.
    InputWallPaperNoFile(Box<crate::generated::types::InputWallPaperNoFileConstructor>),
}
impl crate::Serialize for InputWallPaper {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputWallPaper(v) => v.serialize(out),
            Self::InputWallPaperSlug(v) => v.serialize(out),
            Self::InputWallPaperNoFile(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputWallPaper {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe630b979 => Ok(Self::InputWallPaper(Box::new(<crate::generated::types::InputWallPaperConstructor>::deserialize_depth(input, depth)?))),
            0x72091c80 => Ok(Self::InputWallPaperSlug(Box::new(<crate::generated::types::InputWallPaperSlugConstructor>::deserialize_depth(input, depth)?))),
            0x967a462e => Ok(Self::InputWallPaperNoFile(Box::new(<crate::generated::types::InputWallPaperNoFileConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `InputWebDocument` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputWebDocument {
    /// `inputWebDocument`.
    InputWebDocument(Box<crate::generated::types::InputWebDocumentConstructor>),
}
impl crate::Serialize for InputWebDocument {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputWebDocument(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::InputWebDocument(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for InputWebDocument {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x9bed434d => Ok(Self::InputWebDocument(Box::new(<crate::generated::types::InputWebDocumentConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::InputWebDocument(Box::new(<crate::generated::types::InputWebDocumentConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `InputWebFileLocation` type.
#[derive(Debug, Clone, PartialEq)]
pub enum InputWebFileLocation {
    /// `inputWebFileLocation`.
    InputWebFileLocation(Box<crate::generated::types::InputWebFileLocationConstructor>),
    /// `inputWebFileGeoPointLocation`.
    InputWebFileGeoPointLocation(Box<crate::generated::types::InputWebFileGeoPointLocationConstructor>),
    /// `inputWebFileAudioAlbumThumbLocation`.
    InputWebFileAudioAlbumThumbLocation(Box<crate::generated::types::InputWebFileAudioAlbumThumbLocationConstructor>),
}
impl crate::Serialize for InputWebFileLocation {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputWebFileLocation(v) => v.serialize(out),
            Self::InputWebFileGeoPointLocation(v) => v.serialize(out),
            Self::InputWebFileAudioAlbumThumbLocation(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for InputWebFileLocation {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc239d686 => Ok(Self::InputWebFileLocation(Box::new(<crate::generated::types::InputWebFileLocationConstructor>::deserialize_depth(input, depth)?))),
            0x9f2221c9 => Ok(Self::InputWebFileGeoPointLocation(Box::new(<crate::generated::types::InputWebFileGeoPointLocationConstructor>::deserialize_depth(input, depth)?))),
            0xf46fe924 => Ok(Self::InputWebFileAudioAlbumThumbLocation(Box::new(<crate::generated::types::InputWebFileAudioAlbumThumbLocationConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `Invoice` type.
#[derive(Debug, Clone, PartialEq)]
pub enum Invoice {
    /// `invoice`.
    Invoice(Box<crate::generated::types::InvoiceConstructor>),
}
impl crate::Serialize for Invoice {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Invoice(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Invoice(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Invoice {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x049ee584 => Ok(Self::Invoice(Box::new(<crate::generated::types::InvoiceConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Invoice(Box::new(<crate::generated::types::InvoiceConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `JSONObjectValue` type.
#[derive(Debug, Clone, PartialEq)]
pub enum JSONObjectValue {
    /// `jsonObjectValue`.
    JsonObjectValue(Box<crate::generated::types::JsonObjectValueConstructor>),
}
impl crate::Serialize for JSONObjectValue {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::JsonObjectValue(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::JsonObjectValue(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for JSONObjectValue {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc0de1bd9 => Ok(Self::JsonObjectValue(Box::new(<crate::generated::types::JsonObjectValueConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::JsonObjectValue(Box::new(<crate::generated::types::JsonObjectValueConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `JSONValue` type.
#[derive(Debug, Clone, PartialEq)]
pub enum JSONValue {
    /// `jsonNull`.
    JsonNull(Box<crate::generated::types::JsonNullConstructor>),
    /// `jsonBool`.
    JsonBool(Box<crate::generated::types::JsonBoolConstructor>),
    /// `jsonNumber`.
    JsonNumber(Box<crate::generated::types::JsonNumberConstructor>),
    /// `jsonString`.
    JsonString(Box<crate::generated::types::JsonStringConstructor>),
    /// `jsonArray`.
    JsonArray(Box<crate::generated::types::JsonArrayConstructor>),
    /// `jsonObject`.
    JsonObject(Box<crate::generated::types::JsonObjectConstructor>),
}
impl crate::Serialize for JSONValue {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::JsonNull(v) => v.serialize(out),
            Self::JsonBool(v) => v.serialize(out),
            Self::JsonNumber(v) => v.serialize(out),
            Self::JsonString(v) => v.serialize(out),
            Self::JsonArray(v) => v.serialize(out),
            Self::JsonObject(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for JSONValue {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3f6d7b68 => Ok(Self::JsonNull(Box::new(<crate::generated::types::JsonNullConstructor>::deserialize_depth(input, depth)?))),
            0xc7345e6a => Ok(Self::JsonBool(Box::new(<crate::generated::types::JsonBoolConstructor>::deserialize_depth(input, depth)?))),
            0x2be0dfa4 => Ok(Self::JsonNumber(Box::new(<crate::generated::types::JsonNumberConstructor>::deserialize_depth(input, depth)?))),
            0xb71e767a => Ok(Self::JsonString(Box::new(<crate::generated::types::JsonStringConstructor>::deserialize_depth(input, depth)?))),
            0xf7444763 => Ok(Self::JsonArray(Box::new(<crate::generated::types::JsonArrayConstructor>::deserialize_depth(input, depth)?))),
            0x99c1d49d => Ok(Self::JsonObject(Box::new(<crate::generated::types::JsonObjectConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `KeyboardButton` type.
#[derive(Debug, Clone, PartialEq)]
pub enum KeyboardButton {
    /// `keyboardButton`.
    KeyboardButton(Box<crate::generated::types::KeyboardButtonConstructor>),
    /// `keyboardButtonUrl`.
    KeyboardButtonUrl(Box<crate::generated::types::KeyboardButtonUrlConstructor>),
    /// `keyboardButtonCallback`.
    KeyboardButtonCallback(Box<crate::generated::types::KeyboardButtonCallbackConstructor>),
    /// `keyboardButtonRequestPhone`.
    KeyboardButtonRequestPhone(Box<crate::generated::types::KeyboardButtonRequestPhoneConstructor>),
    /// `keyboardButtonRequestGeoLocation`.
    KeyboardButtonRequestGeoLocation(Box<crate::generated::types::KeyboardButtonRequestGeoLocationConstructor>),
    /// `keyboardButtonSwitchInline`.
    KeyboardButtonSwitchInline(Box<crate::generated::types::KeyboardButtonSwitchInlineConstructor>),
    /// `keyboardButtonGame`.
    KeyboardButtonGame(Box<crate::generated::types::KeyboardButtonGameConstructor>),
    /// `keyboardButtonBuy`.
    KeyboardButtonBuy(Box<crate::generated::types::KeyboardButtonBuyConstructor>),
    /// `keyboardButtonUrlAuth`.
    KeyboardButtonUrlAuth(Box<crate::generated::types::KeyboardButtonUrlAuthConstructor>),
    /// `inputKeyboardButtonUrlAuth`.
    InputKeyboardButtonUrlAuth(Box<crate::generated::types::InputKeyboardButtonUrlAuthConstructor>),
    /// `keyboardButtonRequestPoll`.
    KeyboardButtonRequestPoll(Box<crate::generated::types::KeyboardButtonRequestPollConstructor>),
    /// `inputKeyboardButtonUserProfile`.
    InputKeyboardButtonUserProfile(Box<crate::generated::types::InputKeyboardButtonUserProfileConstructor>),
    /// `keyboardButtonUserProfile`.
    KeyboardButtonUserProfile(Box<crate::generated::types::KeyboardButtonUserProfileConstructor>),
    /// `keyboardButtonWebView`.
    KeyboardButtonWebView(Box<crate::generated::types::KeyboardButtonWebViewConstructor>),
    /// `keyboardButtonSimpleWebView`.
    KeyboardButtonSimpleWebView(Box<crate::generated::types::KeyboardButtonSimpleWebViewConstructor>),
    /// `keyboardButtonRequestPeer`.
    KeyboardButtonRequestPeer(Box<crate::generated::types::KeyboardButtonRequestPeerConstructor>),
    /// `inputKeyboardButtonRequestPeer`.
    InputKeyboardButtonRequestPeer(Box<crate::generated::types::InputKeyboardButtonRequestPeerConstructor>),
    /// `keyboardButtonCopy`.
    KeyboardButtonCopy(Box<crate::generated::types::KeyboardButtonCopyConstructor>),
}
impl crate::Serialize for KeyboardButton {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::KeyboardButton(v) => v.serialize(out),
            Self::KeyboardButtonUrl(v) => v.serialize(out),
            Self::KeyboardButtonCallback(v) => v.serialize(out),
            Self::KeyboardButtonRequestPhone(v) => v.serialize(out),
            Self::KeyboardButtonRequestGeoLocation(v) => v.serialize(out),
            Self::KeyboardButtonSwitchInline(v) => v.serialize(out),
            Self::KeyboardButtonGame(v) => v.serialize(out),
            Self::KeyboardButtonBuy(v) => v.serialize(out),
            Self::KeyboardButtonUrlAuth(v) => v.serialize(out),
            Self::InputKeyboardButtonUrlAuth(v) => v.serialize(out),
            Self::KeyboardButtonRequestPoll(v) => v.serialize(out),
            Self::InputKeyboardButtonUserProfile(v) => v.serialize(out),
            Self::KeyboardButtonUserProfile(v) => v.serialize(out),
            Self::KeyboardButtonWebView(v) => v.serialize(out),
            Self::KeyboardButtonSimpleWebView(v) => v.serialize(out),
            Self::KeyboardButtonRequestPeer(v) => v.serialize(out),
            Self::InputKeyboardButtonRequestPeer(v) => v.serialize(out),
            Self::KeyboardButtonCopy(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for KeyboardButton {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x7d170cff => Ok(Self::KeyboardButton(Box::new(<crate::generated::types::KeyboardButtonConstructor>::deserialize_depth(input, depth)?))),
            0xd80c25ec => Ok(Self::KeyboardButtonUrl(Box::new(<crate::generated::types::KeyboardButtonUrlConstructor>::deserialize_depth(input, depth)?))),
            0xe62bc960 => Ok(Self::KeyboardButtonCallback(Box::new(<crate::generated::types::KeyboardButtonCallbackConstructor>::deserialize_depth(input, depth)?))),
            0x417efd8f => Ok(Self::KeyboardButtonRequestPhone(Box::new(<crate::generated::types::KeyboardButtonRequestPhoneConstructor>::deserialize_depth(input, depth)?))),
            0xaa40f94d => Ok(Self::KeyboardButtonRequestGeoLocation(Box::new(<crate::generated::types::KeyboardButtonRequestGeoLocationConstructor>::deserialize_depth(input, depth)?))),
            0x991399fc => Ok(Self::KeyboardButtonSwitchInline(Box::new(<crate::generated::types::KeyboardButtonSwitchInlineConstructor>::deserialize_depth(input, depth)?))),
            0x89c590f9 => Ok(Self::KeyboardButtonGame(Box::new(<crate::generated::types::KeyboardButtonGameConstructor>::deserialize_depth(input, depth)?))),
            0x3fa53905 => Ok(Self::KeyboardButtonBuy(Box::new(<crate::generated::types::KeyboardButtonBuyConstructor>::deserialize_depth(input, depth)?))),
            0xf51006f9 => Ok(Self::KeyboardButtonUrlAuth(Box::new(<crate::generated::types::KeyboardButtonUrlAuthConstructor>::deserialize_depth(input, depth)?))),
            0x68013e72 => Ok(Self::InputKeyboardButtonUrlAuth(Box::new(<crate::generated::types::InputKeyboardButtonUrlAuthConstructor>::deserialize_depth(input, depth)?))),
            0x7a11d782 => Ok(Self::KeyboardButtonRequestPoll(Box::new(<crate::generated::types::KeyboardButtonRequestPollConstructor>::deserialize_depth(input, depth)?))),
            0x7d5e07c7 => Ok(Self::InputKeyboardButtonUserProfile(Box::new(<crate::generated::types::InputKeyboardButtonUserProfileConstructor>::deserialize_depth(input, depth)?))),
            0xc0fd5d09 => Ok(Self::KeyboardButtonUserProfile(Box::new(<crate::generated::types::KeyboardButtonUserProfileConstructor>::deserialize_depth(input, depth)?))),
            0xe846b1a0 => Ok(Self::KeyboardButtonWebView(Box::new(<crate::generated::types::KeyboardButtonWebViewConstructor>::deserialize_depth(input, depth)?))),
            0xe15c4370 => Ok(Self::KeyboardButtonSimpleWebView(Box::new(<crate::generated::types::KeyboardButtonSimpleWebViewConstructor>::deserialize_depth(input, depth)?))),
            0x5b0f15f5 => Ok(Self::KeyboardButtonRequestPeer(Box::new(<crate::generated::types::KeyboardButtonRequestPeerConstructor>::deserialize_depth(input, depth)?))),
            0x02b78156 => Ok(Self::InputKeyboardButtonRequestPeer(Box::new(<crate::generated::types::InputKeyboardButtonRequestPeerConstructor>::deserialize_depth(input, depth)?))),
            0xbcc4af10 => Ok(Self::KeyboardButtonCopy(Box::new(<crate::generated::types::KeyboardButtonCopyConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `KeyboardButtonRow` type.
#[derive(Debug, Clone, PartialEq)]
pub enum KeyboardButtonRow {
    /// `keyboardButtonRow`.
    KeyboardButtonRow(Box<crate::generated::types::KeyboardButtonRowConstructor>),
}
impl crate::Serialize for KeyboardButtonRow {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::KeyboardButtonRow(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::KeyboardButtonRow(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for KeyboardButtonRow {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x77608b83 => Ok(Self::KeyboardButtonRow(Box::new(<crate::generated::types::KeyboardButtonRowConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::KeyboardButtonRow(Box::new(<crate::generated::types::KeyboardButtonRowConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `KeyboardButtonStyle` type.
#[derive(Debug, Clone, PartialEq)]
pub enum KeyboardButtonStyle {
    /// `keyboardButtonStyle`.
    KeyboardButtonStyle(Box<crate::generated::types::KeyboardButtonStyleConstructor>),
}
impl crate::Serialize for KeyboardButtonStyle {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::KeyboardButtonStyle(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::KeyboardButtonStyle(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for KeyboardButtonStyle {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4fdd3430 => Ok(Self::KeyboardButtonStyle(Box::new(<crate::generated::types::KeyboardButtonStyleConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::KeyboardButtonStyle(Box::new(<crate::generated::types::KeyboardButtonStyleConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `LabeledPrice` type.
#[derive(Debug, Clone, PartialEq)]
pub enum LabeledPrice {
    /// `labeledPrice`.
    LabeledPrice(Box<crate::generated::types::LabeledPriceConstructor>),
}
impl crate::Serialize for LabeledPrice {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::LabeledPrice(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::LabeledPrice(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for LabeledPrice {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcb296bf8 => Ok(Self::LabeledPrice(Box::new(<crate::generated::types::LabeledPriceConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::LabeledPrice(Box::new(<crate::generated::types::LabeledPriceConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `LangPackDifference` type.
#[derive(Debug, Clone, PartialEq)]
pub enum LangPackDifference {
    /// `langPackDifference`.
    LangPackDifference(Box<crate::generated::types::LangPackDifferenceConstructor>),
}
impl crate::Serialize for LangPackDifference {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::LangPackDifference(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::LangPackDifference(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for LangPackDifference {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xf385c1f6 => Ok(Self::LangPackDifference(Box::new(<crate::generated::types::LangPackDifferenceConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::LangPackDifference(Box::new(<crate::generated::types::LangPackDifferenceConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `LangPackLanguage` type.
#[derive(Debug, Clone, PartialEq)]
pub enum LangPackLanguage {
    /// `langPackLanguage`.
    LangPackLanguage(Box<crate::generated::types::LangPackLanguageConstructor>),
}
impl crate::Serialize for LangPackLanguage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::LangPackLanguage(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::LangPackLanguage(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for LangPackLanguage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xeeca5ce3 => Ok(Self::LangPackLanguage(Box::new(<crate::generated::types::LangPackLanguageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::LangPackLanguage(Box::new(<crate::generated::types::LangPackLanguageConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `LangPackString` type.
#[derive(Debug, Clone, PartialEq)]
pub enum LangPackString {
    /// `langPackString`.
    LangPackString(Box<crate::generated::types::LangPackStringConstructor>),
    /// `langPackStringPluralized`.
    LangPackStringPluralized(Box<crate::generated::types::LangPackStringPluralizedConstructor>),
    /// `langPackStringDeleted`.
    LangPackStringDeleted(Box<crate::generated::types::LangPackStringDeletedConstructor>),
}
impl crate::Serialize for LangPackString {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::LangPackString(v) => v.serialize(out),
            Self::LangPackStringPluralized(v) => v.serialize(out),
            Self::LangPackStringDeleted(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for LangPackString {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcad181f6 => Ok(Self::LangPackString(Box::new(<crate::generated::types::LangPackStringConstructor>::deserialize_depth(input, depth)?))),
            0x6c47ac9f => Ok(Self::LangPackStringPluralized(Box::new(<crate::generated::types::LangPackStringPluralizedConstructor>::deserialize_depth(input, depth)?))),
            0x2979eeb2 => Ok(Self::LangPackStringDeleted(Box::new(<crate::generated::types::LangPackStringDeletedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `MaskCoords` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MaskCoords {
    /// `maskCoords`.
    MaskCoords(Box<crate::generated::types::MaskCoordsConstructor>),
}
impl crate::Serialize for MaskCoords {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MaskCoords(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MaskCoords(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MaskCoords {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xaed6dbb2 => Ok(Self::MaskCoords(Box::new(<crate::generated::types::MaskCoordsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MaskCoords(Box::new(<crate::generated::types::MaskCoordsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `MediaArea` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MediaArea {
    /// `mediaAreaVenue`.
    MediaAreaVenue(Box<crate::generated::types::MediaAreaVenueConstructor>),
    /// `inputMediaAreaVenue`.
    InputMediaAreaVenue(Box<crate::generated::types::InputMediaAreaVenueConstructor>),
    /// `mediaAreaGeoPoint`.
    MediaAreaGeoPoint(Box<crate::generated::types::MediaAreaGeoPointConstructor>),
    /// `mediaAreaSuggestedReaction`.
    MediaAreaSuggestedReaction(Box<crate::generated::types::MediaAreaSuggestedReactionConstructor>),
    /// `mediaAreaChannelPost`.
    MediaAreaChannelPost(Box<crate::generated::types::MediaAreaChannelPostConstructor>),
    /// `inputMediaAreaChannelPost`.
    InputMediaAreaChannelPost(Box<crate::generated::types::InputMediaAreaChannelPostConstructor>),
    /// `mediaAreaUrl`.
    MediaAreaUrl(Box<crate::generated::types::MediaAreaUrlConstructor>),
    /// `mediaAreaWeather`.
    MediaAreaWeather(Box<crate::generated::types::MediaAreaWeatherConstructor>),
    /// `mediaAreaStarGift`.
    MediaAreaStarGift(Box<crate::generated::types::MediaAreaStarGiftConstructor>),
}
impl crate::Serialize for MediaArea {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MediaAreaVenue(v) => v.serialize(out),
            Self::InputMediaAreaVenue(v) => v.serialize(out),
            Self::MediaAreaGeoPoint(v) => v.serialize(out),
            Self::MediaAreaSuggestedReaction(v) => v.serialize(out),
            Self::MediaAreaChannelPost(v) => v.serialize(out),
            Self::InputMediaAreaChannelPost(v) => v.serialize(out),
            Self::MediaAreaUrl(v) => v.serialize(out),
            Self::MediaAreaWeather(v) => v.serialize(out),
            Self::MediaAreaStarGift(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for MediaArea {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xbe82db9c => Ok(Self::MediaAreaVenue(Box::new(<crate::generated::types::MediaAreaVenueConstructor>::deserialize_depth(input, depth)?))),
            0xb282217f => Ok(Self::InputMediaAreaVenue(Box::new(<crate::generated::types::InputMediaAreaVenueConstructor>::deserialize_depth(input, depth)?))),
            0xcad5452d => Ok(Self::MediaAreaGeoPoint(Box::new(<crate::generated::types::MediaAreaGeoPointConstructor>::deserialize_depth(input, depth)?))),
            0x14455871 => Ok(Self::MediaAreaSuggestedReaction(Box::new(<crate::generated::types::MediaAreaSuggestedReactionConstructor>::deserialize_depth(input, depth)?))),
            0x770416af => Ok(Self::MediaAreaChannelPost(Box::new(<crate::generated::types::MediaAreaChannelPostConstructor>::deserialize_depth(input, depth)?))),
            0x2271f2bf => Ok(Self::InputMediaAreaChannelPost(Box::new(<crate::generated::types::InputMediaAreaChannelPostConstructor>::deserialize_depth(input, depth)?))),
            0x37381085 => Ok(Self::MediaAreaUrl(Box::new(<crate::generated::types::MediaAreaUrlConstructor>::deserialize_depth(input, depth)?))),
            0x49a6549c => Ok(Self::MediaAreaWeather(Box::new(<crate::generated::types::MediaAreaWeatherConstructor>::deserialize_depth(input, depth)?))),
            0x5787686d => Ok(Self::MediaAreaStarGift(Box::new(<crate::generated::types::MediaAreaStarGiftConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `MediaAreaCoordinates` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MediaAreaCoordinates {
    /// `mediaAreaCoordinates`.
    MediaAreaCoordinates(Box<crate::generated::types::MediaAreaCoordinatesConstructor>),
}
impl crate::Serialize for MediaAreaCoordinates {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MediaAreaCoordinates(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MediaAreaCoordinates(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MediaAreaCoordinates {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcfc9e002 => Ok(Self::MediaAreaCoordinates(Box::new(<crate::generated::types::MediaAreaCoordinatesConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MediaAreaCoordinates(Box::new(<crate::generated::types::MediaAreaCoordinatesConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Message` type.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// `messageEmpty`.
    MessageEmpty(Box<crate::generated::types::MessageEmptyConstructor>),
    /// `message`.
    Message(Box<crate::generated::types::MessageConstructor>),
    /// `messageService`.
    MessageService(Box<crate::generated::types::MessageServiceConstructor>),
}
impl crate::Serialize for Message {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageEmpty(v) => v.serialize(out),
            Self::Message(v) => v.serialize(out),
            Self::MessageService(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for Message {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x90a6ca84 => Ok(Self::MessageEmpty(Box::new(<crate::generated::types::MessageEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x95ef6f2b => Ok(Self::Message(Box::new(<crate::generated::types::MessageConstructor>::deserialize_depth(input, depth)?))),
            0x7a800e0a => Ok(Self::MessageService(Box::new(<crate::generated::types::MessageServiceConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `MessageAction` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageAction {
    /// `messageActionEmpty`.
    MessageActionEmpty(Box<crate::generated::types::MessageActionEmptyConstructor>),
    /// `messageActionChatCreate`.
    MessageActionChatCreate(Box<crate::generated::types::MessageActionChatCreateConstructor>),
    /// `messageActionChatEditTitle`.
    MessageActionChatEditTitle(Box<crate::generated::types::MessageActionChatEditTitleConstructor>),
    /// `messageActionChatEditPhoto`.
    MessageActionChatEditPhoto(Box<crate::generated::types::MessageActionChatEditPhotoConstructor>),
    /// `messageActionChatDeletePhoto`.
    MessageActionChatDeletePhoto(Box<crate::generated::types::MessageActionChatDeletePhotoConstructor>),
    /// `messageActionChatAddUser`.
    MessageActionChatAddUser(Box<crate::generated::types::MessageActionChatAddUserConstructor>),
    /// `messageActionChatDeleteUser`.
    MessageActionChatDeleteUser(Box<crate::generated::types::MessageActionChatDeleteUserConstructor>),
    /// `messageActionChatJoinedByLink`.
    MessageActionChatJoinedByLink(Box<crate::generated::types::MessageActionChatJoinedByLinkConstructor>),
    /// `messageActionChannelCreate`.
    MessageActionChannelCreate(Box<crate::generated::types::MessageActionChannelCreateConstructor>),
    /// `messageActionChatMigrateTo`.
    MessageActionChatMigrateTo(Box<crate::generated::types::MessageActionChatMigrateToConstructor>),
    /// `messageActionChannelMigrateFrom`.
    MessageActionChannelMigrateFrom(Box<crate::generated::types::MessageActionChannelMigrateFromConstructor>),
    /// `messageActionPinMessage`.
    MessageActionPinMessage(Box<crate::generated::types::MessageActionPinMessageConstructor>),
    /// `messageActionHistoryClear`.
    MessageActionHistoryClear(Box<crate::generated::types::MessageActionHistoryClearConstructor>),
    /// `messageActionGameScore`.
    MessageActionGameScore(Box<crate::generated::types::MessageActionGameScoreConstructor>),
    /// `messageActionPaymentSentMe`.
    MessageActionPaymentSentMe(Box<crate::generated::types::MessageActionPaymentSentMeConstructor>),
    /// `messageActionPaymentSent`.
    MessageActionPaymentSent(Box<crate::generated::types::MessageActionPaymentSentConstructor>),
    /// `messageActionPhoneCall`.
    MessageActionPhoneCall(Box<crate::generated::types::MessageActionPhoneCallConstructor>),
    /// `messageActionScreenshotTaken`.
    MessageActionScreenshotTaken(Box<crate::generated::types::MessageActionScreenshotTakenConstructor>),
    /// `messageActionCustomAction`.
    MessageActionCustomAction(Box<crate::generated::types::MessageActionCustomActionConstructor>),
    /// `messageActionBotAllowed`.
    MessageActionBotAllowed(Box<crate::generated::types::MessageActionBotAllowedConstructor>),
    /// `messageActionSecureValuesSentMe`.
    MessageActionSecureValuesSentMe(Box<crate::generated::types::MessageActionSecureValuesSentMeConstructor>),
    /// `messageActionSecureValuesSent`.
    MessageActionSecureValuesSent(Box<crate::generated::types::MessageActionSecureValuesSentConstructor>),
    /// `messageActionContactSignUp`.
    MessageActionContactSignUp(Box<crate::generated::types::MessageActionContactSignUpConstructor>),
    /// `messageActionGeoProximityReached`.
    MessageActionGeoProximityReached(Box<crate::generated::types::MessageActionGeoProximityReachedConstructor>),
    /// `messageActionGroupCall`.
    MessageActionGroupCall(Box<crate::generated::types::MessageActionGroupCallConstructor>),
    /// `messageActionInviteToGroupCall`.
    MessageActionInviteToGroupCall(Box<crate::generated::types::MessageActionInviteToGroupCallConstructor>),
    /// `messageActionSetMessagesTTL`.
    MessageActionSetMessagesTTL(Box<crate::generated::types::MessageActionSetMessagesTTLConstructor>),
    /// `messageActionGroupCallScheduled`.
    MessageActionGroupCallScheduled(Box<crate::generated::types::MessageActionGroupCallScheduledConstructor>),
    /// `messageActionSetChatTheme`.
    MessageActionSetChatTheme(Box<crate::generated::types::MessageActionSetChatThemeConstructor>),
    /// `messageActionChatJoinedByRequest`.
    MessageActionChatJoinedByRequest(Box<crate::generated::types::MessageActionChatJoinedByRequestConstructor>),
    /// `messageActionWebViewDataSentMe`.
    MessageActionWebViewDataSentMe(Box<crate::generated::types::MessageActionWebViewDataSentMeConstructor>),
    /// `messageActionWebViewDataSent`.
    MessageActionWebViewDataSent(Box<crate::generated::types::MessageActionWebViewDataSentConstructor>),
    /// `messageActionGiftPremium`.
    MessageActionGiftPremium(Box<crate::generated::types::MessageActionGiftPremiumConstructor>),
    /// `messageActionTopicCreate`.
    MessageActionTopicCreate(Box<crate::generated::types::MessageActionTopicCreateConstructor>),
    /// `messageActionTopicEdit`.
    MessageActionTopicEdit(Box<crate::generated::types::MessageActionTopicEditConstructor>),
    /// `messageActionSuggestProfilePhoto`.
    MessageActionSuggestProfilePhoto(Box<crate::generated::types::MessageActionSuggestProfilePhotoConstructor>),
    /// `messageActionRequestedPeer`.
    MessageActionRequestedPeer(Box<crate::generated::types::MessageActionRequestedPeerConstructor>),
    /// `messageActionSetChatWallPaper`.
    MessageActionSetChatWallPaper(Box<crate::generated::types::MessageActionSetChatWallPaperConstructor>),
    /// `messageActionGiftCode`.
    MessageActionGiftCode(Box<crate::generated::types::MessageActionGiftCodeConstructor>),
    /// `messageActionGiveawayLaunch`.
    MessageActionGiveawayLaunch(Box<crate::generated::types::MessageActionGiveawayLaunchConstructor>),
    /// `messageActionGiveawayResults`.
    MessageActionGiveawayResults(Box<crate::generated::types::MessageActionGiveawayResultsConstructor>),
    /// `messageActionBoostApply`.
    MessageActionBoostApply(Box<crate::generated::types::MessageActionBoostApplyConstructor>),
    /// `messageActionRequestedPeerSentMe`.
    MessageActionRequestedPeerSentMe(Box<crate::generated::types::MessageActionRequestedPeerSentMeConstructor>),
    /// `messageActionPaymentRefunded`.
    MessageActionPaymentRefunded(Box<crate::generated::types::MessageActionPaymentRefundedConstructor>),
    /// `messageActionGiftStars`.
    MessageActionGiftStars(Box<crate::generated::types::MessageActionGiftStarsConstructor>),
    /// `messageActionPrizeStars`.
    MessageActionPrizeStars(Box<crate::generated::types::MessageActionPrizeStarsConstructor>),
    /// `messageActionStarGift`.
    MessageActionStarGift(Box<crate::generated::types::MessageActionStarGiftConstructor>),
    /// `messageActionStarGiftUnique`.
    MessageActionStarGiftUnique(Box<crate::generated::types::MessageActionStarGiftUniqueConstructor>),
    /// `messageActionPaidMessagesRefunded`.
    MessageActionPaidMessagesRefunded(Box<crate::generated::types::MessageActionPaidMessagesRefundedConstructor>),
    /// `messageActionPaidMessagesPrice`.
    MessageActionPaidMessagesPrice(Box<crate::generated::types::MessageActionPaidMessagesPriceConstructor>),
    /// `messageActionConferenceCall`.
    MessageActionConferenceCall(Box<crate::generated::types::MessageActionConferenceCallConstructor>),
    /// `messageActionTodoCompletions`.
    MessageActionTodoCompletions(Box<crate::generated::types::MessageActionTodoCompletionsConstructor>),
    /// `messageActionTodoAppendTasks`.
    MessageActionTodoAppendTasks(Box<crate::generated::types::MessageActionTodoAppendTasksConstructor>),
    /// `messageActionSuggestedPostApproval`.
    MessageActionSuggestedPostApproval(Box<crate::generated::types::MessageActionSuggestedPostApprovalConstructor>),
    /// `messageActionSuggestedPostSuccess`.
    MessageActionSuggestedPostSuccess(Box<crate::generated::types::MessageActionSuggestedPostSuccessConstructor>),
    /// `messageActionSuggestedPostRefund`.
    MessageActionSuggestedPostRefund(Box<crate::generated::types::MessageActionSuggestedPostRefundConstructor>),
    /// `messageActionGiftTon`.
    MessageActionGiftTon(Box<crate::generated::types::MessageActionGiftTonConstructor>),
    /// `messageActionSuggestBirthday`.
    MessageActionSuggestBirthday(Box<crate::generated::types::MessageActionSuggestBirthdayConstructor>),
    /// `messageActionStarGiftPurchaseOffer`.
    MessageActionStarGiftPurchaseOffer(Box<crate::generated::types::MessageActionStarGiftPurchaseOfferConstructor>),
    /// `messageActionStarGiftPurchaseOfferDeclined`.
    MessageActionStarGiftPurchaseOfferDeclined(Box<crate::generated::types::MessageActionStarGiftPurchaseOfferDeclinedConstructor>),
    /// `messageActionNewCreatorPending`.
    MessageActionNewCreatorPending(Box<crate::generated::types::MessageActionNewCreatorPendingConstructor>),
    /// `messageActionChangeCreator`.
    MessageActionChangeCreator(Box<crate::generated::types::MessageActionChangeCreatorConstructor>),
    /// `messageActionNoForwardsToggle`.
    MessageActionNoForwardsToggle(Box<crate::generated::types::MessageActionNoForwardsToggleConstructor>),
    /// `messageActionNoForwardsRequest`.
    MessageActionNoForwardsRequest(Box<crate::generated::types::MessageActionNoForwardsRequestConstructor>),
    /// `messageActionPollAppendAnswer`.
    MessageActionPollAppendAnswer(Box<crate::generated::types::MessageActionPollAppendAnswerConstructor>),
    /// `messageActionPollDeleteAnswer`.
    MessageActionPollDeleteAnswer(Box<crate::generated::types::MessageActionPollDeleteAnswerConstructor>),
    /// `messageActionManagedBotCreated`.
    MessageActionManagedBotCreated(Box<crate::generated::types::MessageActionManagedBotCreatedConstructor>),
}
impl crate::Serialize for MessageAction {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageActionEmpty(v) => v.serialize(out),
            Self::MessageActionChatCreate(v) => v.serialize(out),
            Self::MessageActionChatEditTitle(v) => v.serialize(out),
            Self::MessageActionChatEditPhoto(v) => v.serialize(out),
            Self::MessageActionChatDeletePhoto(v) => v.serialize(out),
            Self::MessageActionChatAddUser(v) => v.serialize(out),
            Self::MessageActionChatDeleteUser(v) => v.serialize(out),
            Self::MessageActionChatJoinedByLink(v) => v.serialize(out),
            Self::MessageActionChannelCreate(v) => v.serialize(out),
            Self::MessageActionChatMigrateTo(v) => v.serialize(out),
            Self::MessageActionChannelMigrateFrom(v) => v.serialize(out),
            Self::MessageActionPinMessage(v) => v.serialize(out),
            Self::MessageActionHistoryClear(v) => v.serialize(out),
            Self::MessageActionGameScore(v) => v.serialize(out),
            Self::MessageActionPaymentSentMe(v) => v.serialize(out),
            Self::MessageActionPaymentSent(v) => v.serialize(out),
            Self::MessageActionPhoneCall(v) => v.serialize(out),
            Self::MessageActionScreenshotTaken(v) => v.serialize(out),
            Self::MessageActionCustomAction(v) => v.serialize(out),
            Self::MessageActionBotAllowed(v) => v.serialize(out),
            Self::MessageActionSecureValuesSentMe(v) => v.serialize(out),
            Self::MessageActionSecureValuesSent(v) => v.serialize(out),
            Self::MessageActionContactSignUp(v) => v.serialize(out),
            Self::MessageActionGeoProximityReached(v) => v.serialize(out),
            Self::MessageActionGroupCall(v) => v.serialize(out),
            Self::MessageActionInviteToGroupCall(v) => v.serialize(out),
            Self::MessageActionSetMessagesTTL(v) => v.serialize(out),
            Self::MessageActionGroupCallScheduled(v) => v.serialize(out),
            Self::MessageActionSetChatTheme(v) => v.serialize(out),
            Self::MessageActionChatJoinedByRequest(v) => v.serialize(out),
            Self::MessageActionWebViewDataSentMe(v) => v.serialize(out),
            Self::MessageActionWebViewDataSent(v) => v.serialize(out),
            Self::MessageActionGiftPremium(v) => v.serialize(out),
            Self::MessageActionTopicCreate(v) => v.serialize(out),
            Self::MessageActionTopicEdit(v) => v.serialize(out),
            Self::MessageActionSuggestProfilePhoto(v) => v.serialize(out),
            Self::MessageActionRequestedPeer(v) => v.serialize(out),
            Self::MessageActionSetChatWallPaper(v) => v.serialize(out),
            Self::MessageActionGiftCode(v) => v.serialize(out),
            Self::MessageActionGiveawayLaunch(v) => v.serialize(out),
            Self::MessageActionGiveawayResults(v) => v.serialize(out),
            Self::MessageActionBoostApply(v) => v.serialize(out),
            Self::MessageActionRequestedPeerSentMe(v) => v.serialize(out),
            Self::MessageActionPaymentRefunded(v) => v.serialize(out),
            Self::MessageActionGiftStars(v) => v.serialize(out),
            Self::MessageActionPrizeStars(v) => v.serialize(out),
            Self::MessageActionStarGift(v) => v.serialize(out),
            Self::MessageActionStarGiftUnique(v) => v.serialize(out),
            Self::MessageActionPaidMessagesRefunded(v) => v.serialize(out),
            Self::MessageActionPaidMessagesPrice(v) => v.serialize(out),
            Self::MessageActionConferenceCall(v) => v.serialize(out),
            Self::MessageActionTodoCompletions(v) => v.serialize(out),
            Self::MessageActionTodoAppendTasks(v) => v.serialize(out),
            Self::MessageActionSuggestedPostApproval(v) => v.serialize(out),
            Self::MessageActionSuggestedPostSuccess(v) => v.serialize(out),
            Self::MessageActionSuggestedPostRefund(v) => v.serialize(out),
            Self::MessageActionGiftTon(v) => v.serialize(out),
            Self::MessageActionSuggestBirthday(v) => v.serialize(out),
            Self::MessageActionStarGiftPurchaseOffer(v) => v.serialize(out),
            Self::MessageActionStarGiftPurchaseOfferDeclined(v) => v.serialize(out),
            Self::MessageActionNewCreatorPending(v) => v.serialize(out),
            Self::MessageActionChangeCreator(v) => v.serialize(out),
            Self::MessageActionNoForwardsToggle(v) => v.serialize(out),
            Self::MessageActionNoForwardsRequest(v) => v.serialize(out),
            Self::MessageActionPollAppendAnswer(v) => v.serialize(out),
            Self::MessageActionPollDeleteAnswer(v) => v.serialize(out),
            Self::MessageActionManagedBotCreated(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for MessageAction {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb6aef7b0 => Ok(Self::MessageActionEmpty(Box::new(<crate::generated::types::MessageActionEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xbd47cbad => Ok(Self::MessageActionChatCreate(Box::new(<crate::generated::types::MessageActionChatCreateConstructor>::deserialize_depth(input, depth)?))),
            0xb5a1ce5a => Ok(Self::MessageActionChatEditTitle(Box::new(<crate::generated::types::MessageActionChatEditTitleConstructor>::deserialize_depth(input, depth)?))),
            0x7fcb13a8 => Ok(Self::MessageActionChatEditPhoto(Box::new(<crate::generated::types::MessageActionChatEditPhotoConstructor>::deserialize_depth(input, depth)?))),
            0x95e3fbef => Ok(Self::MessageActionChatDeletePhoto(Box::new(<crate::generated::types::MessageActionChatDeletePhotoConstructor>::deserialize_depth(input, depth)?))),
            0x15cefd00 => Ok(Self::MessageActionChatAddUser(Box::new(<crate::generated::types::MessageActionChatAddUserConstructor>::deserialize_depth(input, depth)?))),
            0xa43f30cc => Ok(Self::MessageActionChatDeleteUser(Box::new(<crate::generated::types::MessageActionChatDeleteUserConstructor>::deserialize_depth(input, depth)?))),
            0x031224c3 => Ok(Self::MessageActionChatJoinedByLink(Box::new(<crate::generated::types::MessageActionChatJoinedByLinkConstructor>::deserialize_depth(input, depth)?))),
            0x95d2ac92 => Ok(Self::MessageActionChannelCreate(Box::new(<crate::generated::types::MessageActionChannelCreateConstructor>::deserialize_depth(input, depth)?))),
            0xe1037f92 => Ok(Self::MessageActionChatMigrateTo(Box::new(<crate::generated::types::MessageActionChatMigrateToConstructor>::deserialize_depth(input, depth)?))),
            0xea3948e9 => Ok(Self::MessageActionChannelMigrateFrom(Box::new(<crate::generated::types::MessageActionChannelMigrateFromConstructor>::deserialize_depth(input, depth)?))),
            0x94bd38ed => Ok(Self::MessageActionPinMessage(Box::new(<crate::generated::types::MessageActionPinMessageConstructor>::deserialize_depth(input, depth)?))),
            0x9fbab604 => Ok(Self::MessageActionHistoryClear(Box::new(<crate::generated::types::MessageActionHistoryClearConstructor>::deserialize_depth(input, depth)?))),
            0x92a72876 => Ok(Self::MessageActionGameScore(Box::new(<crate::generated::types::MessageActionGameScoreConstructor>::deserialize_depth(input, depth)?))),
            0xffa00ccc => Ok(Self::MessageActionPaymentSentMe(Box::new(<crate::generated::types::MessageActionPaymentSentMeConstructor>::deserialize_depth(input, depth)?))),
            0xc624b16e => Ok(Self::MessageActionPaymentSent(Box::new(<crate::generated::types::MessageActionPaymentSentConstructor>::deserialize_depth(input, depth)?))),
            0x80e11a7f => Ok(Self::MessageActionPhoneCall(Box::new(<crate::generated::types::MessageActionPhoneCallConstructor>::deserialize_depth(input, depth)?))),
            0x4792929b => Ok(Self::MessageActionScreenshotTaken(Box::new(<crate::generated::types::MessageActionScreenshotTakenConstructor>::deserialize_depth(input, depth)?))),
            0xfae69f56 => Ok(Self::MessageActionCustomAction(Box::new(<crate::generated::types::MessageActionCustomActionConstructor>::deserialize_depth(input, depth)?))),
            0xc516d679 => Ok(Self::MessageActionBotAllowed(Box::new(<crate::generated::types::MessageActionBotAllowedConstructor>::deserialize_depth(input, depth)?))),
            0x1b287353 => Ok(Self::MessageActionSecureValuesSentMe(Box::new(<crate::generated::types::MessageActionSecureValuesSentMeConstructor>::deserialize_depth(input, depth)?))),
            0xd95c6154 => Ok(Self::MessageActionSecureValuesSent(Box::new(<crate::generated::types::MessageActionSecureValuesSentConstructor>::deserialize_depth(input, depth)?))),
            0xf3f25f76 => Ok(Self::MessageActionContactSignUp(Box::new(<crate::generated::types::MessageActionContactSignUpConstructor>::deserialize_depth(input, depth)?))),
            0x98e0d697 => Ok(Self::MessageActionGeoProximityReached(Box::new(<crate::generated::types::MessageActionGeoProximityReachedConstructor>::deserialize_depth(input, depth)?))),
            0x7a0d7f42 => Ok(Self::MessageActionGroupCall(Box::new(<crate::generated::types::MessageActionGroupCallConstructor>::deserialize_depth(input, depth)?))),
            0x502f92f7 => Ok(Self::MessageActionInviteToGroupCall(Box::new(<crate::generated::types::MessageActionInviteToGroupCallConstructor>::deserialize_depth(input, depth)?))),
            0x3c134d7b => Ok(Self::MessageActionSetMessagesTTL(Box::new(<crate::generated::types::MessageActionSetMessagesTTLConstructor>::deserialize_depth(input, depth)?))),
            0xb3a07661 => Ok(Self::MessageActionGroupCallScheduled(Box::new(<crate::generated::types::MessageActionGroupCallScheduledConstructor>::deserialize_depth(input, depth)?))),
            0xb91bbd3a => Ok(Self::MessageActionSetChatTheme(Box::new(<crate::generated::types::MessageActionSetChatThemeConstructor>::deserialize_depth(input, depth)?))),
            0xebbca3cb => Ok(Self::MessageActionChatJoinedByRequest(Box::new(<crate::generated::types::MessageActionChatJoinedByRequestConstructor>::deserialize_depth(input, depth)?))),
            0x47dd8079 => Ok(Self::MessageActionWebViewDataSentMe(Box::new(<crate::generated::types::MessageActionWebViewDataSentMeConstructor>::deserialize_depth(input, depth)?))),
            0xb4c38cb5 => Ok(Self::MessageActionWebViewDataSent(Box::new(<crate::generated::types::MessageActionWebViewDataSentConstructor>::deserialize_depth(input, depth)?))),
            0x48e91302 => Ok(Self::MessageActionGiftPremium(Box::new(<crate::generated::types::MessageActionGiftPremiumConstructor>::deserialize_depth(input, depth)?))),
            0x0d999256 => Ok(Self::MessageActionTopicCreate(Box::new(<crate::generated::types::MessageActionTopicCreateConstructor>::deserialize_depth(input, depth)?))),
            0xc0944820 => Ok(Self::MessageActionTopicEdit(Box::new(<crate::generated::types::MessageActionTopicEditConstructor>::deserialize_depth(input, depth)?))),
            0x57de635e => Ok(Self::MessageActionSuggestProfilePhoto(Box::new(<crate::generated::types::MessageActionSuggestProfilePhotoConstructor>::deserialize_depth(input, depth)?))),
            0x31518e9b => Ok(Self::MessageActionRequestedPeer(Box::new(<crate::generated::types::MessageActionRequestedPeerConstructor>::deserialize_depth(input, depth)?))),
            0x5060a3f4 => Ok(Self::MessageActionSetChatWallPaper(Box::new(<crate::generated::types::MessageActionSetChatWallPaperConstructor>::deserialize_depth(input, depth)?))),
            0x31c48347 => Ok(Self::MessageActionGiftCode(Box::new(<crate::generated::types::MessageActionGiftCodeConstructor>::deserialize_depth(input, depth)?))),
            0xa80f51e4 => Ok(Self::MessageActionGiveawayLaunch(Box::new(<crate::generated::types::MessageActionGiveawayLaunchConstructor>::deserialize_depth(input, depth)?))),
            0x87e2f155 => Ok(Self::MessageActionGiveawayResults(Box::new(<crate::generated::types::MessageActionGiveawayResultsConstructor>::deserialize_depth(input, depth)?))),
            0xcc02aa6d => Ok(Self::MessageActionBoostApply(Box::new(<crate::generated::types::MessageActionBoostApplyConstructor>::deserialize_depth(input, depth)?))),
            0x93b31848 => Ok(Self::MessageActionRequestedPeerSentMe(Box::new(<crate::generated::types::MessageActionRequestedPeerSentMeConstructor>::deserialize_depth(input, depth)?))),
            0x41b3e202 => Ok(Self::MessageActionPaymentRefunded(Box::new(<crate::generated::types::MessageActionPaymentRefundedConstructor>::deserialize_depth(input, depth)?))),
            0x45d5b021 => Ok(Self::MessageActionGiftStars(Box::new(<crate::generated::types::MessageActionGiftStarsConstructor>::deserialize_depth(input, depth)?))),
            0xb00c47a2 => Ok(Self::MessageActionPrizeStars(Box::new(<crate::generated::types::MessageActionPrizeStarsConstructor>::deserialize_depth(input, depth)?))),
            0xea2c31d3 => Ok(Self::MessageActionStarGift(Box::new(<crate::generated::types::MessageActionStarGiftConstructor>::deserialize_depth(input, depth)?))),
            0xe6c31522 => Ok(Self::MessageActionStarGiftUnique(Box::new(<crate::generated::types::MessageActionStarGiftUniqueConstructor>::deserialize_depth(input, depth)?))),
            0xac1f1fcd => Ok(Self::MessageActionPaidMessagesRefunded(Box::new(<crate::generated::types::MessageActionPaidMessagesRefundedConstructor>::deserialize_depth(input, depth)?))),
            0x84b88578 => Ok(Self::MessageActionPaidMessagesPrice(Box::new(<crate::generated::types::MessageActionPaidMessagesPriceConstructor>::deserialize_depth(input, depth)?))),
            0x2ffe2f7a => Ok(Self::MessageActionConferenceCall(Box::new(<crate::generated::types::MessageActionConferenceCallConstructor>::deserialize_depth(input, depth)?))),
            0xcc7c5c89 => Ok(Self::MessageActionTodoCompletions(Box::new(<crate::generated::types::MessageActionTodoCompletionsConstructor>::deserialize_depth(input, depth)?))),
            0xc7edbc83 => Ok(Self::MessageActionTodoAppendTasks(Box::new(<crate::generated::types::MessageActionTodoAppendTasksConstructor>::deserialize_depth(input, depth)?))),
            0xee7a1596 => Ok(Self::MessageActionSuggestedPostApproval(Box::new(<crate::generated::types::MessageActionSuggestedPostApprovalConstructor>::deserialize_depth(input, depth)?))),
            0x95ddcf69 => Ok(Self::MessageActionSuggestedPostSuccess(Box::new(<crate::generated::types::MessageActionSuggestedPostSuccessConstructor>::deserialize_depth(input, depth)?))),
            0x69f916f8 => Ok(Self::MessageActionSuggestedPostRefund(Box::new(<crate::generated::types::MessageActionSuggestedPostRefundConstructor>::deserialize_depth(input, depth)?))),
            0xa8a3c699 => Ok(Self::MessageActionGiftTon(Box::new(<crate::generated::types::MessageActionGiftTonConstructor>::deserialize_depth(input, depth)?))),
            0x2c8f2a25 => Ok(Self::MessageActionSuggestBirthday(Box::new(<crate::generated::types::MessageActionSuggestBirthdayConstructor>::deserialize_depth(input, depth)?))),
            0x774278d4 => Ok(Self::MessageActionStarGiftPurchaseOffer(Box::new(<crate::generated::types::MessageActionStarGiftPurchaseOfferConstructor>::deserialize_depth(input, depth)?))),
            0x73ada76b => Ok(Self::MessageActionStarGiftPurchaseOfferDeclined(Box::new(<crate::generated::types::MessageActionStarGiftPurchaseOfferDeclinedConstructor>::deserialize_depth(input, depth)?))),
            0xb07ed085 => Ok(Self::MessageActionNewCreatorPending(Box::new(<crate::generated::types::MessageActionNewCreatorPendingConstructor>::deserialize_depth(input, depth)?))),
            0xe188503b => Ok(Self::MessageActionChangeCreator(Box::new(<crate::generated::types::MessageActionChangeCreatorConstructor>::deserialize_depth(input, depth)?))),
            0xbf7d6572 => Ok(Self::MessageActionNoForwardsToggle(Box::new(<crate::generated::types::MessageActionNoForwardsToggleConstructor>::deserialize_depth(input, depth)?))),
            0x3e2793ba => Ok(Self::MessageActionNoForwardsRequest(Box::new(<crate::generated::types::MessageActionNoForwardsRequestConstructor>::deserialize_depth(input, depth)?))),
            0x9da1cd6c => Ok(Self::MessageActionPollAppendAnswer(Box::new(<crate::generated::types::MessageActionPollAppendAnswerConstructor>::deserialize_depth(input, depth)?))),
            0x399674dc => Ok(Self::MessageActionPollDeleteAnswer(Box::new(<crate::generated::types::MessageActionPollDeleteAnswerConstructor>::deserialize_depth(input, depth)?))),
            0x16605e3e => Ok(Self::MessageActionManagedBotCreated(Box::new(<crate::generated::types::MessageActionManagedBotCreatedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `MessageEntity` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageEntity {
    /// `messageEntityUnknown`.
    MessageEntityUnknown(Box<crate::generated::types::MessageEntityUnknownConstructor>),
    /// `messageEntityMention`.
    MessageEntityMention(Box<crate::generated::types::MessageEntityMentionConstructor>),
    /// `messageEntityHashtag`.
    MessageEntityHashtag(Box<crate::generated::types::MessageEntityHashtagConstructor>),
    /// `messageEntityBotCommand`.
    MessageEntityBotCommand(Box<crate::generated::types::MessageEntityBotCommandConstructor>),
    /// `messageEntityUrl`.
    MessageEntityUrl(Box<crate::generated::types::MessageEntityUrlConstructor>),
    /// `messageEntityEmail`.
    MessageEntityEmail(Box<crate::generated::types::MessageEntityEmailConstructor>),
    /// `messageEntityBold`.
    MessageEntityBold(Box<crate::generated::types::MessageEntityBoldConstructor>),
    /// `messageEntityItalic`.
    MessageEntityItalic(Box<crate::generated::types::MessageEntityItalicConstructor>),
    /// `messageEntityCode`.
    MessageEntityCode(Box<crate::generated::types::MessageEntityCodeConstructor>),
    /// `messageEntityPre`.
    MessageEntityPre(Box<crate::generated::types::MessageEntityPreConstructor>),
    /// `messageEntityTextUrl`.
    MessageEntityTextUrl(Box<crate::generated::types::MessageEntityTextUrlConstructor>),
    /// `messageEntityMentionName`.
    MessageEntityMentionName(Box<crate::generated::types::MessageEntityMentionNameConstructor>),
    /// `inputMessageEntityMentionName`.
    InputMessageEntityMentionName(Box<crate::generated::types::InputMessageEntityMentionNameConstructor>),
    /// `messageEntityPhone`.
    MessageEntityPhone(Box<crate::generated::types::MessageEntityPhoneConstructor>),
    /// `messageEntityCashtag`.
    MessageEntityCashtag(Box<crate::generated::types::MessageEntityCashtagConstructor>),
    /// `messageEntityUnderline`.
    MessageEntityUnderline(Box<crate::generated::types::MessageEntityUnderlineConstructor>),
    /// `messageEntityStrike`.
    MessageEntityStrike(Box<crate::generated::types::MessageEntityStrikeConstructor>),
    /// `messageEntityBankCard`.
    MessageEntityBankCard(Box<crate::generated::types::MessageEntityBankCardConstructor>),
    /// `messageEntitySpoiler`.
    MessageEntitySpoiler(Box<crate::generated::types::MessageEntitySpoilerConstructor>),
    /// `messageEntityCustomEmoji`.
    MessageEntityCustomEmoji(Box<crate::generated::types::MessageEntityCustomEmojiConstructor>),
    /// `messageEntityBlockquote`.
    MessageEntityBlockquote(Box<crate::generated::types::MessageEntityBlockquoteConstructor>),
    /// `messageEntityFormattedDate`.
    MessageEntityFormattedDate(Box<crate::generated::types::MessageEntityFormattedDateConstructor>),
    /// `messageEntityDiffInsert`.
    MessageEntityDiffInsert(Box<crate::generated::types::MessageEntityDiffInsertConstructor>),
    /// `messageEntityDiffReplace`.
    MessageEntityDiffReplace(Box<crate::generated::types::MessageEntityDiffReplaceConstructor>),
    /// `messageEntityDiffDelete`.
    MessageEntityDiffDelete(Box<crate::generated::types::MessageEntityDiffDeleteConstructor>),
}
impl crate::Serialize for MessageEntity {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageEntityUnknown(v) => v.serialize(out),
            Self::MessageEntityMention(v) => v.serialize(out),
            Self::MessageEntityHashtag(v) => v.serialize(out),
            Self::MessageEntityBotCommand(v) => v.serialize(out),
            Self::MessageEntityUrl(v) => v.serialize(out),
            Self::MessageEntityEmail(v) => v.serialize(out),
            Self::MessageEntityBold(v) => v.serialize(out),
            Self::MessageEntityItalic(v) => v.serialize(out),
            Self::MessageEntityCode(v) => v.serialize(out),
            Self::MessageEntityPre(v) => v.serialize(out),
            Self::MessageEntityTextUrl(v) => v.serialize(out),
            Self::MessageEntityMentionName(v) => v.serialize(out),
            Self::InputMessageEntityMentionName(v) => v.serialize(out),
            Self::MessageEntityPhone(v) => v.serialize(out),
            Self::MessageEntityCashtag(v) => v.serialize(out),
            Self::MessageEntityUnderline(v) => v.serialize(out),
            Self::MessageEntityStrike(v) => v.serialize(out),
            Self::MessageEntityBankCard(v) => v.serialize(out),
            Self::MessageEntitySpoiler(v) => v.serialize(out),
            Self::MessageEntityCustomEmoji(v) => v.serialize(out),
            Self::MessageEntityBlockquote(v) => v.serialize(out),
            Self::MessageEntityFormattedDate(v) => v.serialize(out),
            Self::MessageEntityDiffInsert(v) => v.serialize(out),
            Self::MessageEntityDiffReplace(v) => v.serialize(out),
            Self::MessageEntityDiffDelete(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for MessageEntity {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xbb92ba95 => Ok(Self::MessageEntityUnknown(Box::new(<crate::generated::types::MessageEntityUnknownConstructor>::deserialize_depth(input, depth)?))),
            0xfa04579d => Ok(Self::MessageEntityMention(Box::new(<crate::generated::types::MessageEntityMentionConstructor>::deserialize_depth(input, depth)?))),
            0x6f635b0d => Ok(Self::MessageEntityHashtag(Box::new(<crate::generated::types::MessageEntityHashtagConstructor>::deserialize_depth(input, depth)?))),
            0x6cef8ac7 => Ok(Self::MessageEntityBotCommand(Box::new(<crate::generated::types::MessageEntityBotCommandConstructor>::deserialize_depth(input, depth)?))),
            0x6ed02538 => Ok(Self::MessageEntityUrl(Box::new(<crate::generated::types::MessageEntityUrlConstructor>::deserialize_depth(input, depth)?))),
            0x64e475c2 => Ok(Self::MessageEntityEmail(Box::new(<crate::generated::types::MessageEntityEmailConstructor>::deserialize_depth(input, depth)?))),
            0xbd610bc9 => Ok(Self::MessageEntityBold(Box::new(<crate::generated::types::MessageEntityBoldConstructor>::deserialize_depth(input, depth)?))),
            0x826f8b60 => Ok(Self::MessageEntityItalic(Box::new(<crate::generated::types::MessageEntityItalicConstructor>::deserialize_depth(input, depth)?))),
            0x28a20571 => Ok(Self::MessageEntityCode(Box::new(<crate::generated::types::MessageEntityCodeConstructor>::deserialize_depth(input, depth)?))),
            0x73924be0 => Ok(Self::MessageEntityPre(Box::new(<crate::generated::types::MessageEntityPreConstructor>::deserialize_depth(input, depth)?))),
            0x76a6d327 => Ok(Self::MessageEntityTextUrl(Box::new(<crate::generated::types::MessageEntityTextUrlConstructor>::deserialize_depth(input, depth)?))),
            0xdc7b1140 => Ok(Self::MessageEntityMentionName(Box::new(<crate::generated::types::MessageEntityMentionNameConstructor>::deserialize_depth(input, depth)?))),
            0x208e68c9 => Ok(Self::InputMessageEntityMentionName(Box::new(<crate::generated::types::InputMessageEntityMentionNameConstructor>::deserialize_depth(input, depth)?))),
            0x9b69e34b => Ok(Self::MessageEntityPhone(Box::new(<crate::generated::types::MessageEntityPhoneConstructor>::deserialize_depth(input, depth)?))),
            0x4c4e743f => Ok(Self::MessageEntityCashtag(Box::new(<crate::generated::types::MessageEntityCashtagConstructor>::deserialize_depth(input, depth)?))),
            0x9c4e7e8b => Ok(Self::MessageEntityUnderline(Box::new(<crate::generated::types::MessageEntityUnderlineConstructor>::deserialize_depth(input, depth)?))),
            0xbf0693d4 => Ok(Self::MessageEntityStrike(Box::new(<crate::generated::types::MessageEntityStrikeConstructor>::deserialize_depth(input, depth)?))),
            0x761e6af4 => Ok(Self::MessageEntityBankCard(Box::new(<crate::generated::types::MessageEntityBankCardConstructor>::deserialize_depth(input, depth)?))),
            0x32ca960f => Ok(Self::MessageEntitySpoiler(Box::new(<crate::generated::types::MessageEntitySpoilerConstructor>::deserialize_depth(input, depth)?))),
            0xc8cf05f8 => Ok(Self::MessageEntityCustomEmoji(Box::new(<crate::generated::types::MessageEntityCustomEmojiConstructor>::deserialize_depth(input, depth)?))),
            0xf1ccaaac => Ok(Self::MessageEntityBlockquote(Box::new(<crate::generated::types::MessageEntityBlockquoteConstructor>::deserialize_depth(input, depth)?))),
            0x904ac7c7 => Ok(Self::MessageEntityFormattedDate(Box::new(<crate::generated::types::MessageEntityFormattedDateConstructor>::deserialize_depth(input, depth)?))),
            0x71777116 => Ok(Self::MessageEntityDiffInsert(Box::new(<crate::generated::types::MessageEntityDiffInsertConstructor>::deserialize_depth(input, depth)?))),
            0xc6c1e5a7 => Ok(Self::MessageEntityDiffReplace(Box::new(<crate::generated::types::MessageEntityDiffReplaceConstructor>::deserialize_depth(input, depth)?))),
            0x0652c1c5 => Ok(Self::MessageEntityDiffDelete(Box::new(<crate::generated::types::MessageEntityDiffDeleteConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `MessageExtendedMedia` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageExtendedMedia {
    /// `messageExtendedMediaPreview`.
    MessageExtendedMediaPreview(Box<crate::generated::types::MessageExtendedMediaPreviewConstructor>),
    /// `messageExtendedMedia`.
    MessageExtendedMedia(Box<crate::generated::types::MessageExtendedMediaConstructor>),
}
impl crate::Serialize for MessageExtendedMedia {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageExtendedMediaPreview(v) => v.serialize(out),
            Self::MessageExtendedMedia(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for MessageExtendedMedia {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xad628cc8 => Ok(Self::MessageExtendedMediaPreview(Box::new(<crate::generated::types::MessageExtendedMediaPreviewConstructor>::deserialize_depth(input, depth)?))),
            0xee479c64 => Ok(Self::MessageExtendedMedia(Box::new(<crate::generated::types::MessageExtendedMediaConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `MessageFwdHeader` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageFwdHeader {
    /// `messageFwdHeader`.
    MessageFwdHeader(Box<crate::generated::types::MessageFwdHeaderConstructor>),
}
impl crate::Serialize for MessageFwdHeader {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageFwdHeader(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MessageFwdHeader(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MessageFwdHeader {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4e4df4bb => Ok(Self::MessageFwdHeader(Box::new(<crate::generated::types::MessageFwdHeaderConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MessageFwdHeader(Box::new(<crate::generated::types::MessageFwdHeaderConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `MessageMedia` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageMedia {
    /// `messageMediaEmpty`.
    MessageMediaEmpty(Box<crate::generated::types::MessageMediaEmptyConstructor>),
    /// `messageMediaPhoto`.
    MessageMediaPhoto(Box<crate::generated::types::MessageMediaPhotoConstructor>),
    /// `messageMediaGeo`.
    MessageMediaGeo(Box<crate::generated::types::MessageMediaGeoConstructor>),
    /// `messageMediaContact`.
    MessageMediaContact(Box<crate::generated::types::MessageMediaContactConstructor>),
    /// `messageMediaUnsupported`.
    MessageMediaUnsupported(Box<crate::generated::types::MessageMediaUnsupportedConstructor>),
    /// `messageMediaDocument`.
    MessageMediaDocument(Box<crate::generated::types::MessageMediaDocumentConstructor>),
    /// `messageMediaWebPage`.
    MessageMediaWebPage(Box<crate::generated::types::MessageMediaWebPageConstructor>),
    /// `messageMediaVenue`.
    MessageMediaVenue(Box<crate::generated::types::MessageMediaVenueConstructor>),
    /// `messageMediaGame`.
    MessageMediaGame(Box<crate::generated::types::MessageMediaGameConstructor>),
    /// `messageMediaInvoice`.
    MessageMediaInvoice(Box<crate::generated::types::MessageMediaInvoiceConstructor>),
    /// `messageMediaGeoLive`.
    MessageMediaGeoLive(Box<crate::generated::types::MessageMediaGeoLiveConstructor>),
    /// `messageMediaPoll`.
    MessageMediaPoll(Box<crate::generated::types::MessageMediaPollConstructor>),
    /// `messageMediaDice`.
    MessageMediaDice(Box<crate::generated::types::MessageMediaDiceConstructor>),
    /// `messageMediaStory`.
    MessageMediaStory(Box<crate::generated::types::MessageMediaStoryConstructor>),
    /// `messageMediaGiveaway`.
    MessageMediaGiveaway(Box<crate::generated::types::MessageMediaGiveawayConstructor>),
    /// `messageMediaGiveawayResults`.
    MessageMediaGiveawayResults(Box<crate::generated::types::MessageMediaGiveawayResultsConstructor>),
    /// `messageMediaPaidMedia`.
    MessageMediaPaidMedia(Box<crate::generated::types::MessageMediaPaidMediaConstructor>),
    /// `messageMediaToDo`.
    MessageMediaToDo(Box<crate::generated::types::MessageMediaToDoConstructor>),
    /// `messageMediaVideoStream`.
    MessageMediaVideoStream(Box<crate::generated::types::MessageMediaVideoStreamConstructor>),
}
impl crate::Serialize for MessageMedia {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageMediaEmpty(v) => v.serialize(out),
            Self::MessageMediaPhoto(v) => v.serialize(out),
            Self::MessageMediaGeo(v) => v.serialize(out),
            Self::MessageMediaContact(v) => v.serialize(out),
            Self::MessageMediaUnsupported(v) => v.serialize(out),
            Self::MessageMediaDocument(v) => v.serialize(out),
            Self::MessageMediaWebPage(v) => v.serialize(out),
            Self::MessageMediaVenue(v) => v.serialize(out),
            Self::MessageMediaGame(v) => v.serialize(out),
            Self::MessageMediaInvoice(v) => v.serialize(out),
            Self::MessageMediaGeoLive(v) => v.serialize(out),
            Self::MessageMediaPoll(v) => v.serialize(out),
            Self::MessageMediaDice(v) => v.serialize(out),
            Self::MessageMediaStory(v) => v.serialize(out),
            Self::MessageMediaGiveaway(v) => v.serialize(out),
            Self::MessageMediaGiveawayResults(v) => v.serialize(out),
            Self::MessageMediaPaidMedia(v) => v.serialize(out),
            Self::MessageMediaToDo(v) => v.serialize(out),
            Self::MessageMediaVideoStream(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for MessageMedia {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3ded6320 => Ok(Self::MessageMediaEmpty(Box::new(<crate::generated::types::MessageMediaEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xe216eb63 => Ok(Self::MessageMediaPhoto(Box::new(<crate::generated::types::MessageMediaPhotoConstructor>::deserialize_depth(input, depth)?))),
            0x56e0d474 => Ok(Self::MessageMediaGeo(Box::new(<crate::generated::types::MessageMediaGeoConstructor>::deserialize_depth(input, depth)?))),
            0x70322949 => Ok(Self::MessageMediaContact(Box::new(<crate::generated::types::MessageMediaContactConstructor>::deserialize_depth(input, depth)?))),
            0x9f84f49e => Ok(Self::MessageMediaUnsupported(Box::new(<crate::generated::types::MessageMediaUnsupportedConstructor>::deserialize_depth(input, depth)?))),
            0x52d8ccd9 => Ok(Self::MessageMediaDocument(Box::new(<crate::generated::types::MessageMediaDocumentConstructor>::deserialize_depth(input, depth)?))),
            0xddf10c3b => Ok(Self::MessageMediaWebPage(Box::new(<crate::generated::types::MessageMediaWebPageConstructor>::deserialize_depth(input, depth)?))),
            0x2ec0533f => Ok(Self::MessageMediaVenue(Box::new(<crate::generated::types::MessageMediaVenueConstructor>::deserialize_depth(input, depth)?))),
            0xfdb19008 => Ok(Self::MessageMediaGame(Box::new(<crate::generated::types::MessageMediaGameConstructor>::deserialize_depth(input, depth)?))),
            0xf6a548d3 => Ok(Self::MessageMediaInvoice(Box::new(<crate::generated::types::MessageMediaInvoiceConstructor>::deserialize_depth(input, depth)?))),
            0xb940c666 => Ok(Self::MessageMediaGeoLive(Box::new(<crate::generated::types::MessageMediaGeoLiveConstructor>::deserialize_depth(input, depth)?))),
            0x773f4e66 => Ok(Self::MessageMediaPoll(Box::new(<crate::generated::types::MessageMediaPollConstructor>::deserialize_depth(input, depth)?))),
            0x08cbec07 => Ok(Self::MessageMediaDice(Box::new(<crate::generated::types::MessageMediaDiceConstructor>::deserialize_depth(input, depth)?))),
            0x68cb6283 => Ok(Self::MessageMediaStory(Box::new(<crate::generated::types::MessageMediaStoryConstructor>::deserialize_depth(input, depth)?))),
            0xaa073beb => Ok(Self::MessageMediaGiveaway(Box::new(<crate::generated::types::MessageMediaGiveawayConstructor>::deserialize_depth(input, depth)?))),
            0xceaa3ea1 => Ok(Self::MessageMediaGiveawayResults(Box::new(<crate::generated::types::MessageMediaGiveawayResultsConstructor>::deserialize_depth(input, depth)?))),
            0xa8852491 => Ok(Self::MessageMediaPaidMedia(Box::new(<crate::generated::types::MessageMediaPaidMediaConstructor>::deserialize_depth(input, depth)?))),
            0x8a53b014 => Ok(Self::MessageMediaToDo(Box::new(<crate::generated::types::MessageMediaToDoConstructor>::deserialize_depth(input, depth)?))),
            0xca5cab89 => Ok(Self::MessageMediaVideoStream(Box::new(<crate::generated::types::MessageMediaVideoStreamConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `MessagePeerReaction` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessagePeerReaction {
    /// `messagePeerReaction`.
    MessagePeerReaction(Box<crate::generated::types::MessagePeerReactionConstructor>),
}
impl crate::Serialize for MessagePeerReaction {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessagePeerReaction(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MessagePeerReaction(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MessagePeerReaction {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x8c79b63c => Ok(Self::MessagePeerReaction(Box::new(<crate::generated::types::MessagePeerReactionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MessagePeerReaction(Box::new(<crate::generated::types::MessagePeerReactionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `MessagePeerVote` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessagePeerVote {
    /// `messagePeerVote`.
    MessagePeerVote(Box<crate::generated::types::MessagePeerVoteConstructor>),
    /// `messagePeerVoteInputOption`.
    MessagePeerVoteInputOption(Box<crate::generated::types::MessagePeerVoteInputOptionConstructor>),
    /// `messagePeerVoteMultiple`.
    MessagePeerVoteMultiple(Box<crate::generated::types::MessagePeerVoteMultipleConstructor>),
}
impl crate::Serialize for MessagePeerVote {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessagePeerVote(v) => v.serialize(out),
            Self::MessagePeerVoteInputOption(v) => v.serialize(out),
            Self::MessagePeerVoteMultiple(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for MessagePeerVote {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb6cc2d5c => Ok(Self::MessagePeerVote(Box::new(<crate::generated::types::MessagePeerVoteConstructor>::deserialize_depth(input, depth)?))),
            0x74cda504 => Ok(Self::MessagePeerVoteInputOption(Box::new(<crate::generated::types::MessagePeerVoteInputOptionConstructor>::deserialize_depth(input, depth)?))),
            0x4628f6e6 => Ok(Self::MessagePeerVoteMultiple(Box::new(<crate::generated::types::MessagePeerVoteMultipleConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `MessageRange` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageRange {
    /// `messageRange`.
    MessageRange(Box<crate::generated::types::MessageRangeConstructor>),
}
impl crate::Serialize for MessageRange {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageRange(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MessageRange(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MessageRange {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x0ae30253 => Ok(Self::MessageRange(Box::new(<crate::generated::types::MessageRangeConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MessageRange(Box::new(<crate::generated::types::MessageRangeConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `MessageReactions` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageReactions {
    /// `messageReactions`.
    MessageReactions(Box<crate::generated::types::MessageReactionsConstructor>),
}
impl crate::Serialize for MessageReactions {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageReactions(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MessageReactions(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MessageReactions {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x0a339f0b => Ok(Self::MessageReactions(Box::new(<crate::generated::types::MessageReactionsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MessageReactions(Box::new(<crate::generated::types::MessageReactionsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `MessageReactor` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageReactor {
    /// `messageReactor`.
    MessageReactor(Box<crate::generated::types::MessageReactorConstructor>),
}
impl crate::Serialize for MessageReactor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageReactor(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MessageReactor(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MessageReactor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4ba3a95a => Ok(Self::MessageReactor(Box::new(<crate::generated::types::MessageReactorConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MessageReactor(Box::new(<crate::generated::types::MessageReactorConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `MessageReplies` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageReplies {
    /// `messageReplies`.
    MessageReplies(Box<crate::generated::types::MessageRepliesConstructor>),
}
impl crate::Serialize for MessageReplies {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageReplies(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MessageReplies(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MessageReplies {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x83d60fc2 => Ok(Self::MessageReplies(Box::new(<crate::generated::types::MessageRepliesConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MessageReplies(Box::new(<crate::generated::types::MessageRepliesConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `MessageReplyHeader` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageReplyHeader {
    /// `messageReplyHeader`.
    MessageReplyHeader(Box<crate::generated::types::MessageReplyHeaderConstructor>),
    /// `messageReplyStoryHeader`.
    MessageReplyStoryHeader(Box<crate::generated::types::MessageReplyStoryHeaderConstructor>),
}
impl crate::Serialize for MessageReplyHeader {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageReplyHeader(v) => v.serialize(out),
            Self::MessageReplyStoryHeader(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for MessageReplyHeader {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1b97dd66 => Ok(Self::MessageReplyHeader(Box::new(<crate::generated::types::MessageReplyHeaderConstructor>::deserialize_depth(input, depth)?))),
            0x0e5af939 => Ok(Self::MessageReplyStoryHeader(Box::new(<crate::generated::types::MessageReplyStoryHeaderConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `MessageReportOption` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageReportOption {
    /// `messageReportOption`.
    MessageReportOption(Box<crate::generated::types::MessageReportOptionConstructor>),
}
impl crate::Serialize for MessageReportOption {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageReportOption(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MessageReportOption(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MessageReportOption {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x7903e3d9 => Ok(Self::MessageReportOption(Box::new(<crate::generated::types::MessageReportOptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MessageReportOption(Box::new(<crate::generated::types::MessageReportOptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `MessageViews` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageViews {
    /// `messageViews`.
    MessageViews(Box<crate::generated::types::MessageViewsConstructor>),
}
impl crate::Serialize for MessageViews {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MessageViews(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MessageViews(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MessageViews {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x455b853d => Ok(Self::MessageViews(Box::new(<crate::generated::types::MessageViewsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MessageViews(Box::new(<crate::generated::types::MessageViewsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `MessagesFilter` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MessagesFilter {
    /// `inputMessagesFilterEmpty`.
    InputMessagesFilterEmpty(Box<crate::generated::types::InputMessagesFilterEmptyConstructor>),
    /// `inputMessagesFilterPhotos`.
    InputMessagesFilterPhotos(Box<crate::generated::types::InputMessagesFilterPhotosConstructor>),
    /// `inputMessagesFilterVideo`.
    InputMessagesFilterVideo(Box<crate::generated::types::InputMessagesFilterVideoConstructor>),
    /// `inputMessagesFilterPhotoVideo`.
    InputMessagesFilterPhotoVideo(Box<crate::generated::types::InputMessagesFilterPhotoVideoConstructor>),
    /// `inputMessagesFilterDocument`.
    InputMessagesFilterDocument(Box<crate::generated::types::InputMessagesFilterDocumentConstructor>),
    /// `inputMessagesFilterUrl`.
    InputMessagesFilterUrl(Box<crate::generated::types::InputMessagesFilterUrlConstructor>),
    /// `inputMessagesFilterGif`.
    InputMessagesFilterGif(Box<crate::generated::types::InputMessagesFilterGifConstructor>),
    /// `inputMessagesFilterVoice`.
    InputMessagesFilterVoice(Box<crate::generated::types::InputMessagesFilterVoiceConstructor>),
    /// `inputMessagesFilterMusic`.
    InputMessagesFilterMusic(Box<crate::generated::types::InputMessagesFilterMusicConstructor>),
    /// `inputMessagesFilterChatPhotos`.
    InputMessagesFilterChatPhotos(Box<crate::generated::types::InputMessagesFilterChatPhotosConstructor>),
    /// `inputMessagesFilterPhoneCalls`.
    InputMessagesFilterPhoneCalls(Box<crate::generated::types::InputMessagesFilterPhoneCallsConstructor>),
    /// `inputMessagesFilterRoundVoice`.
    InputMessagesFilterRoundVoice(Box<crate::generated::types::InputMessagesFilterRoundVoiceConstructor>),
    /// `inputMessagesFilterRoundVideo`.
    InputMessagesFilterRoundVideo(Box<crate::generated::types::InputMessagesFilterRoundVideoConstructor>),
    /// `inputMessagesFilterMyMentions`.
    InputMessagesFilterMyMentions(Box<crate::generated::types::InputMessagesFilterMyMentionsConstructor>),
    /// `inputMessagesFilterGeo`.
    InputMessagesFilterGeo(Box<crate::generated::types::InputMessagesFilterGeoConstructor>),
    /// `inputMessagesFilterContacts`.
    InputMessagesFilterContacts(Box<crate::generated::types::InputMessagesFilterContactsConstructor>),
    /// `inputMessagesFilterPinned`.
    InputMessagesFilterPinned(Box<crate::generated::types::InputMessagesFilterPinnedConstructor>),
    /// `inputMessagesFilterPoll`.
    InputMessagesFilterPoll(Box<crate::generated::types::InputMessagesFilterPollConstructor>),
}
impl crate::Serialize for MessagesFilter {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputMessagesFilterEmpty(v) => v.serialize(out),
            Self::InputMessagesFilterPhotos(v) => v.serialize(out),
            Self::InputMessagesFilterVideo(v) => v.serialize(out),
            Self::InputMessagesFilterPhotoVideo(v) => v.serialize(out),
            Self::InputMessagesFilterDocument(v) => v.serialize(out),
            Self::InputMessagesFilterUrl(v) => v.serialize(out),
            Self::InputMessagesFilterGif(v) => v.serialize(out),
            Self::InputMessagesFilterVoice(v) => v.serialize(out),
            Self::InputMessagesFilterMusic(v) => v.serialize(out),
            Self::InputMessagesFilterChatPhotos(v) => v.serialize(out),
            Self::InputMessagesFilterPhoneCalls(v) => v.serialize(out),
            Self::InputMessagesFilterRoundVoice(v) => v.serialize(out),
            Self::InputMessagesFilterRoundVideo(v) => v.serialize(out),
            Self::InputMessagesFilterMyMentions(v) => v.serialize(out),
            Self::InputMessagesFilterGeo(v) => v.serialize(out),
            Self::InputMessagesFilterContacts(v) => v.serialize(out),
            Self::InputMessagesFilterPinned(v) => v.serialize(out),
            Self::InputMessagesFilterPoll(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for MessagesFilter {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x57e2f66c => Ok(Self::InputMessagesFilterEmpty(Box::new(<crate::generated::types::InputMessagesFilterEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x9609a51c => Ok(Self::InputMessagesFilterPhotos(Box::new(<crate::generated::types::InputMessagesFilterPhotosConstructor>::deserialize_depth(input, depth)?))),
            0x9fc00e65 => Ok(Self::InputMessagesFilterVideo(Box::new(<crate::generated::types::InputMessagesFilterVideoConstructor>::deserialize_depth(input, depth)?))),
            0x56e9f0e4 => Ok(Self::InputMessagesFilterPhotoVideo(Box::new(<crate::generated::types::InputMessagesFilterPhotoVideoConstructor>::deserialize_depth(input, depth)?))),
            0x9eddf188 => Ok(Self::InputMessagesFilterDocument(Box::new(<crate::generated::types::InputMessagesFilterDocumentConstructor>::deserialize_depth(input, depth)?))),
            0x7ef0dd87 => Ok(Self::InputMessagesFilterUrl(Box::new(<crate::generated::types::InputMessagesFilterUrlConstructor>::deserialize_depth(input, depth)?))),
            0xffc86587 => Ok(Self::InputMessagesFilterGif(Box::new(<crate::generated::types::InputMessagesFilterGifConstructor>::deserialize_depth(input, depth)?))),
            0x50f5c392 => Ok(Self::InputMessagesFilterVoice(Box::new(<crate::generated::types::InputMessagesFilterVoiceConstructor>::deserialize_depth(input, depth)?))),
            0x3751b49e => Ok(Self::InputMessagesFilterMusic(Box::new(<crate::generated::types::InputMessagesFilterMusicConstructor>::deserialize_depth(input, depth)?))),
            0x3a20ecb8 => Ok(Self::InputMessagesFilterChatPhotos(Box::new(<crate::generated::types::InputMessagesFilterChatPhotosConstructor>::deserialize_depth(input, depth)?))),
            0x80c99768 => Ok(Self::InputMessagesFilterPhoneCalls(Box::new(<crate::generated::types::InputMessagesFilterPhoneCallsConstructor>::deserialize_depth(input, depth)?))),
            0x7a7c17a4 => Ok(Self::InputMessagesFilterRoundVoice(Box::new(<crate::generated::types::InputMessagesFilterRoundVoiceConstructor>::deserialize_depth(input, depth)?))),
            0xb549da53 => Ok(Self::InputMessagesFilterRoundVideo(Box::new(<crate::generated::types::InputMessagesFilterRoundVideoConstructor>::deserialize_depth(input, depth)?))),
            0xc1f8e69a => Ok(Self::InputMessagesFilterMyMentions(Box::new(<crate::generated::types::InputMessagesFilterMyMentionsConstructor>::deserialize_depth(input, depth)?))),
            0xe7026d0d => Ok(Self::InputMessagesFilterGeo(Box::new(<crate::generated::types::InputMessagesFilterGeoConstructor>::deserialize_depth(input, depth)?))),
            0xe062db83 => Ok(Self::InputMessagesFilterContacts(Box::new(<crate::generated::types::InputMessagesFilterContactsConstructor>::deserialize_depth(input, depth)?))),
            0x1bb00451 => Ok(Self::InputMessagesFilterPinned(Box::new(<crate::generated::types::InputMessagesFilterPinnedConstructor>::deserialize_depth(input, depth)?))),
            0xfa2bc90a => Ok(Self::InputMessagesFilterPoll(Box::new(<crate::generated::types::InputMessagesFilterPollConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `MissingInvitee` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MissingInvitee {
    /// `missingInvitee`.
    MissingInvitee(Box<crate::generated::types::MissingInviteeConstructor>),
}
impl crate::Serialize for MissingInvitee {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MissingInvitee(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MissingInvitee(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MissingInvitee {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x628c9224 => Ok(Self::MissingInvitee(Box::new(<crate::generated::types::MissingInviteeConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MissingInvitee(Box::new(<crate::generated::types::MissingInviteeConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `MyBoost` type.
#[derive(Debug, Clone, PartialEq)]
pub enum MyBoost {
    /// `myBoost`.
    MyBoost(Box<crate::generated::types::MyBoostConstructor>),
}
impl crate::Serialize for MyBoost {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::MyBoost(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::MyBoost(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for MyBoost {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc448415c => Ok(Self::MyBoost(Box::new(<crate::generated::types::MyBoostConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::MyBoost(Box::new(<crate::generated::types::MyBoostConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `NearestDc` type.
#[derive(Debug, Clone, PartialEq)]
pub enum NearestDc {
    /// `nearestDc`.
    NearestDc(Box<crate::generated::types::NearestDcConstructor>),
}
impl crate::Serialize for NearestDc {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::NearestDc(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::NearestDc(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for NearestDc {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x8e1a1775 => Ok(Self::NearestDc(Box::new(<crate::generated::types::NearestDcConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::NearestDc(Box::new(<crate::generated::types::NearestDcConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `NotificationSound` type.
#[derive(Debug, Clone, PartialEq)]
pub enum NotificationSound {
    /// `notificationSoundDefault`.
    NotificationSoundDefault(Box<crate::generated::types::NotificationSoundDefaultConstructor>),
    /// `notificationSoundNone`.
    NotificationSoundNone(Box<crate::generated::types::NotificationSoundNoneConstructor>),
    /// `notificationSoundLocal`.
    NotificationSoundLocal(Box<crate::generated::types::NotificationSoundLocalConstructor>),
    /// `notificationSoundRingtone`.
    NotificationSoundRingtone(Box<crate::generated::types::NotificationSoundRingtoneConstructor>),
}
impl crate::Serialize for NotificationSound {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::NotificationSoundDefault(v) => v.serialize(out),
            Self::NotificationSoundNone(v) => v.serialize(out),
            Self::NotificationSoundLocal(v) => v.serialize(out),
            Self::NotificationSoundRingtone(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for NotificationSound {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x97e8bebe => Ok(Self::NotificationSoundDefault(Box::new(<crate::generated::types::NotificationSoundDefaultConstructor>::deserialize_depth(input, depth)?))),
            0x6f0c34df => Ok(Self::NotificationSoundNone(Box::new(<crate::generated::types::NotificationSoundNoneConstructor>::deserialize_depth(input, depth)?))),
            0x830b9ae4 => Ok(Self::NotificationSoundLocal(Box::new(<crate::generated::types::NotificationSoundLocalConstructor>::deserialize_depth(input, depth)?))),
            0xff6c8049 => Ok(Self::NotificationSoundRingtone(Box::new(<crate::generated::types::NotificationSoundRingtoneConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `NotifyPeer` type.
#[derive(Debug, Clone, PartialEq)]
pub enum NotifyPeer {
    /// `notifyPeer`.
    NotifyPeer(Box<crate::generated::types::NotifyPeerConstructor>),
    /// `notifyUsers`.
    NotifyUsers(Box<crate::generated::types::NotifyUsersConstructor>),
    /// `notifyChats`.
    NotifyChats(Box<crate::generated::types::NotifyChatsConstructor>),
    /// `notifyBroadcasts`.
    NotifyBroadcasts(Box<crate::generated::types::NotifyBroadcastsConstructor>),
    /// `notifyForumTopic`.
    NotifyForumTopic(Box<crate::generated::types::NotifyForumTopicConstructor>),
}
impl crate::Serialize for NotifyPeer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::NotifyPeer(v) => v.serialize(out),
            Self::NotifyUsers(v) => v.serialize(out),
            Self::NotifyChats(v) => v.serialize(out),
            Self::NotifyBroadcasts(v) => v.serialize(out),
            Self::NotifyForumTopic(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for NotifyPeer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x9fd40bd8 => Ok(Self::NotifyPeer(Box::new(<crate::generated::types::NotifyPeerConstructor>::deserialize_depth(input, depth)?))),
            0xb4c83b4c => Ok(Self::NotifyUsers(Box::new(<crate::generated::types::NotifyUsersConstructor>::deserialize_depth(input, depth)?))),
            0xc007cec3 => Ok(Self::NotifyChats(Box::new(<crate::generated::types::NotifyChatsConstructor>::deserialize_depth(input, depth)?))),
            0xd612e8ef => Ok(Self::NotifyBroadcasts(Box::new(<crate::generated::types::NotifyBroadcastsConstructor>::deserialize_depth(input, depth)?))),
            0x226e6308 => Ok(Self::NotifyForumTopic(Box::new(<crate::generated::types::NotifyForumTopicConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `Null` type.
#[derive(Debug, Clone, PartialEq)]
pub enum Null {
    /// `null`.
    Null(Box<crate::generated::types::NullConstructor>),
}
impl crate::Serialize for Null {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Null(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Null(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Null {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x56730bcc => Ok(Self::Null(Box::new(<crate::generated::types::NullConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Null(Box::new(<crate::generated::types::NullConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `OutboxReadDate` type.
#[derive(Debug, Clone, PartialEq)]
pub enum OutboxReadDate {
    /// `outboxReadDate`.
    OutboxReadDate(Box<crate::generated::types::OutboxReadDateConstructor>),
}
impl crate::Serialize for OutboxReadDate {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::OutboxReadDate(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::OutboxReadDate(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for OutboxReadDate {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3bb842ac => Ok(Self::OutboxReadDate(Box::new(<crate::generated::types::OutboxReadDateConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::OutboxReadDate(Box::new(<crate::generated::types::OutboxReadDateConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Page` type.
#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    /// `page`.
    Page(Box<crate::generated::types::PageConstructor>),
}
impl crate::Serialize for Page {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Page(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Page(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Page {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x98657f0d => Ok(Self::Page(Box::new(<crate::generated::types::PageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Page(Box::new(<crate::generated::types::PageConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PageBlock` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PageBlock {
    /// `pageBlockUnsupported`.
    PageBlockUnsupported(Box<crate::generated::types::PageBlockUnsupportedConstructor>),
    /// `pageBlockTitle`.
    PageBlockTitle(Box<crate::generated::types::PageBlockTitleConstructor>),
    /// `pageBlockSubtitle`.
    PageBlockSubtitle(Box<crate::generated::types::PageBlockSubtitleConstructor>),
    /// `pageBlockAuthorDate`.
    PageBlockAuthorDate(Box<crate::generated::types::PageBlockAuthorDateConstructor>),
    /// `pageBlockHeader`.
    PageBlockHeader(Box<crate::generated::types::PageBlockHeaderConstructor>),
    /// `pageBlockSubheader`.
    PageBlockSubheader(Box<crate::generated::types::PageBlockSubheaderConstructor>),
    /// `pageBlockParagraph`.
    PageBlockParagraph(Box<crate::generated::types::PageBlockParagraphConstructor>),
    /// `pageBlockPreformatted`.
    PageBlockPreformatted(Box<crate::generated::types::PageBlockPreformattedConstructor>),
    /// `pageBlockFooter`.
    PageBlockFooter(Box<crate::generated::types::PageBlockFooterConstructor>),
    /// `pageBlockDivider`.
    PageBlockDivider(Box<crate::generated::types::PageBlockDividerConstructor>),
    /// `pageBlockAnchor`.
    PageBlockAnchor(Box<crate::generated::types::PageBlockAnchorConstructor>),
    /// `pageBlockList`.
    PageBlockList(Box<crate::generated::types::PageBlockListConstructor>),
    /// `pageBlockBlockquote`.
    PageBlockBlockquote(Box<crate::generated::types::PageBlockBlockquoteConstructor>),
    /// `pageBlockPullquote`.
    PageBlockPullquote(Box<crate::generated::types::PageBlockPullquoteConstructor>),
    /// `pageBlockPhoto`.
    PageBlockPhoto(Box<crate::generated::types::PageBlockPhotoConstructor>),
    /// `pageBlockVideo`.
    PageBlockVideo(Box<crate::generated::types::PageBlockVideoConstructor>),
    /// `pageBlockCover`.
    PageBlockCover(Box<crate::generated::types::PageBlockCoverConstructor>),
    /// `pageBlockEmbed`.
    PageBlockEmbed(Box<crate::generated::types::PageBlockEmbedConstructor>),
    /// `pageBlockEmbedPost`.
    PageBlockEmbedPost(Box<crate::generated::types::PageBlockEmbedPostConstructor>),
    /// `pageBlockCollage`.
    PageBlockCollage(Box<crate::generated::types::PageBlockCollageConstructor>),
    /// `pageBlockSlideshow`.
    PageBlockSlideshow(Box<crate::generated::types::PageBlockSlideshowConstructor>),
    /// `pageBlockChannel`.
    PageBlockChannel(Box<crate::generated::types::PageBlockChannelConstructor>),
    /// `pageBlockAudio`.
    PageBlockAudio(Box<crate::generated::types::PageBlockAudioConstructor>),
    /// `pageBlockKicker`.
    PageBlockKicker(Box<crate::generated::types::PageBlockKickerConstructor>),
    /// `pageBlockTable`.
    PageBlockTable(Box<crate::generated::types::PageBlockTableConstructor>),
    /// `pageBlockOrderedList`.
    PageBlockOrderedList(Box<crate::generated::types::PageBlockOrderedListConstructor>),
    /// `pageBlockDetails`.
    PageBlockDetails(Box<crate::generated::types::PageBlockDetailsConstructor>),
    /// `pageBlockRelatedArticles`.
    PageBlockRelatedArticles(Box<crate::generated::types::PageBlockRelatedArticlesConstructor>),
    /// `pageBlockMap`.
    PageBlockMap(Box<crate::generated::types::PageBlockMapConstructor>),
}
impl crate::Serialize for PageBlock {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PageBlockUnsupported(v) => v.serialize(out),
            Self::PageBlockTitle(v) => v.serialize(out),
            Self::PageBlockSubtitle(v) => v.serialize(out),
            Self::PageBlockAuthorDate(v) => v.serialize(out),
            Self::PageBlockHeader(v) => v.serialize(out),
            Self::PageBlockSubheader(v) => v.serialize(out),
            Self::PageBlockParagraph(v) => v.serialize(out),
            Self::PageBlockPreformatted(v) => v.serialize(out),
            Self::PageBlockFooter(v) => v.serialize(out),
            Self::PageBlockDivider(v) => v.serialize(out),
            Self::PageBlockAnchor(v) => v.serialize(out),
            Self::PageBlockList(v) => v.serialize(out),
            Self::PageBlockBlockquote(v) => v.serialize(out),
            Self::PageBlockPullquote(v) => v.serialize(out),
            Self::PageBlockPhoto(v) => v.serialize(out),
            Self::PageBlockVideo(v) => v.serialize(out),
            Self::PageBlockCover(v) => v.serialize(out),
            Self::PageBlockEmbed(v) => v.serialize(out),
            Self::PageBlockEmbedPost(v) => v.serialize(out),
            Self::PageBlockCollage(v) => v.serialize(out),
            Self::PageBlockSlideshow(v) => v.serialize(out),
            Self::PageBlockChannel(v) => v.serialize(out),
            Self::PageBlockAudio(v) => v.serialize(out),
            Self::PageBlockKicker(v) => v.serialize(out),
            Self::PageBlockTable(v) => v.serialize(out),
            Self::PageBlockOrderedList(v) => v.serialize(out),
            Self::PageBlockDetails(v) => v.serialize(out),
            Self::PageBlockRelatedArticles(v) => v.serialize(out),
            Self::PageBlockMap(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PageBlock {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x13567e8a => Ok(Self::PageBlockUnsupported(Box::new(<crate::generated::types::PageBlockUnsupportedConstructor>::deserialize_depth(input, depth)?))),
            0x70abc3fd => Ok(Self::PageBlockTitle(Box::new(<crate::generated::types::PageBlockTitleConstructor>::deserialize_depth(input, depth)?))),
            0x8ffa9a1f => Ok(Self::PageBlockSubtitle(Box::new(<crate::generated::types::PageBlockSubtitleConstructor>::deserialize_depth(input, depth)?))),
            0xbaafe5e0 => Ok(Self::PageBlockAuthorDate(Box::new(<crate::generated::types::PageBlockAuthorDateConstructor>::deserialize_depth(input, depth)?))),
            0xbfd064ec => Ok(Self::PageBlockHeader(Box::new(<crate::generated::types::PageBlockHeaderConstructor>::deserialize_depth(input, depth)?))),
            0xf12bb6e1 => Ok(Self::PageBlockSubheader(Box::new(<crate::generated::types::PageBlockSubheaderConstructor>::deserialize_depth(input, depth)?))),
            0x467a0766 => Ok(Self::PageBlockParagraph(Box::new(<crate::generated::types::PageBlockParagraphConstructor>::deserialize_depth(input, depth)?))),
            0xc070d93e => Ok(Self::PageBlockPreformatted(Box::new(<crate::generated::types::PageBlockPreformattedConstructor>::deserialize_depth(input, depth)?))),
            0x48870999 => Ok(Self::PageBlockFooter(Box::new(<crate::generated::types::PageBlockFooterConstructor>::deserialize_depth(input, depth)?))),
            0xdb20b188 => Ok(Self::PageBlockDivider(Box::new(<crate::generated::types::PageBlockDividerConstructor>::deserialize_depth(input, depth)?))),
            0xce0d37b0 => Ok(Self::PageBlockAnchor(Box::new(<crate::generated::types::PageBlockAnchorConstructor>::deserialize_depth(input, depth)?))),
            0xe4e88011 => Ok(Self::PageBlockList(Box::new(<crate::generated::types::PageBlockListConstructor>::deserialize_depth(input, depth)?))),
            0x263d7c26 => Ok(Self::PageBlockBlockquote(Box::new(<crate::generated::types::PageBlockBlockquoteConstructor>::deserialize_depth(input, depth)?))),
            0x4f4456d3 => Ok(Self::PageBlockPullquote(Box::new(<crate::generated::types::PageBlockPullquoteConstructor>::deserialize_depth(input, depth)?))),
            0x1759c560 => Ok(Self::PageBlockPhoto(Box::new(<crate::generated::types::PageBlockPhotoConstructor>::deserialize_depth(input, depth)?))),
            0x7c8fe7b6 => Ok(Self::PageBlockVideo(Box::new(<crate::generated::types::PageBlockVideoConstructor>::deserialize_depth(input, depth)?))),
            0x39f23300 => Ok(Self::PageBlockCover(Box::new(<crate::generated::types::PageBlockCoverConstructor>::deserialize_depth(input, depth)?))),
            0xa8718dc5 => Ok(Self::PageBlockEmbed(Box::new(<crate::generated::types::PageBlockEmbedConstructor>::deserialize_depth(input, depth)?))),
            0xf259a80b => Ok(Self::PageBlockEmbedPost(Box::new(<crate::generated::types::PageBlockEmbedPostConstructor>::deserialize_depth(input, depth)?))),
            0x65a0fa4d => Ok(Self::PageBlockCollage(Box::new(<crate::generated::types::PageBlockCollageConstructor>::deserialize_depth(input, depth)?))),
            0x031f9590 => Ok(Self::PageBlockSlideshow(Box::new(<crate::generated::types::PageBlockSlideshowConstructor>::deserialize_depth(input, depth)?))),
            0xef1751b5 => Ok(Self::PageBlockChannel(Box::new(<crate::generated::types::PageBlockChannelConstructor>::deserialize_depth(input, depth)?))),
            0x804361ea => Ok(Self::PageBlockAudio(Box::new(<crate::generated::types::PageBlockAudioConstructor>::deserialize_depth(input, depth)?))),
            0x1e148390 => Ok(Self::PageBlockKicker(Box::new(<crate::generated::types::PageBlockKickerConstructor>::deserialize_depth(input, depth)?))),
            0xbf4dea82 => Ok(Self::PageBlockTable(Box::new(<crate::generated::types::PageBlockTableConstructor>::deserialize_depth(input, depth)?))),
            0x9a8ae1e1 => Ok(Self::PageBlockOrderedList(Box::new(<crate::generated::types::PageBlockOrderedListConstructor>::deserialize_depth(input, depth)?))),
            0x76768bed => Ok(Self::PageBlockDetails(Box::new(<crate::generated::types::PageBlockDetailsConstructor>::deserialize_depth(input, depth)?))),
            0x16115a96 => Ok(Self::PageBlockRelatedArticles(Box::new(<crate::generated::types::PageBlockRelatedArticlesConstructor>::deserialize_depth(input, depth)?))),
            0xa44f3ef6 => Ok(Self::PageBlockMap(Box::new(<crate::generated::types::PageBlockMapConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PageCaption` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PageCaption {
    /// `pageCaption`.
    PageCaption(Box<crate::generated::types::PageCaptionConstructor>),
}
impl crate::Serialize for PageCaption {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PageCaption(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PageCaption(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PageCaption {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x6f747657 => Ok(Self::PageCaption(Box::new(<crate::generated::types::PageCaptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PageCaption(Box::new(<crate::generated::types::PageCaptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PageListItem` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PageListItem {
    /// `pageListItemText`.
    PageListItemText(Box<crate::generated::types::PageListItemTextConstructor>),
    /// `pageListItemBlocks`.
    PageListItemBlocks(Box<crate::generated::types::PageListItemBlocksConstructor>),
}
impl crate::Serialize for PageListItem {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PageListItemText(v) => v.serialize(out),
            Self::PageListItemBlocks(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PageListItem {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb92fb6cd => Ok(Self::PageListItemText(Box::new(<crate::generated::types::PageListItemTextConstructor>::deserialize_depth(input, depth)?))),
            0x25e073fc => Ok(Self::PageListItemBlocks(Box::new(<crate::generated::types::PageListItemBlocksConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PageListOrderedItem` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PageListOrderedItem {
    /// `pageListOrderedItemText`.
    PageListOrderedItemText(Box<crate::generated::types::PageListOrderedItemTextConstructor>),
    /// `pageListOrderedItemBlocks`.
    PageListOrderedItemBlocks(Box<crate::generated::types::PageListOrderedItemBlocksConstructor>),
}
impl crate::Serialize for PageListOrderedItem {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PageListOrderedItemText(v) => v.serialize(out),
            Self::PageListOrderedItemBlocks(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PageListOrderedItem {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5e068047 => Ok(Self::PageListOrderedItemText(Box::new(<crate::generated::types::PageListOrderedItemTextConstructor>::deserialize_depth(input, depth)?))),
            0x98dd8936 => Ok(Self::PageListOrderedItemBlocks(Box::new(<crate::generated::types::PageListOrderedItemBlocksConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PageRelatedArticle` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PageRelatedArticle {
    /// `pageRelatedArticle`.
    PageRelatedArticle(Box<crate::generated::types::PageRelatedArticleConstructor>),
}
impl crate::Serialize for PageRelatedArticle {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PageRelatedArticle(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PageRelatedArticle(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PageRelatedArticle {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb390dc08 => Ok(Self::PageRelatedArticle(Box::new(<crate::generated::types::PageRelatedArticleConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PageRelatedArticle(Box::new(<crate::generated::types::PageRelatedArticleConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PageTableCell` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PageTableCell {
    /// `pageTableCell`.
    PageTableCell(Box<crate::generated::types::PageTableCellConstructor>),
}
impl crate::Serialize for PageTableCell {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PageTableCell(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PageTableCell(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PageTableCell {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x34566b6a => Ok(Self::PageTableCell(Box::new(<crate::generated::types::PageTableCellConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PageTableCell(Box::new(<crate::generated::types::PageTableCellConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PageTableRow` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PageTableRow {
    /// `pageTableRow`.
    PageTableRow(Box<crate::generated::types::PageTableRowConstructor>),
}
impl crate::Serialize for PageTableRow {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PageTableRow(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PageTableRow(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PageTableRow {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe0c0c5e5 => Ok(Self::PageTableRow(Box::new(<crate::generated::types::PageTableRowConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PageTableRow(Box::new(<crate::generated::types::PageTableRowConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PaidReactionPrivacy` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PaidReactionPrivacy {
    /// `paidReactionPrivacyDefault`.
    PaidReactionPrivacyDefault(Box<crate::generated::types::PaidReactionPrivacyDefaultConstructor>),
    /// `paidReactionPrivacyAnonymous`.
    PaidReactionPrivacyAnonymous(Box<crate::generated::types::PaidReactionPrivacyAnonymousConstructor>),
    /// `paidReactionPrivacyPeer`.
    PaidReactionPrivacyPeer(Box<crate::generated::types::PaidReactionPrivacyPeerConstructor>),
}
impl crate::Serialize for PaidReactionPrivacy {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PaidReactionPrivacyDefault(v) => v.serialize(out),
            Self::PaidReactionPrivacyAnonymous(v) => v.serialize(out),
            Self::PaidReactionPrivacyPeer(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PaidReactionPrivacy {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x206ad49e => Ok(Self::PaidReactionPrivacyDefault(Box::new(<crate::generated::types::PaidReactionPrivacyDefaultConstructor>::deserialize_depth(input, depth)?))),
            0x1f0c1ad9 => Ok(Self::PaidReactionPrivacyAnonymous(Box::new(<crate::generated::types::PaidReactionPrivacyAnonymousConstructor>::deserialize_depth(input, depth)?))),
            0xdc6cfcf0 => Ok(Self::PaidReactionPrivacyPeer(Box::new(<crate::generated::types::PaidReactionPrivacyPeerConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `Passkey` type.
#[derive(Debug, Clone, PartialEq)]
pub enum Passkey {
    /// `passkey`.
    Passkey(Box<crate::generated::types::PasskeyConstructor>),
}
impl crate::Serialize for Passkey {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Passkey(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Passkey(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Passkey {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x98613ebf => Ok(Self::Passkey(Box::new(<crate::generated::types::PasskeyConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Passkey(Box::new(<crate::generated::types::PasskeyConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PasswordKdfAlgo` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PasswordKdfAlgo {
    /// `passwordKdfAlgoUnknown`.
    PasswordKdfAlgoUnknown(Box<crate::generated::types::PasswordKdfAlgoUnknownConstructor>),
    /// `passwordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow`.
    PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow(Box<crate::generated::types::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPowConstructor>),
}
impl crate::Serialize for PasswordKdfAlgo {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PasswordKdfAlgoUnknown(v) => v.serialize(out),
            Self::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PasswordKdfAlgo {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xd45ab096 => Ok(Self::PasswordKdfAlgoUnknown(Box::new(<crate::generated::types::PasswordKdfAlgoUnknownConstructor>::deserialize_depth(input, depth)?))),
            0x3a912d4a => Ok(Self::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow(Box::new(<crate::generated::types::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPowConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PaymentCharge` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PaymentCharge {
    /// `paymentCharge`.
    PaymentCharge(Box<crate::generated::types::PaymentChargeConstructor>),
}
impl crate::Serialize for PaymentCharge {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PaymentCharge(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PaymentCharge(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PaymentCharge {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xea02c27e => Ok(Self::PaymentCharge(Box::new(<crate::generated::types::PaymentChargeConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PaymentCharge(Box::new(<crate::generated::types::PaymentChargeConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PaymentFormMethod` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PaymentFormMethod {
    /// `paymentFormMethod`.
    PaymentFormMethod(Box<crate::generated::types::PaymentFormMethodConstructor>),
}
impl crate::Serialize for PaymentFormMethod {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PaymentFormMethod(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PaymentFormMethod(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PaymentFormMethod {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x88f8f21b => Ok(Self::PaymentFormMethod(Box::new(<crate::generated::types::PaymentFormMethodConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PaymentFormMethod(Box::new(<crate::generated::types::PaymentFormMethodConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PaymentRequestedInfo` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PaymentRequestedInfo {
    /// `paymentRequestedInfo`.
    PaymentRequestedInfo(Box<crate::generated::types::PaymentRequestedInfoConstructor>),
}
impl crate::Serialize for PaymentRequestedInfo {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PaymentRequestedInfo(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PaymentRequestedInfo(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PaymentRequestedInfo {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x909c3f94 => Ok(Self::PaymentRequestedInfo(Box::new(<crate::generated::types::PaymentRequestedInfoConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PaymentRequestedInfo(Box::new(<crate::generated::types::PaymentRequestedInfoConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PaymentSavedCredentials` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PaymentSavedCredentials {
    /// `paymentSavedCredentialsCard`.
    PaymentSavedCredentialsCard(Box<crate::generated::types::PaymentSavedCredentialsCardConstructor>),
}
impl crate::Serialize for PaymentSavedCredentials {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PaymentSavedCredentialsCard(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PaymentSavedCredentialsCard(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PaymentSavedCredentials {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcdc27a1f => Ok(Self::PaymentSavedCredentialsCard(Box::new(<crate::generated::types::PaymentSavedCredentialsCardConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PaymentSavedCredentialsCard(Box::new(<crate::generated::types::PaymentSavedCredentialsCardConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Peer` type.
#[derive(Debug, Clone, PartialEq)]
pub enum Peer {
    /// `peerUser`.
    PeerUser(Box<crate::generated::types::PeerUserConstructor>),
    /// `peerChat`.
    PeerChat(Box<crate::generated::types::PeerChatConstructor>),
    /// `peerChannel`.
    PeerChannel(Box<crate::generated::types::PeerChannelConstructor>),
}
impl crate::Serialize for Peer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PeerUser(v) => v.serialize(out),
            Self::PeerChat(v) => v.serialize(out),
            Self::PeerChannel(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for Peer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x59511722 => Ok(Self::PeerUser(Box::new(<crate::generated::types::PeerUserConstructor>::deserialize_depth(input, depth)?))),
            0x36c6019a => Ok(Self::PeerChat(Box::new(<crate::generated::types::PeerChatConstructor>::deserialize_depth(input, depth)?))),
            0xa2a5371e => Ok(Self::PeerChannel(Box::new(<crate::generated::types::PeerChannelConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PeerBlocked` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PeerBlocked {
    /// `peerBlocked`.
    PeerBlocked(Box<crate::generated::types::PeerBlockedConstructor>),
}
impl crate::Serialize for PeerBlocked {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PeerBlocked(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PeerBlocked(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PeerBlocked {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe8fd8014 => Ok(Self::PeerBlocked(Box::new(<crate::generated::types::PeerBlockedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PeerBlocked(Box::new(<crate::generated::types::PeerBlockedConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PeerColor` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PeerColor {
    /// `peerColor`.
    PeerColor(Box<crate::generated::types::PeerColorConstructor>),
    /// `peerColorCollectible`.
    PeerColorCollectible(Box<crate::generated::types::PeerColorCollectibleConstructor>),
    /// `inputPeerColorCollectible`.
    InputPeerColorCollectible(Box<crate::generated::types::InputPeerColorCollectibleConstructor>),
}
impl crate::Serialize for PeerColor {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PeerColor(v) => v.serialize(out),
            Self::PeerColorCollectible(v) => v.serialize(out),
            Self::InputPeerColorCollectible(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PeerColor {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb54b5acf => Ok(Self::PeerColor(Box::new(<crate::generated::types::PeerColorConstructor>::deserialize_depth(input, depth)?))),
            0xb9c0639a => Ok(Self::PeerColorCollectible(Box::new(<crate::generated::types::PeerColorCollectibleConstructor>::deserialize_depth(input, depth)?))),
            0xb8ea86a9 => Ok(Self::InputPeerColorCollectible(Box::new(<crate::generated::types::InputPeerColorCollectibleConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PeerLocated` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PeerLocated {
    /// `peerLocated`.
    PeerLocated(Box<crate::generated::types::PeerLocatedConstructor>),
    /// `peerSelfLocated`.
    PeerSelfLocated(Box<crate::generated::types::PeerSelfLocatedConstructor>),
}
impl crate::Serialize for PeerLocated {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PeerLocated(v) => v.serialize(out),
            Self::PeerSelfLocated(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PeerLocated {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xca461b5d => Ok(Self::PeerLocated(Box::new(<crate::generated::types::PeerLocatedConstructor>::deserialize_depth(input, depth)?))),
            0xf8ec284b => Ok(Self::PeerSelfLocated(Box::new(<crate::generated::types::PeerSelfLocatedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PeerNotifySettings` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PeerNotifySettings {
    /// `peerNotifySettings`.
    PeerNotifySettings(Box<crate::generated::types::PeerNotifySettingsConstructor>),
}
impl crate::Serialize for PeerNotifySettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PeerNotifySettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PeerNotifySettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PeerNotifySettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x99622c0c => Ok(Self::PeerNotifySettings(Box::new(<crate::generated::types::PeerNotifySettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PeerNotifySettings(Box::new(<crate::generated::types::PeerNotifySettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PeerSettings` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PeerSettings {
    /// `peerSettings`.
    PeerSettings(Box<crate::generated::types::PeerSettingsConstructor>),
}
impl crate::Serialize for PeerSettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PeerSettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PeerSettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PeerSettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xf47741f7 => Ok(Self::PeerSettings(Box::new(<crate::generated::types::PeerSettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PeerSettings(Box::new(<crate::generated::types::PeerSettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PeerStories` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PeerStories {
    /// `peerStories`.
    PeerStories(Box<crate::generated::types::PeerStoriesConstructor>),
}
impl crate::Serialize for PeerStories {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PeerStories(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PeerStories(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PeerStories {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x9a35e999 => Ok(Self::PeerStories(Box::new(<crate::generated::types::PeerStoriesConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PeerStories(Box::new(<crate::generated::types::PeerStoriesConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PendingSuggestion` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PendingSuggestion {
    /// `pendingSuggestion`.
    PendingSuggestion(Box<crate::generated::types::PendingSuggestionConstructor>),
}
impl crate::Serialize for PendingSuggestion {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PendingSuggestion(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PendingSuggestion(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PendingSuggestion {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe7e82e12 => Ok(Self::PendingSuggestion(Box::new(<crate::generated::types::PendingSuggestionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PendingSuggestion(Box::new(<crate::generated::types::PendingSuggestionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PhoneCall` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PhoneCall {
    /// `phoneCallEmpty`.
    PhoneCallEmpty(Box<crate::generated::types::PhoneCallEmptyConstructor>),
    /// `phoneCallWaiting`.
    PhoneCallWaiting(Box<crate::generated::types::PhoneCallWaitingConstructor>),
    /// `phoneCallRequested`.
    PhoneCallRequested(Box<crate::generated::types::PhoneCallRequestedConstructor>),
    /// `phoneCallAccepted`.
    PhoneCallAccepted(Box<crate::generated::types::PhoneCallAcceptedConstructor>),
    /// `phoneCall`.
    PhoneCall(Box<crate::generated::types::PhoneCallConstructor>),
    /// `phoneCallDiscarded`.
    PhoneCallDiscarded(Box<crate::generated::types::PhoneCallDiscardedConstructor>),
}
impl crate::Serialize for PhoneCall {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PhoneCallEmpty(v) => v.serialize(out),
            Self::PhoneCallWaiting(v) => v.serialize(out),
            Self::PhoneCallRequested(v) => v.serialize(out),
            Self::PhoneCallAccepted(v) => v.serialize(out),
            Self::PhoneCall(v) => v.serialize(out),
            Self::PhoneCallDiscarded(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PhoneCall {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5366c915 => Ok(Self::PhoneCallEmpty(Box::new(<crate::generated::types::PhoneCallEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xc5226f17 => Ok(Self::PhoneCallWaiting(Box::new(<crate::generated::types::PhoneCallWaitingConstructor>::deserialize_depth(input, depth)?))),
            0x14b0ed0c => Ok(Self::PhoneCallRequested(Box::new(<crate::generated::types::PhoneCallRequestedConstructor>::deserialize_depth(input, depth)?))),
            0x3660c311 => Ok(Self::PhoneCallAccepted(Box::new(<crate::generated::types::PhoneCallAcceptedConstructor>::deserialize_depth(input, depth)?))),
            0x30535af5 => Ok(Self::PhoneCall(Box::new(<crate::generated::types::PhoneCallConstructor>::deserialize_depth(input, depth)?))),
            0x50ca4de1 => Ok(Self::PhoneCallDiscarded(Box::new(<crate::generated::types::PhoneCallDiscardedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PhoneCallDiscardReason` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PhoneCallDiscardReason {
    /// `phoneCallDiscardReasonMissed`.
    PhoneCallDiscardReasonMissed(Box<crate::generated::types::PhoneCallDiscardReasonMissedConstructor>),
    /// `phoneCallDiscardReasonDisconnect`.
    PhoneCallDiscardReasonDisconnect(Box<crate::generated::types::PhoneCallDiscardReasonDisconnectConstructor>),
    /// `phoneCallDiscardReasonHangup`.
    PhoneCallDiscardReasonHangup(Box<crate::generated::types::PhoneCallDiscardReasonHangupConstructor>),
    /// `phoneCallDiscardReasonBusy`.
    PhoneCallDiscardReasonBusy(Box<crate::generated::types::PhoneCallDiscardReasonBusyConstructor>),
    /// `phoneCallDiscardReasonMigrateConferenceCall`.
    PhoneCallDiscardReasonMigrateConferenceCall(Box<crate::generated::types::PhoneCallDiscardReasonMigrateConferenceCallConstructor>),
}
impl crate::Serialize for PhoneCallDiscardReason {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PhoneCallDiscardReasonMissed(v) => v.serialize(out),
            Self::PhoneCallDiscardReasonDisconnect(v) => v.serialize(out),
            Self::PhoneCallDiscardReasonHangup(v) => v.serialize(out),
            Self::PhoneCallDiscardReasonBusy(v) => v.serialize(out),
            Self::PhoneCallDiscardReasonMigrateConferenceCall(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PhoneCallDiscardReason {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x85e42301 => Ok(Self::PhoneCallDiscardReasonMissed(Box::new(<crate::generated::types::PhoneCallDiscardReasonMissedConstructor>::deserialize_depth(input, depth)?))),
            0xe095c1a0 => Ok(Self::PhoneCallDiscardReasonDisconnect(Box::new(<crate::generated::types::PhoneCallDiscardReasonDisconnectConstructor>::deserialize_depth(input, depth)?))),
            0x57adc690 => Ok(Self::PhoneCallDiscardReasonHangup(Box::new(<crate::generated::types::PhoneCallDiscardReasonHangupConstructor>::deserialize_depth(input, depth)?))),
            0xfaf7e8c9 => Ok(Self::PhoneCallDiscardReasonBusy(Box::new(<crate::generated::types::PhoneCallDiscardReasonBusyConstructor>::deserialize_depth(input, depth)?))),
            0x9fbbf1f7 => Ok(Self::PhoneCallDiscardReasonMigrateConferenceCall(Box::new(<crate::generated::types::PhoneCallDiscardReasonMigrateConferenceCallConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PhoneCallProtocol` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PhoneCallProtocol {
    /// `phoneCallProtocol`.
    PhoneCallProtocol(Box<crate::generated::types::PhoneCallProtocolConstructor>),
}
impl crate::Serialize for PhoneCallProtocol {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PhoneCallProtocol(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PhoneCallProtocol(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PhoneCallProtocol {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xfc878fc8 => Ok(Self::PhoneCallProtocol(Box::new(<crate::generated::types::PhoneCallProtocolConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PhoneCallProtocol(Box::new(<crate::generated::types::PhoneCallProtocolConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PhoneConnection` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PhoneConnection {
    /// `phoneConnection`.
    PhoneConnection(Box<crate::generated::types::PhoneConnectionConstructor>),
    /// `phoneConnectionWebrtc`.
    PhoneConnectionWebrtc(Box<crate::generated::types::PhoneConnectionWebrtcConstructor>),
}
impl crate::Serialize for PhoneConnection {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PhoneConnection(v) => v.serialize(out),
            Self::PhoneConnectionWebrtc(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PhoneConnection {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x9cc123c7 => Ok(Self::PhoneConnection(Box::new(<crate::generated::types::PhoneConnectionConstructor>::deserialize_depth(input, depth)?))),
            0x635fe375 => Ok(Self::PhoneConnectionWebrtc(Box::new(<crate::generated::types::PhoneConnectionWebrtcConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `Photo` type.
#[derive(Debug, Clone, PartialEq)]
pub enum Photo {
    /// `photoEmpty`.
    PhotoEmpty(Box<crate::generated::types::PhotoEmptyConstructor>),
    /// `photo`.
    Photo(Box<crate::generated::types::PhotoConstructor>),
}
impl crate::Serialize for Photo {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PhotoEmpty(v) => v.serialize(out),
            Self::Photo(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for Photo {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x2331b22d => Ok(Self::PhotoEmpty(Box::new(<crate::generated::types::PhotoEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xfb197a65 => Ok(Self::Photo(Box::new(<crate::generated::types::PhotoConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PhotoSize` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PhotoSize {
    /// `photoSizeEmpty`.
    PhotoSizeEmpty(Box<crate::generated::types::PhotoSizeEmptyConstructor>),
    /// `photoSize`.
    PhotoSize(Box<crate::generated::types::PhotoSizeConstructor>),
    /// `photoCachedSize`.
    PhotoCachedSize(Box<crate::generated::types::PhotoCachedSizeConstructor>),
    /// `photoStrippedSize`.
    PhotoStrippedSize(Box<crate::generated::types::PhotoStrippedSizeConstructor>),
    /// `photoSizeProgressive`.
    PhotoSizeProgressive(Box<crate::generated::types::PhotoSizeProgressiveConstructor>),
    /// `photoPathSize`.
    PhotoPathSize(Box<crate::generated::types::PhotoPathSizeConstructor>),
}
impl crate::Serialize for PhotoSize {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PhotoSizeEmpty(v) => v.serialize(out),
            Self::PhotoSize(v) => v.serialize(out),
            Self::PhotoCachedSize(v) => v.serialize(out),
            Self::PhotoStrippedSize(v) => v.serialize(out),
            Self::PhotoSizeProgressive(v) => v.serialize(out),
            Self::PhotoPathSize(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PhotoSize {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x0e17e23c => Ok(Self::PhotoSizeEmpty(Box::new(<crate::generated::types::PhotoSizeEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x75c78e60 => Ok(Self::PhotoSize(Box::new(<crate::generated::types::PhotoSizeConstructor>::deserialize_depth(input, depth)?))),
            0x021e1ad6 => Ok(Self::PhotoCachedSize(Box::new(<crate::generated::types::PhotoCachedSizeConstructor>::deserialize_depth(input, depth)?))),
            0xe0b0bc2e => Ok(Self::PhotoStrippedSize(Box::new(<crate::generated::types::PhotoStrippedSizeConstructor>::deserialize_depth(input, depth)?))),
            0xfa3efb95 => Ok(Self::PhotoSizeProgressive(Box::new(<crate::generated::types::PhotoSizeProgressiveConstructor>::deserialize_depth(input, depth)?))),
            0xd8214d41 => Ok(Self::PhotoPathSize(Box::new(<crate::generated::types::PhotoPathSizeConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `Poll` type.
#[derive(Debug, Clone, PartialEq)]
pub enum Poll {
    /// `poll`.
    Poll(Box<crate::generated::types::PollConstructor>),
}
impl crate::Serialize for Poll {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::Poll(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::Poll(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for Poll {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x966e2dbf => Ok(Self::Poll(Box::new(<crate::generated::types::PollConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::Poll(Box::new(<crate::generated::types::PollConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PollAnswer` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PollAnswer {
    /// `pollAnswer`.
    PollAnswer(Box<crate::generated::types::PollAnswerConstructor>),
    /// `inputPollAnswer`.
    InputPollAnswer(Box<crate::generated::types::InputPollAnswerConstructor>),
}
impl crate::Serialize for PollAnswer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PollAnswer(v) => v.serialize(out),
            Self::InputPollAnswer(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PollAnswer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4b7d786a => Ok(Self::PollAnswer(Box::new(<crate::generated::types::PollAnswerConstructor>::deserialize_depth(input, depth)?))),
            0x199fed96 => Ok(Self::InputPollAnswer(Box::new(<crate::generated::types::InputPollAnswerConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PollAnswerVoters` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PollAnswerVoters {
    /// `pollAnswerVoters`.
    PollAnswerVoters(Box<crate::generated::types::PollAnswerVotersConstructor>),
}
impl crate::Serialize for PollAnswerVoters {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PollAnswerVoters(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PollAnswerVoters(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PollAnswerVoters {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3645230a => Ok(Self::PollAnswerVoters(Box::new(<crate::generated::types::PollAnswerVotersConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PollAnswerVoters(Box::new(<crate::generated::types::PollAnswerVotersConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PollResults` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PollResults {
    /// `pollResults`.
    PollResults(Box<crate::generated::types::PollResultsConstructor>),
}
impl crate::Serialize for PollResults {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PollResults(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PollResults(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PollResults {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xba7bb15e => Ok(Self::PollResults(Box::new(<crate::generated::types::PollResultsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PollResults(Box::new(<crate::generated::types::PollResultsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PopularContact` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PopularContact {
    /// `popularContact`.
    PopularContact(Box<crate::generated::types::PopularContactConstructor>),
}
impl crate::Serialize for PopularContact {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PopularContact(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PopularContact(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PopularContact {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5ce14175 => Ok(Self::PopularContact(Box::new(<crate::generated::types::PopularContactConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PopularContact(Box::new(<crate::generated::types::PopularContactConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PostAddress` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PostAddress {
    /// `postAddress`.
    PostAddress(Box<crate::generated::types::PostAddressConstructor>),
}
impl crate::Serialize for PostAddress {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PostAddress(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PostAddress(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PostAddress {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1e8caaeb => Ok(Self::PostAddress(Box::new(<crate::generated::types::PostAddressConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PostAddress(Box::new(<crate::generated::types::PostAddressConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PostInteractionCounters` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PostInteractionCounters {
    /// `postInteractionCountersMessage`.
    PostInteractionCountersMessage(Box<crate::generated::types::PostInteractionCountersMessageConstructor>),
    /// `postInteractionCountersStory`.
    PostInteractionCountersStory(Box<crate::generated::types::PostInteractionCountersStoryConstructor>),
}
impl crate::Serialize for PostInteractionCounters {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PostInteractionCountersMessage(v) => v.serialize(out),
            Self::PostInteractionCountersStory(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PostInteractionCounters {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe7058e7f => Ok(Self::PostInteractionCountersMessage(Box::new(<crate::generated::types::PostInteractionCountersMessageConstructor>::deserialize_depth(input, depth)?))),
            0x8a480e27 => Ok(Self::PostInteractionCountersStory(Box::new(<crate::generated::types::PostInteractionCountersStoryConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PremiumGiftCodeOption` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PremiumGiftCodeOption {
    /// `premiumGiftCodeOption`.
    PremiumGiftCodeOption(Box<crate::generated::types::PremiumGiftCodeOptionConstructor>),
}
impl crate::Serialize for PremiumGiftCodeOption {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PremiumGiftCodeOption(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PremiumGiftCodeOption(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PremiumGiftCodeOption {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x257e962b => Ok(Self::PremiumGiftCodeOption(Box::new(<crate::generated::types::PremiumGiftCodeOptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PremiumGiftCodeOption(Box::new(<crate::generated::types::PremiumGiftCodeOptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PremiumSubscriptionOption` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PremiumSubscriptionOption {
    /// `premiumSubscriptionOption`.
    PremiumSubscriptionOption(Box<crate::generated::types::PremiumSubscriptionOptionConstructor>),
}
impl crate::Serialize for PremiumSubscriptionOption {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PremiumSubscriptionOption(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::PremiumSubscriptionOption(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for PremiumSubscriptionOption {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5f2d1df2 => Ok(Self::PremiumSubscriptionOption(Box::new(<crate::generated::types::PremiumSubscriptionOptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::PremiumSubscriptionOption(Box::new(<crate::generated::types::PremiumSubscriptionOptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `PrepaidGiveaway` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PrepaidGiveaway {
    /// `prepaidGiveaway`.
    PrepaidGiveaway(Box<crate::generated::types::PrepaidGiveawayConstructor>),
    /// `prepaidStarsGiveaway`.
    PrepaidStarsGiveaway(Box<crate::generated::types::PrepaidStarsGiveawayConstructor>),
}
impl crate::Serialize for PrepaidGiveaway {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PrepaidGiveaway(v) => v.serialize(out),
            Self::PrepaidStarsGiveaway(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PrepaidGiveaway {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb2539d54 => Ok(Self::PrepaidGiveaway(Box::new(<crate::generated::types::PrepaidGiveawayConstructor>::deserialize_depth(input, depth)?))),
            0x9a9d77e0 => Ok(Self::PrepaidStarsGiveaway(Box::new(<crate::generated::types::PrepaidStarsGiveawayConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PrivacyKey` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PrivacyKey {
    /// `privacyKeyStatusTimestamp`.
    PrivacyKeyStatusTimestamp(Box<crate::generated::types::PrivacyKeyStatusTimestampConstructor>),
    /// `privacyKeyChatInvite`.
    PrivacyKeyChatInvite(Box<crate::generated::types::PrivacyKeyChatInviteConstructor>),
    /// `privacyKeyPhoneCall`.
    PrivacyKeyPhoneCall(Box<crate::generated::types::PrivacyKeyPhoneCallConstructor>),
    /// `privacyKeyPhoneP2P`.
    PrivacyKeyPhoneP2P(Box<crate::generated::types::PrivacyKeyPhoneP2PConstructor>),
    /// `privacyKeyForwards`.
    PrivacyKeyForwards(Box<crate::generated::types::PrivacyKeyForwardsConstructor>),
    /// `privacyKeyProfilePhoto`.
    PrivacyKeyProfilePhoto(Box<crate::generated::types::PrivacyKeyProfilePhotoConstructor>),
    /// `privacyKeyPhoneNumber`.
    PrivacyKeyPhoneNumber(Box<crate::generated::types::PrivacyKeyPhoneNumberConstructor>),
    /// `privacyKeyAddedByPhone`.
    PrivacyKeyAddedByPhone(Box<crate::generated::types::PrivacyKeyAddedByPhoneConstructor>),
    /// `privacyKeyVoiceMessages`.
    PrivacyKeyVoiceMessages(Box<crate::generated::types::PrivacyKeyVoiceMessagesConstructor>),
    /// `privacyKeyAbout`.
    PrivacyKeyAbout(Box<crate::generated::types::PrivacyKeyAboutConstructor>),
    /// `privacyKeyBirthday`.
    PrivacyKeyBirthday(Box<crate::generated::types::PrivacyKeyBirthdayConstructor>),
    /// `privacyKeyStarGiftsAutoSave`.
    PrivacyKeyStarGiftsAutoSave(Box<crate::generated::types::PrivacyKeyStarGiftsAutoSaveConstructor>),
    /// `privacyKeyNoPaidMessages`.
    PrivacyKeyNoPaidMessages(Box<crate::generated::types::PrivacyKeyNoPaidMessagesConstructor>),
    /// `privacyKeySavedMusic`.
    PrivacyKeySavedMusic(Box<crate::generated::types::PrivacyKeySavedMusicConstructor>),
}
impl crate::Serialize for PrivacyKey {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PrivacyKeyStatusTimestamp(v) => v.serialize(out),
            Self::PrivacyKeyChatInvite(v) => v.serialize(out),
            Self::PrivacyKeyPhoneCall(v) => v.serialize(out),
            Self::PrivacyKeyPhoneP2P(v) => v.serialize(out),
            Self::PrivacyKeyForwards(v) => v.serialize(out),
            Self::PrivacyKeyProfilePhoto(v) => v.serialize(out),
            Self::PrivacyKeyPhoneNumber(v) => v.serialize(out),
            Self::PrivacyKeyAddedByPhone(v) => v.serialize(out),
            Self::PrivacyKeyVoiceMessages(v) => v.serialize(out),
            Self::PrivacyKeyAbout(v) => v.serialize(out),
            Self::PrivacyKeyBirthday(v) => v.serialize(out),
            Self::PrivacyKeyStarGiftsAutoSave(v) => v.serialize(out),
            Self::PrivacyKeyNoPaidMessages(v) => v.serialize(out),
            Self::PrivacyKeySavedMusic(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PrivacyKey {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xbc2eab30 => Ok(Self::PrivacyKeyStatusTimestamp(Box::new(<crate::generated::types::PrivacyKeyStatusTimestampConstructor>::deserialize_depth(input, depth)?))),
            0x500e6dfa => Ok(Self::PrivacyKeyChatInvite(Box::new(<crate::generated::types::PrivacyKeyChatInviteConstructor>::deserialize_depth(input, depth)?))),
            0x3d662b7b => Ok(Self::PrivacyKeyPhoneCall(Box::new(<crate::generated::types::PrivacyKeyPhoneCallConstructor>::deserialize_depth(input, depth)?))),
            0x39491cc8 => Ok(Self::PrivacyKeyPhoneP2P(Box::new(<crate::generated::types::PrivacyKeyPhoneP2PConstructor>::deserialize_depth(input, depth)?))),
            0x69ec56a3 => Ok(Self::PrivacyKeyForwards(Box::new(<crate::generated::types::PrivacyKeyForwardsConstructor>::deserialize_depth(input, depth)?))),
            0x96151fed => Ok(Self::PrivacyKeyProfilePhoto(Box::new(<crate::generated::types::PrivacyKeyProfilePhotoConstructor>::deserialize_depth(input, depth)?))),
            0xd19ae46d => Ok(Self::PrivacyKeyPhoneNumber(Box::new(<crate::generated::types::PrivacyKeyPhoneNumberConstructor>::deserialize_depth(input, depth)?))),
            0x42ffd42b => Ok(Self::PrivacyKeyAddedByPhone(Box::new(<crate::generated::types::PrivacyKeyAddedByPhoneConstructor>::deserialize_depth(input, depth)?))),
            0x0697f414 => Ok(Self::PrivacyKeyVoiceMessages(Box::new(<crate::generated::types::PrivacyKeyVoiceMessagesConstructor>::deserialize_depth(input, depth)?))),
            0xa486b761 => Ok(Self::PrivacyKeyAbout(Box::new(<crate::generated::types::PrivacyKeyAboutConstructor>::deserialize_depth(input, depth)?))),
            0x2000a518 => Ok(Self::PrivacyKeyBirthday(Box::new(<crate::generated::types::PrivacyKeyBirthdayConstructor>::deserialize_depth(input, depth)?))),
            0x2ca4fdf8 => Ok(Self::PrivacyKeyStarGiftsAutoSave(Box::new(<crate::generated::types::PrivacyKeyStarGiftsAutoSaveConstructor>::deserialize_depth(input, depth)?))),
            0x17d348d2 => Ok(Self::PrivacyKeyNoPaidMessages(Box::new(<crate::generated::types::PrivacyKeyNoPaidMessagesConstructor>::deserialize_depth(input, depth)?))),
            0xff7a571b => Ok(Self::PrivacyKeySavedMusic(Box::new(<crate::generated::types::PrivacyKeySavedMusicConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PrivacyRule` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PrivacyRule {
    /// `privacyValueAllowContacts`.
    PrivacyValueAllowContacts(Box<crate::generated::types::PrivacyValueAllowContactsConstructor>),
    /// `privacyValueAllowAll`.
    PrivacyValueAllowAll(Box<crate::generated::types::PrivacyValueAllowAllConstructor>),
    /// `privacyValueAllowUsers`.
    PrivacyValueAllowUsers(Box<crate::generated::types::PrivacyValueAllowUsersConstructor>),
    /// `privacyValueDisallowContacts`.
    PrivacyValueDisallowContacts(Box<crate::generated::types::PrivacyValueDisallowContactsConstructor>),
    /// `privacyValueDisallowAll`.
    PrivacyValueDisallowAll(Box<crate::generated::types::PrivacyValueDisallowAllConstructor>),
    /// `privacyValueDisallowUsers`.
    PrivacyValueDisallowUsers(Box<crate::generated::types::PrivacyValueDisallowUsersConstructor>),
    /// `privacyValueAllowChatParticipants`.
    PrivacyValueAllowChatParticipants(Box<crate::generated::types::PrivacyValueAllowChatParticipantsConstructor>),
    /// `privacyValueDisallowChatParticipants`.
    PrivacyValueDisallowChatParticipants(Box<crate::generated::types::PrivacyValueDisallowChatParticipantsConstructor>),
    /// `privacyValueAllowCloseFriends`.
    PrivacyValueAllowCloseFriends(Box<crate::generated::types::PrivacyValueAllowCloseFriendsConstructor>),
    /// `privacyValueAllowPremium`.
    PrivacyValueAllowPremium(Box<crate::generated::types::PrivacyValueAllowPremiumConstructor>),
    /// `privacyValueAllowBots`.
    PrivacyValueAllowBots(Box<crate::generated::types::PrivacyValueAllowBotsConstructor>),
    /// `privacyValueDisallowBots`.
    PrivacyValueDisallowBots(Box<crate::generated::types::PrivacyValueDisallowBotsConstructor>),
}
impl crate::Serialize for PrivacyRule {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PrivacyValueAllowContacts(v) => v.serialize(out),
            Self::PrivacyValueAllowAll(v) => v.serialize(out),
            Self::PrivacyValueAllowUsers(v) => v.serialize(out),
            Self::PrivacyValueDisallowContacts(v) => v.serialize(out),
            Self::PrivacyValueDisallowAll(v) => v.serialize(out),
            Self::PrivacyValueDisallowUsers(v) => v.serialize(out),
            Self::PrivacyValueAllowChatParticipants(v) => v.serialize(out),
            Self::PrivacyValueDisallowChatParticipants(v) => v.serialize(out),
            Self::PrivacyValueAllowCloseFriends(v) => v.serialize(out),
            Self::PrivacyValueAllowPremium(v) => v.serialize(out),
            Self::PrivacyValueAllowBots(v) => v.serialize(out),
            Self::PrivacyValueDisallowBots(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PrivacyRule {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xfffe1bac => Ok(Self::PrivacyValueAllowContacts(Box::new(<crate::generated::types::PrivacyValueAllowContactsConstructor>::deserialize_depth(input, depth)?))),
            0x65427b82 => Ok(Self::PrivacyValueAllowAll(Box::new(<crate::generated::types::PrivacyValueAllowAllConstructor>::deserialize_depth(input, depth)?))),
            0xb8905fb2 => Ok(Self::PrivacyValueAllowUsers(Box::new(<crate::generated::types::PrivacyValueAllowUsersConstructor>::deserialize_depth(input, depth)?))),
            0xf888fa1a => Ok(Self::PrivacyValueDisallowContacts(Box::new(<crate::generated::types::PrivacyValueDisallowContactsConstructor>::deserialize_depth(input, depth)?))),
            0x8b73e763 => Ok(Self::PrivacyValueDisallowAll(Box::new(<crate::generated::types::PrivacyValueDisallowAllConstructor>::deserialize_depth(input, depth)?))),
            0xe4621141 => Ok(Self::PrivacyValueDisallowUsers(Box::new(<crate::generated::types::PrivacyValueDisallowUsersConstructor>::deserialize_depth(input, depth)?))),
            0x6b134e8e => Ok(Self::PrivacyValueAllowChatParticipants(Box::new(<crate::generated::types::PrivacyValueAllowChatParticipantsConstructor>::deserialize_depth(input, depth)?))),
            0x41c87565 => Ok(Self::PrivacyValueDisallowChatParticipants(Box::new(<crate::generated::types::PrivacyValueDisallowChatParticipantsConstructor>::deserialize_depth(input, depth)?))),
            0xf7e8d89b => Ok(Self::PrivacyValueAllowCloseFriends(Box::new(<crate::generated::types::PrivacyValueAllowCloseFriendsConstructor>::deserialize_depth(input, depth)?))),
            0xece9814b => Ok(Self::PrivacyValueAllowPremium(Box::new(<crate::generated::types::PrivacyValueAllowPremiumConstructor>::deserialize_depth(input, depth)?))),
            0x21461b5d => Ok(Self::PrivacyValueAllowBots(Box::new(<crate::generated::types::PrivacyValueAllowBotsConstructor>::deserialize_depth(input, depth)?))),
            0xf6a5f82f => Ok(Self::PrivacyValueDisallowBots(Box::new(<crate::generated::types::PrivacyValueDisallowBotsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ProfileTab` type.
#[derive(Debug, Clone, PartialEq)]
pub enum ProfileTab {
    /// `profileTabPosts`.
    ProfileTabPosts(Box<crate::generated::types::ProfileTabPostsConstructor>),
    /// `profileTabGifts`.
    ProfileTabGifts(Box<crate::generated::types::ProfileTabGiftsConstructor>),
    /// `profileTabMedia`.
    ProfileTabMedia(Box<crate::generated::types::ProfileTabMediaConstructor>),
    /// `profileTabFiles`.
    ProfileTabFiles(Box<crate::generated::types::ProfileTabFilesConstructor>),
    /// `profileTabMusic`.
    ProfileTabMusic(Box<crate::generated::types::ProfileTabMusicConstructor>),
    /// `profileTabVoice`.
    ProfileTabVoice(Box<crate::generated::types::ProfileTabVoiceConstructor>),
    /// `profileTabLinks`.
    ProfileTabLinks(Box<crate::generated::types::ProfileTabLinksConstructor>),
    /// `profileTabGifs`.
    ProfileTabGifs(Box<crate::generated::types::ProfileTabGifsConstructor>),
}
impl crate::Serialize for ProfileTab {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ProfileTabPosts(v) => v.serialize(out),
            Self::ProfileTabGifts(v) => v.serialize(out),
            Self::ProfileTabMedia(v) => v.serialize(out),
            Self::ProfileTabFiles(v) => v.serialize(out),
            Self::ProfileTabMusic(v) => v.serialize(out),
            Self::ProfileTabVoice(v) => v.serialize(out),
            Self::ProfileTabLinks(v) => v.serialize(out),
            Self::ProfileTabGifs(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ProfileTab {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb98cd696 => Ok(Self::ProfileTabPosts(Box::new(<crate::generated::types::ProfileTabPostsConstructor>::deserialize_depth(input, depth)?))),
            0x4d4bd46a => Ok(Self::ProfileTabGifts(Box::new(<crate::generated::types::ProfileTabGiftsConstructor>::deserialize_depth(input, depth)?))),
            0x72c64955 => Ok(Self::ProfileTabMedia(Box::new(<crate::generated::types::ProfileTabMediaConstructor>::deserialize_depth(input, depth)?))),
            0xab339c00 => Ok(Self::ProfileTabFiles(Box::new(<crate::generated::types::ProfileTabFilesConstructor>::deserialize_depth(input, depth)?))),
            0x9f27d26e => Ok(Self::ProfileTabMusic(Box::new(<crate::generated::types::ProfileTabMusicConstructor>::deserialize_depth(input, depth)?))),
            0xe477092e => Ok(Self::ProfileTabVoice(Box::new(<crate::generated::types::ProfileTabVoiceConstructor>::deserialize_depth(input, depth)?))),
            0xd3656499 => Ok(Self::ProfileTabLinks(Box::new(<crate::generated::types::ProfileTabLinksConstructor>::deserialize_depth(input, depth)?))),
            0xa2c0f695 => Ok(Self::ProfileTabGifs(Box::new(<crate::generated::types::ProfileTabGifsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `PublicForward` type.
#[derive(Debug, Clone, PartialEq)]
pub enum PublicForward {
    /// `publicForwardMessage`.
    PublicForwardMessage(Box<crate::generated::types::PublicForwardMessageConstructor>),
    /// `publicForwardStory`.
    PublicForwardStory(Box<crate::generated::types::PublicForwardStoryConstructor>),
}
impl crate::Serialize for PublicForward {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::PublicForwardMessage(v) => v.serialize(out),
            Self::PublicForwardStory(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for PublicForward {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x01f2bf4a => Ok(Self::PublicForwardMessage(Box::new(<crate::generated::types::PublicForwardMessageConstructor>::deserialize_depth(input, depth)?))),
            0xedf3add0 => Ok(Self::PublicForwardStory(Box::new(<crate::generated::types::PublicForwardStoryConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `QuickReply` type.
#[derive(Debug, Clone, PartialEq)]
pub enum QuickReply {
    /// `quickReply`.
    QuickReply(Box<crate::generated::types::QuickReplyConstructor>),
}
impl crate::Serialize for QuickReply {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::QuickReply(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::QuickReply(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for QuickReply {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x0697102b => Ok(Self::QuickReply(Box::new(<crate::generated::types::QuickReplyConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::QuickReply(Box::new(<crate::generated::types::QuickReplyConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `Reaction` type.
#[derive(Debug, Clone, PartialEq)]
pub enum Reaction {
    /// `reactionEmpty`.
    ReactionEmpty(Box<crate::generated::types::ReactionEmptyConstructor>),
    /// `reactionEmoji`.
    ReactionEmoji(Box<crate::generated::types::ReactionEmojiConstructor>),
    /// `reactionCustomEmoji`.
    ReactionCustomEmoji(Box<crate::generated::types::ReactionCustomEmojiConstructor>),
    /// `reactionPaid`.
    ReactionPaid(Box<crate::generated::types::ReactionPaidConstructor>),
}
impl crate::Serialize for Reaction {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ReactionEmpty(v) => v.serialize(out),
            Self::ReactionEmoji(v) => v.serialize(out),
            Self::ReactionCustomEmoji(v) => v.serialize(out),
            Self::ReactionPaid(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for Reaction {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x79f5d419 => Ok(Self::ReactionEmpty(Box::new(<crate::generated::types::ReactionEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x1b2286b8 => Ok(Self::ReactionEmoji(Box::new(<crate::generated::types::ReactionEmojiConstructor>::deserialize_depth(input, depth)?))),
            0x8935fc73 => Ok(Self::ReactionCustomEmoji(Box::new(<crate::generated::types::ReactionCustomEmojiConstructor>::deserialize_depth(input, depth)?))),
            0x523da4eb => Ok(Self::ReactionPaid(Box::new(<crate::generated::types::ReactionPaidConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ReactionCount` type.
#[derive(Debug, Clone, PartialEq)]
pub enum ReactionCount {
    /// `reactionCount`.
    ReactionCount(Box<crate::generated::types::ReactionCountConstructor>),
}
impl crate::Serialize for ReactionCount {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ReactionCount(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ReactionCount(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ReactionCount {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xa3d1cb80 => Ok(Self::ReactionCount(Box::new(<crate::generated::types::ReactionCountConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ReactionCount(Box::new(<crate::generated::types::ReactionCountConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ReactionNotificationsFrom` type.
#[derive(Debug, Clone, PartialEq)]
pub enum ReactionNotificationsFrom {
    /// `reactionNotificationsFromContacts`.
    ReactionNotificationsFromContacts(Box<crate::generated::types::ReactionNotificationsFromContactsConstructor>),
    /// `reactionNotificationsFromAll`.
    ReactionNotificationsFromAll(Box<crate::generated::types::ReactionNotificationsFromAllConstructor>),
}
impl crate::Serialize for ReactionNotificationsFrom {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ReactionNotificationsFromContacts(v) => v.serialize(out),
            Self::ReactionNotificationsFromAll(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ReactionNotificationsFrom {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xbac3a61a => Ok(Self::ReactionNotificationsFromContacts(Box::new(<crate::generated::types::ReactionNotificationsFromContactsConstructor>::deserialize_depth(input, depth)?))),
            0x4b9e22a0 => Ok(Self::ReactionNotificationsFromAll(Box::new(<crate::generated::types::ReactionNotificationsFromAllConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ReactionsNotifySettings` type.
#[derive(Debug, Clone, PartialEq)]
pub enum ReactionsNotifySettings {
    /// `reactionsNotifySettings`.
    ReactionsNotifySettings(Box<crate::generated::types::ReactionsNotifySettingsConstructor>),
}
impl crate::Serialize for ReactionsNotifySettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ReactionsNotifySettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ReactionsNotifySettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ReactionsNotifySettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x71e4ea58 => Ok(Self::ReactionsNotifySettings(Box::new(<crate::generated::types::ReactionsNotifySettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ReactionsNotifySettings(Box::new(<crate::generated::types::ReactionsNotifySettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ReadParticipantDate` type.
#[derive(Debug, Clone, PartialEq)]
pub enum ReadParticipantDate {
    /// `readParticipantDate`.
    ReadParticipantDate(Box<crate::generated::types::ReadParticipantDateConstructor>),
}
impl crate::Serialize for ReadParticipantDate {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ReadParticipantDate(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ReadParticipantDate(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ReadParticipantDate {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x4a4ff172 => Ok(Self::ReadParticipantDate(Box::new(<crate::generated::types::ReadParticipantDateConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ReadParticipantDate(Box::new(<crate::generated::types::ReadParticipantDateConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ReceivedNotifyMessage` type.
#[derive(Debug, Clone, PartialEq)]
pub enum ReceivedNotifyMessage {
    /// `receivedNotifyMessage`.
    ReceivedNotifyMessage(Box<crate::generated::types::ReceivedNotifyMessageConstructor>),
}
impl crate::Serialize for ReceivedNotifyMessage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ReceivedNotifyMessage(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ReceivedNotifyMessage(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ReceivedNotifyMessage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xa384b779 => Ok(Self::ReceivedNotifyMessage(Box::new(<crate::generated::types::ReceivedNotifyMessageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ReceivedNotifyMessage(Box::new(<crate::generated::types::ReceivedNotifyMessageConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `RecentMeUrl` type.
#[derive(Debug, Clone, PartialEq)]
pub enum RecentMeUrl {
    /// `recentMeUrlUnknown`.
    RecentMeUrlUnknown(Box<crate::generated::types::RecentMeUrlUnknownConstructor>),
    /// `recentMeUrlUser`.
    RecentMeUrlUser(Box<crate::generated::types::RecentMeUrlUserConstructor>),
    /// `recentMeUrlChat`.
    RecentMeUrlChat(Box<crate::generated::types::RecentMeUrlChatConstructor>),
    /// `recentMeUrlChatInvite`.
    RecentMeUrlChatInvite(Box<crate::generated::types::RecentMeUrlChatInviteConstructor>),
    /// `recentMeUrlStickerSet`.
    RecentMeUrlStickerSet(Box<crate::generated::types::RecentMeUrlStickerSetConstructor>),
}
impl crate::Serialize for RecentMeUrl {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::RecentMeUrlUnknown(v) => v.serialize(out),
            Self::RecentMeUrlUser(v) => v.serialize(out),
            Self::RecentMeUrlChat(v) => v.serialize(out),
            Self::RecentMeUrlChatInvite(v) => v.serialize(out),
            Self::RecentMeUrlStickerSet(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for RecentMeUrl {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x46e1d13d => Ok(Self::RecentMeUrlUnknown(Box::new(<crate::generated::types::RecentMeUrlUnknownConstructor>::deserialize_depth(input, depth)?))),
            0xb92c09e2 => Ok(Self::RecentMeUrlUser(Box::new(<crate::generated::types::RecentMeUrlUserConstructor>::deserialize_depth(input, depth)?))),
            0xb2da71d2 => Ok(Self::RecentMeUrlChat(Box::new(<crate::generated::types::RecentMeUrlChatConstructor>::deserialize_depth(input, depth)?))),
            0xeb49081d => Ok(Self::RecentMeUrlChatInvite(Box::new(<crate::generated::types::RecentMeUrlChatInviteConstructor>::deserialize_depth(input, depth)?))),
            0xbc0a57dc => Ok(Self::RecentMeUrlStickerSet(Box::new(<crate::generated::types::RecentMeUrlStickerSetConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `RecentStory` type.
#[derive(Debug, Clone, PartialEq)]
pub enum RecentStory {
    /// `recentStory`.
    RecentStory(Box<crate::generated::types::RecentStoryConstructor>),
}
impl crate::Serialize for RecentStory {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::RecentStory(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::RecentStory(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for RecentStory {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x711d692d => Ok(Self::RecentStory(Box::new(<crate::generated::types::RecentStoryConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::RecentStory(Box::new(<crate::generated::types::RecentStoryConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `ReplyMarkup` type.
#[derive(Debug, Clone, PartialEq)]
pub enum ReplyMarkup {
    /// `replyKeyboardHide`.
    ReplyKeyboardHide(Box<crate::generated::types::ReplyKeyboardHideConstructor>),
    /// `replyKeyboardForceReply`.
    ReplyKeyboardForceReply(Box<crate::generated::types::ReplyKeyboardForceReplyConstructor>),
    /// `replyKeyboardMarkup`.
    ReplyKeyboardMarkup(Box<crate::generated::types::ReplyKeyboardMarkupConstructor>),
    /// `replyInlineMarkup`.
    ReplyInlineMarkup(Box<crate::generated::types::ReplyInlineMarkupConstructor>),
}
impl crate::Serialize for ReplyMarkup {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ReplyKeyboardHide(v) => v.serialize(out),
            Self::ReplyKeyboardForceReply(v) => v.serialize(out),
            Self::ReplyKeyboardMarkup(v) => v.serialize(out),
            Self::ReplyInlineMarkup(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ReplyMarkup {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xa03e5b85 => Ok(Self::ReplyKeyboardHide(Box::new(<crate::generated::types::ReplyKeyboardHideConstructor>::deserialize_depth(input, depth)?))),
            0x86b40b08 => Ok(Self::ReplyKeyboardForceReply(Box::new(<crate::generated::types::ReplyKeyboardForceReplyConstructor>::deserialize_depth(input, depth)?))),
            0x85dd99d1 => Ok(Self::ReplyKeyboardMarkup(Box::new(<crate::generated::types::ReplyKeyboardMarkupConstructor>::deserialize_depth(input, depth)?))),
            0x48a30254 => Ok(Self::ReplyInlineMarkup(Box::new(<crate::generated::types::ReplyInlineMarkupConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ReportReason` type.
#[derive(Debug, Clone, PartialEq)]
pub enum ReportReason {
    /// `inputReportReasonSpam`.
    InputReportReasonSpam(Box<crate::generated::types::InputReportReasonSpamConstructor>),
    /// `inputReportReasonViolence`.
    InputReportReasonViolence(Box<crate::generated::types::InputReportReasonViolenceConstructor>),
    /// `inputReportReasonPornography`.
    InputReportReasonPornography(Box<crate::generated::types::InputReportReasonPornographyConstructor>),
    /// `inputReportReasonChildAbuse`.
    InputReportReasonChildAbuse(Box<crate::generated::types::InputReportReasonChildAbuseConstructor>),
    /// `inputReportReasonOther`.
    InputReportReasonOther(Box<crate::generated::types::InputReportReasonOtherConstructor>),
    /// `inputReportReasonCopyright`.
    InputReportReasonCopyright(Box<crate::generated::types::InputReportReasonCopyrightConstructor>),
    /// `inputReportReasonGeoIrrelevant`.
    InputReportReasonGeoIrrelevant(Box<crate::generated::types::InputReportReasonGeoIrrelevantConstructor>),
    /// `inputReportReasonFake`.
    InputReportReasonFake(Box<crate::generated::types::InputReportReasonFakeConstructor>),
    /// `inputReportReasonIllegalDrugs`.
    InputReportReasonIllegalDrugs(Box<crate::generated::types::InputReportReasonIllegalDrugsConstructor>),
    /// `inputReportReasonPersonalDetails`.
    InputReportReasonPersonalDetails(Box<crate::generated::types::InputReportReasonPersonalDetailsConstructor>),
}
impl crate::Serialize for ReportReason {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::InputReportReasonSpam(v) => v.serialize(out),
            Self::InputReportReasonViolence(v) => v.serialize(out),
            Self::InputReportReasonPornography(v) => v.serialize(out),
            Self::InputReportReasonChildAbuse(v) => v.serialize(out),
            Self::InputReportReasonOther(v) => v.serialize(out),
            Self::InputReportReasonCopyright(v) => v.serialize(out),
            Self::InputReportReasonGeoIrrelevant(v) => v.serialize(out),
            Self::InputReportReasonFake(v) => v.serialize(out),
            Self::InputReportReasonIllegalDrugs(v) => v.serialize(out),
            Self::InputReportReasonPersonalDetails(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ReportReason {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x58dbcab8 => Ok(Self::InputReportReasonSpam(Box::new(<crate::generated::types::InputReportReasonSpamConstructor>::deserialize_depth(input, depth)?))),
            0x1e22c78d => Ok(Self::InputReportReasonViolence(Box::new(<crate::generated::types::InputReportReasonViolenceConstructor>::deserialize_depth(input, depth)?))),
            0x2e59d922 => Ok(Self::InputReportReasonPornography(Box::new(<crate::generated::types::InputReportReasonPornographyConstructor>::deserialize_depth(input, depth)?))),
            0xadf44ee3 => Ok(Self::InputReportReasonChildAbuse(Box::new(<crate::generated::types::InputReportReasonChildAbuseConstructor>::deserialize_depth(input, depth)?))),
            0xc1e4a2b1 => Ok(Self::InputReportReasonOther(Box::new(<crate::generated::types::InputReportReasonOtherConstructor>::deserialize_depth(input, depth)?))),
            0x9b89f93a => Ok(Self::InputReportReasonCopyright(Box::new(<crate::generated::types::InputReportReasonCopyrightConstructor>::deserialize_depth(input, depth)?))),
            0xdbd4feed => Ok(Self::InputReportReasonGeoIrrelevant(Box::new(<crate::generated::types::InputReportReasonGeoIrrelevantConstructor>::deserialize_depth(input, depth)?))),
            0xf5ddd6e7 => Ok(Self::InputReportReasonFake(Box::new(<crate::generated::types::InputReportReasonFakeConstructor>::deserialize_depth(input, depth)?))),
            0x0a8eb2be => Ok(Self::InputReportReasonIllegalDrugs(Box::new(<crate::generated::types::InputReportReasonIllegalDrugsConstructor>::deserialize_depth(input, depth)?))),
            0x9ec7863d => Ok(Self::InputReportReasonPersonalDetails(Box::new(<crate::generated::types::InputReportReasonPersonalDetailsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ReportResult` type.
#[derive(Debug, Clone, PartialEq)]
pub enum ReportResult {
    /// `reportResultChooseOption`.
    ReportResultChooseOption(Box<crate::generated::types::ReportResultChooseOptionConstructor>),
    /// `reportResultAddComment`.
    ReportResultAddComment(Box<crate::generated::types::ReportResultAddCommentConstructor>),
    /// `reportResultReported`.
    ReportResultReported(Box<crate::generated::types::ReportResultReportedConstructor>),
}
impl crate::Serialize for ReportResult {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ReportResultChooseOption(v) => v.serialize(out),
            Self::ReportResultAddComment(v) => v.serialize(out),
            Self::ReportResultReported(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for ReportResult {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xf0e4e0b6 => Ok(Self::ReportResultChooseOption(Box::new(<crate::generated::types::ReportResultChooseOptionConstructor>::deserialize_depth(input, depth)?))),
            0x6f09ac31 => Ok(Self::ReportResultAddComment(Box::new(<crate::generated::types::ReportResultAddCommentConstructor>::deserialize_depth(input, depth)?))),
            0x8db33c4b => Ok(Self::ReportResultReported(Box::new(<crate::generated::types::ReportResultReportedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `RequestPeerType` type.
#[derive(Debug, Clone, PartialEq)]
pub enum RequestPeerType {
    /// `requestPeerTypeUser`.
    RequestPeerTypeUser(Box<crate::generated::types::RequestPeerTypeUserConstructor>),
    /// `requestPeerTypeChat`.
    RequestPeerTypeChat(Box<crate::generated::types::RequestPeerTypeChatConstructor>),
    /// `requestPeerTypeBroadcast`.
    RequestPeerTypeBroadcast(Box<crate::generated::types::RequestPeerTypeBroadcastConstructor>),
    /// `requestPeerTypeCreateBot`.
    RequestPeerTypeCreateBot(Box<crate::generated::types::RequestPeerTypeCreateBotConstructor>),
}
impl crate::Serialize for RequestPeerType {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::RequestPeerTypeUser(v) => v.serialize(out),
            Self::RequestPeerTypeChat(v) => v.serialize(out),
            Self::RequestPeerTypeBroadcast(v) => v.serialize(out),
            Self::RequestPeerTypeCreateBot(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for RequestPeerType {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x5f3b8a00 => Ok(Self::RequestPeerTypeUser(Box::new(<crate::generated::types::RequestPeerTypeUserConstructor>::deserialize_depth(input, depth)?))),
            0xc9f06e1b => Ok(Self::RequestPeerTypeChat(Box::new(<crate::generated::types::RequestPeerTypeChatConstructor>::deserialize_depth(input, depth)?))),
            0x339bef6c => Ok(Self::RequestPeerTypeBroadcast(Box::new(<crate::generated::types::RequestPeerTypeBroadcastConstructor>::deserialize_depth(input, depth)?))),
            0x3e81e078 => Ok(Self::RequestPeerTypeCreateBot(Box::new(<crate::generated::types::RequestPeerTypeCreateBotConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `RequestedPeer` type.
#[derive(Debug, Clone, PartialEq)]
pub enum RequestedPeer {
    /// `requestedPeerUser`.
    RequestedPeerUser(Box<crate::generated::types::RequestedPeerUserConstructor>),
    /// `requestedPeerChat`.
    RequestedPeerChat(Box<crate::generated::types::RequestedPeerChatConstructor>),
    /// `requestedPeerChannel`.
    RequestedPeerChannel(Box<crate::generated::types::RequestedPeerChannelConstructor>),
}
impl crate::Serialize for RequestedPeer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::RequestedPeerUser(v) => v.serialize(out),
            Self::RequestedPeerChat(v) => v.serialize(out),
            Self::RequestedPeerChannel(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for RequestedPeer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xd62ff46a => Ok(Self::RequestedPeerUser(Box::new(<crate::generated::types::RequestedPeerUserConstructor>::deserialize_depth(input, depth)?))),
            0x7307544f => Ok(Self::RequestedPeerChat(Box::new(<crate::generated::types::RequestedPeerChatConstructor>::deserialize_depth(input, depth)?))),
            0x8ba403e4 => Ok(Self::RequestedPeerChannel(Box::new(<crate::generated::types::RequestedPeerChannelConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `RequirementToContact` type.
#[derive(Debug, Clone, PartialEq)]
pub enum RequirementToContact {
    /// `requirementToContactEmpty`.
    RequirementToContactEmpty(Box<crate::generated::types::RequirementToContactEmptyConstructor>),
    /// `requirementToContactPremium`.
    RequirementToContactPremium(Box<crate::generated::types::RequirementToContactPremiumConstructor>),
    /// `requirementToContactPaidMessages`.
    RequirementToContactPaidMessages(Box<crate::generated::types::RequirementToContactPaidMessagesConstructor>),
}
impl crate::Serialize for RequirementToContact {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::RequirementToContactEmpty(v) => v.serialize(out),
            Self::RequirementToContactPremium(v) => v.serialize(out),
            Self::RequirementToContactPaidMessages(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for RequirementToContact {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x050a9839 => Ok(Self::RequirementToContactEmpty(Box::new(<crate::generated::types::RequirementToContactEmptyConstructor>::deserialize_depth(input, depth)?))),
            0xe581e4e9 => Ok(Self::RequirementToContactPremium(Box::new(<crate::generated::types::RequirementToContactPremiumConstructor>::deserialize_depth(input, depth)?))),
            0xb4f67e93 => Ok(Self::RequirementToContactPaidMessages(Box::new(<crate::generated::types::RequirementToContactPaidMessagesConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `RestrictionReason` type.
#[derive(Debug, Clone, PartialEq)]
pub enum RestrictionReason {
    /// `restrictionReason`.
    RestrictionReason(Box<crate::generated::types::RestrictionReasonConstructor>),
}
impl crate::Serialize for RestrictionReason {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::RestrictionReason(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::RestrictionReason(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for RestrictionReason {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xd072acb4 => Ok(Self::RestrictionReason(Box::new(<crate::generated::types::RestrictionReasonConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::RestrictionReason(Box::new(<crate::generated::types::RestrictionReasonConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `RichText` type.
#[derive(Debug, Clone, PartialEq)]
pub enum RichText {
    /// `textEmpty`.
    TextEmpty(Box<crate::generated::types::TextEmptyConstructor>),
    /// `textPlain`.
    TextPlain(Box<crate::generated::types::TextPlainConstructor>),
    /// `textBold`.
    TextBold(Box<crate::generated::types::TextBoldConstructor>),
    /// `textItalic`.
    TextItalic(Box<crate::generated::types::TextItalicConstructor>),
    /// `textUnderline`.
    TextUnderline(Box<crate::generated::types::TextUnderlineConstructor>),
    /// `textStrike`.
    TextStrike(Box<crate::generated::types::TextStrikeConstructor>),
    /// `textFixed`.
    TextFixed(Box<crate::generated::types::TextFixedConstructor>),
    /// `textUrl`.
    TextUrl(Box<crate::generated::types::TextUrlConstructor>),
    /// `textEmail`.
    TextEmail(Box<crate::generated::types::TextEmailConstructor>),
    /// `textConcat`.
    TextConcat(Box<crate::generated::types::TextConcatConstructor>),
    /// `textSubscript`.
    TextSubscript(Box<crate::generated::types::TextSubscriptConstructor>),
    /// `textSuperscript`.
    TextSuperscript(Box<crate::generated::types::TextSuperscriptConstructor>),
    /// `textMarked`.
    TextMarked(Box<crate::generated::types::TextMarkedConstructor>),
    /// `textPhone`.
    TextPhone(Box<crate::generated::types::TextPhoneConstructor>),
    /// `textImage`.
    TextImage(Box<crate::generated::types::TextImageConstructor>),
    /// `textAnchor`.
    TextAnchor(Box<crate::generated::types::TextAnchorConstructor>),
}
impl crate::Serialize for RichText {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::TextEmpty(v) => v.serialize(out),
            Self::TextPlain(v) => v.serialize(out),
            Self::TextBold(v) => v.serialize(out),
            Self::TextItalic(v) => v.serialize(out),
            Self::TextUnderline(v) => v.serialize(out),
            Self::TextStrike(v) => v.serialize(out),
            Self::TextFixed(v) => v.serialize(out),
            Self::TextUrl(v) => v.serialize(out),
            Self::TextEmail(v) => v.serialize(out),
            Self::TextConcat(v) => v.serialize(out),
            Self::TextSubscript(v) => v.serialize(out),
            Self::TextSuperscript(v) => v.serialize(out),
            Self::TextMarked(v) => v.serialize(out),
            Self::TextPhone(v) => v.serialize(out),
            Self::TextImage(v) => v.serialize(out),
            Self::TextAnchor(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for RichText {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xdc3d824f => Ok(Self::TextEmpty(Box::new(<crate::generated::types::TextEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x744694e0 => Ok(Self::TextPlain(Box::new(<crate::generated::types::TextPlainConstructor>::deserialize_depth(input, depth)?))),
            0x6724abc4 => Ok(Self::TextBold(Box::new(<crate::generated::types::TextBoldConstructor>::deserialize_depth(input, depth)?))),
            0xd912a59c => Ok(Self::TextItalic(Box::new(<crate::generated::types::TextItalicConstructor>::deserialize_depth(input, depth)?))),
            0xc12622c4 => Ok(Self::TextUnderline(Box::new(<crate::generated::types::TextUnderlineConstructor>::deserialize_depth(input, depth)?))),
            0x9bf8bb95 => Ok(Self::TextStrike(Box::new(<crate::generated::types::TextStrikeConstructor>::deserialize_depth(input, depth)?))),
            0x6c3f19b9 => Ok(Self::TextFixed(Box::new(<crate::generated::types::TextFixedConstructor>::deserialize_depth(input, depth)?))),
            0x3c2884c1 => Ok(Self::TextUrl(Box::new(<crate::generated::types::TextUrlConstructor>::deserialize_depth(input, depth)?))),
            0xde5a0dd6 => Ok(Self::TextEmail(Box::new(<crate::generated::types::TextEmailConstructor>::deserialize_depth(input, depth)?))),
            0x7e6260d7 => Ok(Self::TextConcat(Box::new(<crate::generated::types::TextConcatConstructor>::deserialize_depth(input, depth)?))),
            0xed6a8504 => Ok(Self::TextSubscript(Box::new(<crate::generated::types::TextSubscriptConstructor>::deserialize_depth(input, depth)?))),
            0xc7fb5e01 => Ok(Self::TextSuperscript(Box::new(<crate::generated::types::TextSuperscriptConstructor>::deserialize_depth(input, depth)?))),
            0x034b8621 => Ok(Self::TextMarked(Box::new(<crate::generated::types::TextMarkedConstructor>::deserialize_depth(input, depth)?))),
            0x1ccb966a => Ok(Self::TextPhone(Box::new(<crate::generated::types::TextPhoneConstructor>::deserialize_depth(input, depth)?))),
            0x081ccf4f => Ok(Self::TextImage(Box::new(<crate::generated::types::TextImageConstructor>::deserialize_depth(input, depth)?))),
            0x35553762 => Ok(Self::TextAnchor(Box::new(<crate::generated::types::TextAnchorConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `SavedContact` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SavedContact {
    /// `savedPhoneContact`.
    SavedPhoneContact(Box<crate::generated::types::SavedPhoneContactConstructor>),
}
impl crate::Serialize for SavedContact {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SavedPhoneContact(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SavedPhoneContact(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SavedContact {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1142bd56 => Ok(Self::SavedPhoneContact(Box::new(<crate::generated::types::SavedPhoneContactConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SavedPhoneContact(Box::new(<crate::generated::types::SavedPhoneContactConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SavedDialog` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SavedDialog {
    /// `savedDialog`.
    SavedDialog(Box<crate::generated::types::SavedDialogConstructor>),
    /// `monoForumDialog`.
    MonoForumDialog(Box<crate::generated::types::MonoForumDialogConstructor>),
}
impl crate::Serialize for SavedDialog {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SavedDialog(v) => v.serialize(out),
            Self::MonoForumDialog(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for SavedDialog {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xbd87cb6c => Ok(Self::SavedDialog(Box::new(<crate::generated::types::SavedDialogConstructor>::deserialize_depth(input, depth)?))),
            0x64407ea7 => Ok(Self::MonoForumDialog(Box::new(<crate::generated::types::MonoForumDialogConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `SavedReactionTag` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SavedReactionTag {
    /// `savedReactionTag`.
    SavedReactionTag(Box<crate::generated::types::SavedReactionTagConstructor>),
}
impl crate::Serialize for SavedReactionTag {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SavedReactionTag(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SavedReactionTag(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SavedReactionTag {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xcb6ff828 => Ok(Self::SavedReactionTag(Box::new(<crate::generated::types::SavedReactionTagConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SavedReactionTag(Box::new(<crate::generated::types::SavedReactionTagConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SavedStarGift` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SavedStarGift {
    /// `savedStarGift`.
    SavedStarGift(Box<crate::generated::types::SavedStarGiftConstructor>),
}
impl crate::Serialize for SavedStarGift {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SavedStarGift(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SavedStarGift(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SavedStarGift {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x41df43fc => Ok(Self::SavedStarGift(Box::new(<crate::generated::types::SavedStarGiftConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SavedStarGift(Box::new(<crate::generated::types::SavedStarGiftConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SearchPostsFlood` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SearchPostsFlood {
    /// `searchPostsFlood`.
    SearchPostsFlood(Box<crate::generated::types::SearchPostsFloodConstructor>),
}
impl crate::Serialize for SearchPostsFlood {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SearchPostsFlood(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SearchPostsFlood(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SearchPostsFlood {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x3e0b5b6a => Ok(Self::SearchPostsFlood(Box::new(<crate::generated::types::SearchPostsFloodConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SearchPostsFlood(Box::new(<crate::generated::types::SearchPostsFloodConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SearchResultsCalendarPeriod` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SearchResultsCalendarPeriod {
    /// `searchResultsCalendarPeriod`.
    SearchResultsCalendarPeriod(Box<crate::generated::types::SearchResultsCalendarPeriodConstructor>),
}
impl crate::Serialize for SearchResultsCalendarPeriod {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SearchResultsCalendarPeriod(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SearchResultsCalendarPeriod(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SearchResultsCalendarPeriod {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc9b0539f => Ok(Self::SearchResultsCalendarPeriod(Box::new(<crate::generated::types::SearchResultsCalendarPeriodConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SearchResultsCalendarPeriod(Box::new(<crate::generated::types::SearchResultsCalendarPeriodConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SearchResultsPosition` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SearchResultsPosition {
    /// `searchResultPosition`.
    SearchResultPosition(Box<crate::generated::types::SearchResultPositionConstructor>),
}
impl crate::Serialize for SearchResultsPosition {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SearchResultPosition(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SearchResultPosition(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SearchResultsPosition {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x7f648b67 => Ok(Self::SearchResultPosition(Box::new(<crate::generated::types::SearchResultPositionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SearchResultPosition(Box::new(<crate::generated::types::SearchResultPositionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SecureCredentialsEncrypted` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SecureCredentialsEncrypted {
    /// `secureCredentialsEncrypted`.
    SecureCredentialsEncrypted(Box<crate::generated::types::SecureCredentialsEncryptedConstructor>),
}
impl crate::Serialize for SecureCredentialsEncrypted {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SecureCredentialsEncrypted(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SecureCredentialsEncrypted(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SecureCredentialsEncrypted {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x33f0ea47 => Ok(Self::SecureCredentialsEncrypted(Box::new(<crate::generated::types::SecureCredentialsEncryptedConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SecureCredentialsEncrypted(Box::new(<crate::generated::types::SecureCredentialsEncryptedConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SecureData` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SecureData {
    /// `secureData`.
    SecureData(Box<crate::generated::types::SecureDataConstructor>),
}
impl crate::Serialize for SecureData {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SecureData(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SecureData(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SecureData {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x8aeabec3 => Ok(Self::SecureData(Box::new(<crate::generated::types::SecureDataConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SecureData(Box::new(<crate::generated::types::SecureDataConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SecureFile` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SecureFile {
    /// `secureFileEmpty`.
    SecureFileEmpty(Box<crate::generated::types::SecureFileEmptyConstructor>),
    /// `secureFile`.
    SecureFile(Box<crate::generated::types::SecureFileConstructor>),
}
impl crate::Serialize for SecureFile {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SecureFileEmpty(v) => v.serialize(out),
            Self::SecureFile(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for SecureFile {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x64199744 => Ok(Self::SecureFileEmpty(Box::new(<crate::generated::types::SecureFileEmptyConstructor>::deserialize_depth(input, depth)?))),
            0x7d09c27e => Ok(Self::SecureFile(Box::new(<crate::generated::types::SecureFileConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `SecurePasswordKdfAlgo` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SecurePasswordKdfAlgo {
    /// `securePasswordKdfAlgoUnknown`.
    SecurePasswordKdfAlgoUnknown(Box<crate::generated::types::SecurePasswordKdfAlgoUnknownConstructor>),
    /// `securePasswordKdfAlgoPBKDF2HMACSHA512iter100000`.
    SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000(Box<crate::generated::types::SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000Constructor>),
    /// `securePasswordKdfAlgoSHA512`.
    SecurePasswordKdfAlgoSHA512(Box<crate::generated::types::SecurePasswordKdfAlgoSHA512Constructor>),
}
impl crate::Serialize for SecurePasswordKdfAlgo {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SecurePasswordKdfAlgoUnknown(v) => v.serialize(out),
            Self::SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000(v) => v.serialize(out),
            Self::SecurePasswordKdfAlgoSHA512(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for SecurePasswordKdfAlgo {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x004a8537 => Ok(Self::SecurePasswordKdfAlgoUnknown(Box::new(<crate::generated::types::SecurePasswordKdfAlgoUnknownConstructor>::deserialize_depth(input, depth)?))),
            0xbbf2dda0 => Ok(Self::SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000(Box::new(<crate::generated::types::SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000Constructor>::deserialize_depth(input, depth)?))),
            0x86471d92 => Ok(Self::SecurePasswordKdfAlgoSHA512(Box::new(<crate::generated::types::SecurePasswordKdfAlgoSHA512Constructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `SecurePlainData` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SecurePlainData {
    /// `securePlainPhone`.
    SecurePlainPhone(Box<crate::generated::types::SecurePlainPhoneConstructor>),
    /// `securePlainEmail`.
    SecurePlainEmail(Box<crate::generated::types::SecurePlainEmailConstructor>),
}
impl crate::Serialize for SecurePlainData {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SecurePlainPhone(v) => v.serialize(out),
            Self::SecurePlainEmail(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for SecurePlainData {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x7d6099dd => Ok(Self::SecurePlainPhone(Box::new(<crate::generated::types::SecurePlainPhoneConstructor>::deserialize_depth(input, depth)?))),
            0x21ec5a5f => Ok(Self::SecurePlainEmail(Box::new(<crate::generated::types::SecurePlainEmailConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `SecureRequiredType` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SecureRequiredType {
    /// `secureRequiredType`.
    SecureRequiredType(Box<crate::generated::types::SecureRequiredTypeConstructor>),
    /// `secureRequiredTypeOneOf`.
    SecureRequiredTypeOneOf(Box<crate::generated::types::SecureRequiredTypeOneOfConstructor>),
}
impl crate::Serialize for SecureRequiredType {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SecureRequiredType(v) => v.serialize(out),
            Self::SecureRequiredTypeOneOf(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for SecureRequiredType {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x829d99da => Ok(Self::SecureRequiredType(Box::new(<crate::generated::types::SecureRequiredTypeConstructor>::deserialize_depth(input, depth)?))),
            0x027477b4 => Ok(Self::SecureRequiredTypeOneOf(Box::new(<crate::generated::types::SecureRequiredTypeOneOfConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `SecureSecretSettings` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SecureSecretSettings {
    /// `secureSecretSettings`.
    SecureSecretSettings(Box<crate::generated::types::SecureSecretSettingsConstructor>),
}
impl crate::Serialize for SecureSecretSettings {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SecureSecretSettings(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SecureSecretSettings(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SecureSecretSettings {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x1527bcac => Ok(Self::SecureSecretSettings(Box::new(<crate::generated::types::SecureSecretSettingsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SecureSecretSettings(Box::new(<crate::generated::types::SecureSecretSettingsConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SecureValue` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SecureValue {
    /// `secureValue`.
    SecureValue(Box<crate::generated::types::SecureValueConstructor>),
}
impl crate::Serialize for SecureValue {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SecureValue(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SecureValue(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SecureValue {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x187fa0ca => Ok(Self::SecureValue(Box::new(<crate::generated::types::SecureValueConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SecureValue(Box::new(<crate::generated::types::SecureValueConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SecureValueError` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SecureValueError {
    /// `secureValueErrorData`.
    SecureValueErrorData(Box<crate::generated::types::SecureValueErrorDataConstructor>),
    /// `secureValueErrorFrontSide`.
    SecureValueErrorFrontSide(Box<crate::generated::types::SecureValueErrorFrontSideConstructor>),
    /// `secureValueErrorReverseSide`.
    SecureValueErrorReverseSide(Box<crate::generated::types::SecureValueErrorReverseSideConstructor>),
    /// `secureValueErrorSelfie`.
    SecureValueErrorSelfie(Box<crate::generated::types::SecureValueErrorSelfieConstructor>),
    /// `secureValueErrorFile`.
    SecureValueErrorFile(Box<crate::generated::types::SecureValueErrorFileConstructor>),
    /// `secureValueErrorFiles`.
    SecureValueErrorFiles(Box<crate::generated::types::SecureValueErrorFilesConstructor>),
    /// `secureValueError`.
    SecureValueError(Box<crate::generated::types::SecureValueErrorConstructor>),
    /// `secureValueErrorTranslationFile`.
    SecureValueErrorTranslationFile(Box<crate::generated::types::SecureValueErrorTranslationFileConstructor>),
    /// `secureValueErrorTranslationFiles`.
    SecureValueErrorTranslationFiles(Box<crate::generated::types::SecureValueErrorTranslationFilesConstructor>),
}
impl crate::Serialize for SecureValueError {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SecureValueErrorData(v) => v.serialize(out),
            Self::SecureValueErrorFrontSide(v) => v.serialize(out),
            Self::SecureValueErrorReverseSide(v) => v.serialize(out),
            Self::SecureValueErrorSelfie(v) => v.serialize(out),
            Self::SecureValueErrorFile(v) => v.serialize(out),
            Self::SecureValueErrorFiles(v) => v.serialize(out),
            Self::SecureValueError(v) => v.serialize(out),
            Self::SecureValueErrorTranslationFile(v) => v.serialize(out),
            Self::SecureValueErrorTranslationFiles(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for SecureValueError {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe8a40bd9 => Ok(Self::SecureValueErrorData(Box::new(<crate::generated::types::SecureValueErrorDataConstructor>::deserialize_depth(input, depth)?))),
            0x00be3dfa => Ok(Self::SecureValueErrorFrontSide(Box::new(<crate::generated::types::SecureValueErrorFrontSideConstructor>::deserialize_depth(input, depth)?))),
            0x868a2aa5 => Ok(Self::SecureValueErrorReverseSide(Box::new(<crate::generated::types::SecureValueErrorReverseSideConstructor>::deserialize_depth(input, depth)?))),
            0xe537ced6 => Ok(Self::SecureValueErrorSelfie(Box::new(<crate::generated::types::SecureValueErrorSelfieConstructor>::deserialize_depth(input, depth)?))),
            0x7a700873 => Ok(Self::SecureValueErrorFile(Box::new(<crate::generated::types::SecureValueErrorFileConstructor>::deserialize_depth(input, depth)?))),
            0x666220e9 => Ok(Self::SecureValueErrorFiles(Box::new(<crate::generated::types::SecureValueErrorFilesConstructor>::deserialize_depth(input, depth)?))),
            0x869d758f => Ok(Self::SecureValueError(Box::new(<crate::generated::types::SecureValueErrorConstructor>::deserialize_depth(input, depth)?))),
            0xa1144770 => Ok(Self::SecureValueErrorTranslationFile(Box::new(<crate::generated::types::SecureValueErrorTranslationFileConstructor>::deserialize_depth(input, depth)?))),
            0x34636dd8 => Ok(Self::SecureValueErrorTranslationFiles(Box::new(<crate::generated::types::SecureValueErrorTranslationFilesConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `SecureValueHash` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SecureValueHash {
    /// `secureValueHash`.
    SecureValueHash(Box<crate::generated::types::SecureValueHashConstructor>),
}
impl crate::Serialize for SecureValueHash {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SecureValueHash(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SecureValueHash(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SecureValueHash {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xed1ecdb0 => Ok(Self::SecureValueHash(Box::new(<crate::generated::types::SecureValueHashConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SecureValueHash(Box::new(<crate::generated::types::SecureValueHashConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SecureValueType` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SecureValueType {
    /// `secureValueTypePersonalDetails`.
    SecureValueTypePersonalDetails(Box<crate::generated::types::SecureValueTypePersonalDetailsConstructor>),
    /// `secureValueTypePassport`.
    SecureValueTypePassport(Box<crate::generated::types::SecureValueTypePassportConstructor>),
    /// `secureValueTypeDriverLicense`.
    SecureValueTypeDriverLicense(Box<crate::generated::types::SecureValueTypeDriverLicenseConstructor>),
    /// `secureValueTypeIdentityCard`.
    SecureValueTypeIdentityCard(Box<crate::generated::types::SecureValueTypeIdentityCardConstructor>),
    /// `secureValueTypeInternalPassport`.
    SecureValueTypeInternalPassport(Box<crate::generated::types::SecureValueTypeInternalPassportConstructor>),
    /// `secureValueTypeAddress`.
    SecureValueTypeAddress(Box<crate::generated::types::SecureValueTypeAddressConstructor>),
    /// `secureValueTypeUtilityBill`.
    SecureValueTypeUtilityBill(Box<crate::generated::types::SecureValueTypeUtilityBillConstructor>),
    /// `secureValueTypeBankStatement`.
    SecureValueTypeBankStatement(Box<crate::generated::types::SecureValueTypeBankStatementConstructor>),
    /// `secureValueTypeRentalAgreement`.
    SecureValueTypeRentalAgreement(Box<crate::generated::types::SecureValueTypeRentalAgreementConstructor>),
    /// `secureValueTypePassportRegistration`.
    SecureValueTypePassportRegistration(Box<crate::generated::types::SecureValueTypePassportRegistrationConstructor>),
    /// `secureValueTypeTemporaryRegistration`.
    SecureValueTypeTemporaryRegistration(Box<crate::generated::types::SecureValueTypeTemporaryRegistrationConstructor>),
    /// `secureValueTypePhone`.
    SecureValueTypePhone(Box<crate::generated::types::SecureValueTypePhoneConstructor>),
    /// `secureValueTypeEmail`.
    SecureValueTypeEmail(Box<crate::generated::types::SecureValueTypeEmailConstructor>),
}
impl crate::Serialize for SecureValueType {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SecureValueTypePersonalDetails(v) => v.serialize(out),
            Self::SecureValueTypePassport(v) => v.serialize(out),
            Self::SecureValueTypeDriverLicense(v) => v.serialize(out),
            Self::SecureValueTypeIdentityCard(v) => v.serialize(out),
            Self::SecureValueTypeInternalPassport(v) => v.serialize(out),
            Self::SecureValueTypeAddress(v) => v.serialize(out),
            Self::SecureValueTypeUtilityBill(v) => v.serialize(out),
            Self::SecureValueTypeBankStatement(v) => v.serialize(out),
            Self::SecureValueTypeRentalAgreement(v) => v.serialize(out),
            Self::SecureValueTypePassportRegistration(v) => v.serialize(out),
            Self::SecureValueTypeTemporaryRegistration(v) => v.serialize(out),
            Self::SecureValueTypePhone(v) => v.serialize(out),
            Self::SecureValueTypeEmail(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for SecureValueType {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x9d2a81e3 => Ok(Self::SecureValueTypePersonalDetails(Box::new(<crate::generated::types::SecureValueTypePersonalDetailsConstructor>::deserialize_depth(input, depth)?))),
            0x3dac6a00 => Ok(Self::SecureValueTypePassport(Box::new(<crate::generated::types::SecureValueTypePassportConstructor>::deserialize_depth(input, depth)?))),
            0x06e425c4 => Ok(Self::SecureValueTypeDriverLicense(Box::new(<crate::generated::types::SecureValueTypeDriverLicenseConstructor>::deserialize_depth(input, depth)?))),
            0xa0d0744b => Ok(Self::SecureValueTypeIdentityCard(Box::new(<crate::generated::types::SecureValueTypeIdentityCardConstructor>::deserialize_depth(input, depth)?))),
            0x99a48f23 => Ok(Self::SecureValueTypeInternalPassport(Box::new(<crate::generated::types::SecureValueTypeInternalPassportConstructor>::deserialize_depth(input, depth)?))),
            0xcbe31e26 => Ok(Self::SecureValueTypeAddress(Box::new(<crate::generated::types::SecureValueTypeAddressConstructor>::deserialize_depth(input, depth)?))),
            0xfc36954e => Ok(Self::SecureValueTypeUtilityBill(Box::new(<crate::generated::types::SecureValueTypeUtilityBillConstructor>::deserialize_depth(input, depth)?))),
            0x89137c0d => Ok(Self::SecureValueTypeBankStatement(Box::new(<crate::generated::types::SecureValueTypeBankStatementConstructor>::deserialize_depth(input, depth)?))),
            0x8b883488 => Ok(Self::SecureValueTypeRentalAgreement(Box::new(<crate::generated::types::SecureValueTypeRentalAgreementConstructor>::deserialize_depth(input, depth)?))),
            0x99e3806a => Ok(Self::SecureValueTypePassportRegistration(Box::new(<crate::generated::types::SecureValueTypePassportRegistrationConstructor>::deserialize_depth(input, depth)?))),
            0xea02ec33 => Ok(Self::SecureValueTypeTemporaryRegistration(Box::new(<crate::generated::types::SecureValueTypeTemporaryRegistrationConstructor>::deserialize_depth(input, depth)?))),
            0xb320aadb => Ok(Self::SecureValueTypePhone(Box::new(<crate::generated::types::SecureValueTypePhoneConstructor>::deserialize_depth(input, depth)?))),
            0x8e3ca7ee => Ok(Self::SecureValueTypeEmail(Box::new(<crate::generated::types::SecureValueTypeEmailConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `SendAsPeer` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SendAsPeer {
    /// `sendAsPeer`.
    SendAsPeer(Box<crate::generated::types::SendAsPeerConstructor>),
}
impl crate::Serialize for SendAsPeer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SendAsPeer(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SendAsPeer(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SendAsPeer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb81c7034 => Ok(Self::SendAsPeer(Box::new(<crate::generated::types::SendAsPeerConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SendAsPeer(Box::new(<crate::generated::types::SendAsPeerConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SendMessageAction` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SendMessageAction {
    /// `sendMessageTypingAction`.
    SendMessageTypingAction(Box<crate::generated::types::SendMessageTypingActionConstructor>),
    /// `sendMessageCancelAction`.
    SendMessageCancelAction(Box<crate::generated::types::SendMessageCancelActionConstructor>),
    /// `sendMessageRecordVideoAction`.
    SendMessageRecordVideoAction(Box<crate::generated::types::SendMessageRecordVideoActionConstructor>),
    /// `sendMessageUploadVideoAction`.
    SendMessageUploadVideoAction(Box<crate::generated::types::SendMessageUploadVideoActionConstructor>),
    /// `sendMessageRecordAudioAction`.
    SendMessageRecordAudioAction(Box<crate::generated::types::SendMessageRecordAudioActionConstructor>),
    /// `sendMessageUploadAudioAction`.
    SendMessageUploadAudioAction(Box<crate::generated::types::SendMessageUploadAudioActionConstructor>),
    /// `sendMessageUploadPhotoAction`.
    SendMessageUploadPhotoAction(Box<crate::generated::types::SendMessageUploadPhotoActionConstructor>),
    /// `sendMessageUploadDocumentAction`.
    SendMessageUploadDocumentAction(Box<crate::generated::types::SendMessageUploadDocumentActionConstructor>),
    /// `sendMessageGeoLocationAction`.
    SendMessageGeoLocationAction(Box<crate::generated::types::SendMessageGeoLocationActionConstructor>),
    /// `sendMessageChooseContactAction`.
    SendMessageChooseContactAction(Box<crate::generated::types::SendMessageChooseContactActionConstructor>),
    /// `sendMessageGamePlayAction`.
    SendMessageGamePlayAction(Box<crate::generated::types::SendMessageGamePlayActionConstructor>),
    /// `sendMessageRecordRoundAction`.
    SendMessageRecordRoundAction(Box<crate::generated::types::SendMessageRecordRoundActionConstructor>),
    /// `sendMessageUploadRoundAction`.
    SendMessageUploadRoundAction(Box<crate::generated::types::SendMessageUploadRoundActionConstructor>),
    /// `speakingInGroupCallAction`.
    SpeakingInGroupCallAction(Box<crate::generated::types::SpeakingInGroupCallActionConstructor>),
    /// `sendMessageHistoryImportAction`.
    SendMessageHistoryImportAction(Box<crate::generated::types::SendMessageHistoryImportActionConstructor>),
    /// `sendMessageChooseStickerAction`.
    SendMessageChooseStickerAction(Box<crate::generated::types::SendMessageChooseStickerActionConstructor>),
    /// `sendMessageEmojiInteraction`.
    SendMessageEmojiInteraction(Box<crate::generated::types::SendMessageEmojiInteractionConstructor>),
    /// `sendMessageEmojiInteractionSeen`.
    SendMessageEmojiInteractionSeen(Box<crate::generated::types::SendMessageEmojiInteractionSeenConstructor>),
    /// `sendMessageTextDraftAction`.
    SendMessageTextDraftAction(Box<crate::generated::types::SendMessageTextDraftActionConstructor>),
}
impl crate::Serialize for SendMessageAction {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SendMessageTypingAction(v) => v.serialize(out),
            Self::SendMessageCancelAction(v) => v.serialize(out),
            Self::SendMessageRecordVideoAction(v) => v.serialize(out),
            Self::SendMessageUploadVideoAction(v) => v.serialize(out),
            Self::SendMessageRecordAudioAction(v) => v.serialize(out),
            Self::SendMessageUploadAudioAction(v) => v.serialize(out),
            Self::SendMessageUploadPhotoAction(v) => v.serialize(out),
            Self::SendMessageUploadDocumentAction(v) => v.serialize(out),
            Self::SendMessageGeoLocationAction(v) => v.serialize(out),
            Self::SendMessageChooseContactAction(v) => v.serialize(out),
            Self::SendMessageGamePlayAction(v) => v.serialize(out),
            Self::SendMessageRecordRoundAction(v) => v.serialize(out),
            Self::SendMessageUploadRoundAction(v) => v.serialize(out),
            Self::SpeakingInGroupCallAction(v) => v.serialize(out),
            Self::SendMessageHistoryImportAction(v) => v.serialize(out),
            Self::SendMessageChooseStickerAction(v) => v.serialize(out),
            Self::SendMessageEmojiInteraction(v) => v.serialize(out),
            Self::SendMessageEmojiInteractionSeen(v) => v.serialize(out),
            Self::SendMessageTextDraftAction(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for SendMessageAction {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x16bf744e => Ok(Self::SendMessageTypingAction(Box::new(<crate::generated::types::SendMessageTypingActionConstructor>::deserialize_depth(input, depth)?))),
            0xfd5ec8f5 => Ok(Self::SendMessageCancelAction(Box::new(<crate::generated::types::SendMessageCancelActionConstructor>::deserialize_depth(input, depth)?))),
            0xa187d66f => Ok(Self::SendMessageRecordVideoAction(Box::new(<crate::generated::types::SendMessageRecordVideoActionConstructor>::deserialize_depth(input, depth)?))),
            0xe9763aec => Ok(Self::SendMessageUploadVideoAction(Box::new(<crate::generated::types::SendMessageUploadVideoActionConstructor>::deserialize_depth(input, depth)?))),
            0xd52f73f7 => Ok(Self::SendMessageRecordAudioAction(Box::new(<crate::generated::types::SendMessageRecordAudioActionConstructor>::deserialize_depth(input, depth)?))),
            0xf351d7ab => Ok(Self::SendMessageUploadAudioAction(Box::new(<crate::generated::types::SendMessageUploadAudioActionConstructor>::deserialize_depth(input, depth)?))),
            0xd1d34a26 => Ok(Self::SendMessageUploadPhotoAction(Box::new(<crate::generated::types::SendMessageUploadPhotoActionConstructor>::deserialize_depth(input, depth)?))),
            0xaa0cd9e4 => Ok(Self::SendMessageUploadDocumentAction(Box::new(<crate::generated::types::SendMessageUploadDocumentActionConstructor>::deserialize_depth(input, depth)?))),
            0x176f8ba1 => Ok(Self::SendMessageGeoLocationAction(Box::new(<crate::generated::types::SendMessageGeoLocationActionConstructor>::deserialize_depth(input, depth)?))),
            0x628cbc6f => Ok(Self::SendMessageChooseContactAction(Box::new(<crate::generated::types::SendMessageChooseContactActionConstructor>::deserialize_depth(input, depth)?))),
            0xdd6a8f48 => Ok(Self::SendMessageGamePlayAction(Box::new(<crate::generated::types::SendMessageGamePlayActionConstructor>::deserialize_depth(input, depth)?))),
            0x88f27fbc => Ok(Self::SendMessageRecordRoundAction(Box::new(<crate::generated::types::SendMessageRecordRoundActionConstructor>::deserialize_depth(input, depth)?))),
            0x243e1c66 => Ok(Self::SendMessageUploadRoundAction(Box::new(<crate::generated::types::SendMessageUploadRoundActionConstructor>::deserialize_depth(input, depth)?))),
            0xd92c2285 => Ok(Self::SpeakingInGroupCallAction(Box::new(<crate::generated::types::SpeakingInGroupCallActionConstructor>::deserialize_depth(input, depth)?))),
            0xdbda9246 => Ok(Self::SendMessageHistoryImportAction(Box::new(<crate::generated::types::SendMessageHistoryImportActionConstructor>::deserialize_depth(input, depth)?))),
            0xb05ac6b1 => Ok(Self::SendMessageChooseStickerAction(Box::new(<crate::generated::types::SendMessageChooseStickerActionConstructor>::deserialize_depth(input, depth)?))),
            0x25972bcb => Ok(Self::SendMessageEmojiInteraction(Box::new(<crate::generated::types::SendMessageEmojiInteractionConstructor>::deserialize_depth(input, depth)?))),
            0xb665902e => Ok(Self::SendMessageEmojiInteractionSeen(Box::new(<crate::generated::types::SendMessageEmojiInteractionSeenConstructor>::deserialize_depth(input, depth)?))),
            0x376d975c => Ok(Self::SendMessageTextDraftAction(Box::new(<crate::generated::types::SendMessageTextDraftActionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `ShippingOption` type.
#[derive(Debug, Clone, PartialEq)]
pub enum ShippingOption {
    /// `shippingOption`.
    ShippingOption(Box<crate::generated::types::ShippingOptionConstructor>),
}
impl crate::Serialize for ShippingOption {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::ShippingOption(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::ShippingOption(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for ShippingOption {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xb6213cdf => Ok(Self::ShippingOption(Box::new(<crate::generated::types::ShippingOptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::ShippingOption(Box::new(<crate::generated::types::ShippingOptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SmsJob` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SmsJob {
    /// `smsJob`.
    SmsJob(Box<crate::generated::types::SmsJobConstructor>),
}
impl crate::Serialize for SmsJob {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SmsJob(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SmsJob(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SmsJob {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xe6a1eeb8 => Ok(Self::SmsJob(Box::new(<crate::generated::types::SmsJobConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SmsJob(Box::new(<crate::generated::types::SmsJobConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SponsoredMessage` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SponsoredMessage {
    /// `sponsoredMessage`.
    SponsoredMessage(Box<crate::generated::types::SponsoredMessageConstructor>),
}
impl crate::Serialize for SponsoredMessage {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SponsoredMessage(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SponsoredMessage(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SponsoredMessage {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x7dbf8673 => Ok(Self::SponsoredMessage(Box::new(<crate::generated::types::SponsoredMessageConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SponsoredMessage(Box::new(<crate::generated::types::SponsoredMessageConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SponsoredMessageReportOption` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SponsoredMessageReportOption {
    /// `sponsoredMessageReportOption`.
    SponsoredMessageReportOption(Box<crate::generated::types::SponsoredMessageReportOptionConstructor>),
}
impl crate::Serialize for SponsoredMessageReportOption {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SponsoredMessageReportOption(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SponsoredMessageReportOption(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SponsoredMessageReportOption {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x430d3150 => Ok(Self::SponsoredMessageReportOption(Box::new(<crate::generated::types::SponsoredMessageReportOptionConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SponsoredMessageReportOption(Box::new(<crate::generated::types::SponsoredMessageReportOptionConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `SponsoredPeer` type.
#[derive(Debug, Clone, PartialEq)]
pub enum SponsoredPeer {
    /// `sponsoredPeer`.
    SponsoredPeer(Box<crate::generated::types::SponsoredPeerConstructor>),
}
impl crate::Serialize for SponsoredPeer {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::SponsoredPeer(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::SponsoredPeer(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for SponsoredPeer {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xc69708d3 => Ok(Self::SponsoredPeer(Box::new(<crate::generated::types::SponsoredPeerConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::SponsoredPeer(Box::new(<crate::generated::types::SponsoredPeerConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarGift` type.
#[derive(Debug, Clone, PartialEq)]
pub enum StarGift {
    /// `starGift`.
    StarGift(Box<crate::generated::types::StarGiftConstructor>),
    /// `starGiftUnique`.
    StarGiftUnique(Box<crate::generated::types::StarGiftUniqueConstructor>),
}
impl crate::Serialize for StarGift {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGift(v) => v.serialize(out),
            Self::StarGiftUnique(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StarGift {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x313a9547 => Ok(Self::StarGift(Box::new(<crate::generated::types::StarGiftConstructor>::deserialize_depth(input, depth)?))),
            0x85f0a9cd => Ok(Self::StarGiftUnique(Box::new(<crate::generated::types::StarGiftUniqueConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StarGiftActiveAuctionState` type.
#[derive(Debug, Clone, PartialEq)]
pub enum StarGiftActiveAuctionState {
    /// `starGiftActiveAuctionState`.
    StarGiftActiveAuctionState(Box<crate::generated::types::StarGiftActiveAuctionStateConstructor>),
}
impl crate::Serialize for StarGiftActiveAuctionState {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftActiveAuctionState(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarGiftActiveAuctionState(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarGiftActiveAuctionState {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0xd31bc45d => Ok(Self::StarGiftActiveAuctionState(Box::new(<crate::generated::types::StarGiftActiveAuctionStateConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarGiftActiveAuctionState(Box::new(<crate::generated::types::StarGiftActiveAuctionStateConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarGiftAttribute` type.
#[derive(Debug, Clone, PartialEq)]
pub enum StarGiftAttribute {
    /// `starGiftAttributeModel`.
    StarGiftAttributeModel(Box<crate::generated::types::StarGiftAttributeModelConstructor>),
    /// `starGiftAttributePattern`.
    StarGiftAttributePattern(Box<crate::generated::types::StarGiftAttributePatternConstructor>),
    /// `starGiftAttributeBackdrop`.
    StarGiftAttributeBackdrop(Box<crate::generated::types::StarGiftAttributeBackdropConstructor>),
    /// `starGiftAttributeOriginalDetails`.
    StarGiftAttributeOriginalDetails(Box<crate::generated::types::StarGiftAttributeOriginalDetailsConstructor>),
}
impl crate::Serialize for StarGiftAttribute {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftAttributeModel(v) => v.serialize(out),
            Self::StarGiftAttributePattern(v) => v.serialize(out),
            Self::StarGiftAttributeBackdrop(v) => v.serialize(out),
            Self::StarGiftAttributeOriginalDetails(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StarGiftAttribute {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x565251e2 => Ok(Self::StarGiftAttributeModel(Box::new(<crate::generated::types::StarGiftAttributeModelConstructor>::deserialize_depth(input, depth)?))),
            0x4e7085ea => Ok(Self::StarGiftAttributePattern(Box::new(<crate::generated::types::StarGiftAttributePatternConstructor>::deserialize_depth(input, depth)?))),
            0x9f2504e4 => Ok(Self::StarGiftAttributeBackdrop(Box::new(<crate::generated::types::StarGiftAttributeBackdropConstructor>::deserialize_depth(input, depth)?))),
            0xe0bff26c => Ok(Self::StarGiftAttributeOriginalDetails(Box::new(<crate::generated::types::StarGiftAttributeOriginalDetailsConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StarGiftAttributeCounter` type.
#[derive(Debug, Clone, PartialEq)]
pub enum StarGiftAttributeCounter {
    /// `starGiftAttributeCounter`.
    StarGiftAttributeCounter(Box<crate::generated::types::StarGiftAttributeCounterConstructor>),
}
impl crate::Serialize for StarGiftAttributeCounter {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftAttributeCounter(v) => v.serialize(out),
        }
    }
    fn serialize_bare(&self, out: &mut crate::BytesMut) {
        match self { Self::StarGiftAttributeCounter(v) => v.serialize_bare(out) }
    }
}
impl crate::Deserialize for StarGiftAttributeCounter {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x2eb1b658 => Ok(Self::StarGiftAttributeCounter(Box::new(<crate::generated::types::StarGiftAttributeCounterConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        Ok(Self::StarGiftAttributeCounter(Box::new(<crate::generated::types::StarGiftAttributeCounterConstructor>::deserialize_bare(input, depth)?)))
    }
}
/// `StarGiftAttributeId` type.
#[derive(Debug, Clone, PartialEq)]
pub enum StarGiftAttributeId {
    /// `starGiftAttributeIdModel`.
    StarGiftAttributeIdModel(Box<crate::generated::types::StarGiftAttributeIdModelConstructor>),
    /// `starGiftAttributeIdPattern`.
    StarGiftAttributeIdPattern(Box<crate::generated::types::StarGiftAttributeIdPatternConstructor>),
    /// `starGiftAttributeIdBackdrop`.
    StarGiftAttributeIdBackdrop(Box<crate::generated::types::StarGiftAttributeIdBackdropConstructor>),
}
impl crate::Serialize for StarGiftAttributeId {
    fn serialize(&self, out: &mut crate::BytesMut) {
        match self {
            Self::StarGiftAttributeIdModel(v) => v.serialize(out),
            Self::StarGiftAttributeIdPattern(v) => v.serialize(out),
            Self::StarGiftAttributeIdBackdrop(v) => v.serialize(out),
        }
    }
}
impl crate::Deserialize for StarGiftAttributeId {
    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {
        let depth = crate::check_depth(depth)?;
        let mut peek = *input;
        let id = crate::read_id(&mut peek)?;
        match id {
            0x48aaae3c => Ok(Self::StarGiftAttributeIdModel(Box::new(<crate::generated::types::StarGiftAttributeIdModelConstructor>::deserialize_depth(input, depth)?))),
            0x4a162433 => Ok(Self::StarGiftAttributeIdPattern(Box::new(<crate::generated::types::StarGiftAttributeIdPatternConstructor>::deserialize_depth(input, depth)?))),
            0x1f01c757 => Ok(Self::StarGiftAttributeIdBackdrop(Box::new(<crate::generated::types::StarGiftAttributeIdBackdropConstructor>::deserialize_depth(input, depth)?))),
            other => Err(crate::Error::UnknownConstructor(other)),
        }
    }
}
/// `StarGiftAttributeRarity` type.
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarGiftAuctionAcquiredGift {
    /// `starGiftAuctionAcquiredGift`.
    StarGiftAuctionAcquiredGift(Box<crate::generated::types::StarGiftAuctionAcquiredGiftConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarGiftAuctionRound {
    /// `starGiftAuctionRound`.
    StarGiftAuctionRound(Box<crate::generated::types::StarGiftAuctionRoundConstructor>),
    /// `starGiftAuctionRoundExtendable`.
    StarGiftAuctionRoundExtendable(Box<crate::generated::types::StarGiftAuctionRoundExtendableConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarGiftAuctionState {
    /// `starGiftAuctionStateNotModified`.
    StarGiftAuctionStateNotModified(Box<crate::generated::types::StarGiftAuctionStateNotModifiedConstructor>),
    /// `starGiftAuctionState`.
    StarGiftAuctionState(Box<crate::generated::types::StarGiftAuctionStateConstructor>),
    /// `starGiftAuctionStateFinished`.
    StarGiftAuctionStateFinished(Box<crate::generated::types::StarGiftAuctionStateFinishedConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarGiftAuctionUserState {
    /// `starGiftAuctionUserState`.
    StarGiftAuctionUserState(Box<crate::generated::types::StarGiftAuctionUserStateConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarGiftBackground {
    /// `starGiftBackground`.
    StarGiftBackground(Box<crate::generated::types::StarGiftBackgroundConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarGiftCollection {
    /// `starGiftCollection`.
    StarGiftCollection(Box<crate::generated::types::StarGiftCollectionConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarGiftUpgradePrice {
    /// `starGiftUpgradePrice`.
    StarGiftUpgradePrice(Box<crate::generated::types::StarGiftUpgradePriceConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarRefProgram {
    /// `starRefProgram`.
    StarRefProgram(Box<crate::generated::types::StarRefProgramConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarsAmount {
    /// `starsAmount`.
    StarsAmount(Box<crate::generated::types::StarsAmountConstructor>),
    /// `starsTonAmount`.
    StarsTonAmount(Box<crate::generated::types::StarsTonAmountConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarsGiftOption {
    /// `starsGiftOption`.
    StarsGiftOption(Box<crate::generated::types::StarsGiftOptionConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarsGiveawayOption {
    /// `starsGiveawayOption`.
    StarsGiveawayOption(Box<crate::generated::types::StarsGiveawayOptionConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarsGiveawayWinnersOption {
    /// `starsGiveawayWinnersOption`.
    StarsGiveawayWinnersOption(Box<crate::generated::types::StarsGiveawayWinnersOptionConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarsRating {
    /// `starsRating`.
    StarsRating(Box<crate::generated::types::StarsRatingConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarsRevenueStatus {
    /// `starsRevenueStatus`.
    StarsRevenueStatus(Box<crate::generated::types::StarsRevenueStatusConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarsSubscription {
    /// `starsSubscription`.
    StarsSubscription(Box<crate::generated::types::StarsSubscriptionConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarsSubscriptionPricing {
    /// `starsSubscriptionPricing`.
    StarsSubscriptionPricing(Box<crate::generated::types::StarsSubscriptionPricingConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarsTopupOption {
    /// `starsTopupOption`.
    StarsTopupOption(Box<crate::generated::types::StarsTopupOptionConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StarsTransaction {
    /// `starsTransaction`.
    StarsTransaction(Box<crate::generated::types::StarsTransactionConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub enum StatsAbsValueAndPrev {
    /// `statsAbsValueAndPrev`.
    StatsAbsValueAndPrev(Box<crate::generated::types::StatsAbsValueAndPrevConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StatsDateRangeDays {
    /// `statsDateRangeDays`.
    StatsDateRangeDays(Box<crate::generated::types::StatsDateRangeDaysConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StatsGraph {
    /// `statsGraphAsync`.
    StatsGraphAsync(Box<crate::generated::types::StatsGraphAsyncConstructor>),
    /// `statsGraphError`.
    StatsGraphError(Box<crate::generated::types::StatsGraphErrorConstructor>),
    /// `statsGraph`.
    StatsGraph(Box<crate::generated::types::StatsGraphConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StatsGroupTopAdmin {
    /// `statsGroupTopAdmin`.
    StatsGroupTopAdmin(Box<crate::generated::types::StatsGroupTopAdminConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StatsGroupTopInviter {
    /// `statsGroupTopInviter`.
    StatsGroupTopInviter(Box<crate::generated::types::StatsGroupTopInviterConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StatsGroupTopPoster {
    /// `statsGroupTopPoster`.
    StatsGroupTopPoster(Box<crate::generated::types::StatsGroupTopPosterConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StatsPercentValue {
    /// `statsPercentValue`.
    StatsPercentValue(Box<crate::generated::types::StatsPercentValueConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StatsURL {
    /// `statsURL`.
    StatsURL(Box<crate::generated::types::StatsURLConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StickerKeyword {
    /// `stickerKeyword`.
    StickerKeyword(Box<crate::generated::types::StickerKeywordConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StickerPack {
    /// `stickerPack`.
    StickerPack(Box<crate::generated::types::StickerPackConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StickerSet {
    /// `stickerSet`.
    StickerSet(Box<crate::generated::types::StickerSetConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub enum StoriesStealthMode {
    /// `storiesStealthMode`.
    StoriesStealthMode(Box<crate::generated::types::StoriesStealthModeConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StoryAlbum {
    /// `storyAlbum`.
    StoryAlbum(Box<crate::generated::types::StoryAlbumConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StoryFwdHeader {
    /// `storyFwdHeader`.
    StoryFwdHeader(Box<crate::generated::types::StoryFwdHeaderConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StoryItem {
    /// `storyItemDeleted`.
    StoryItemDeleted(Box<crate::generated::types::StoryItemDeletedConstructor>),
    /// `storyItemSkipped`.
    StoryItemSkipped(Box<crate::generated::types::StoryItemSkippedConstructor>),
    /// `storyItem`.
    StoryItem(Box<crate::generated::types::StoryItemConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StoryReaction {
    /// `storyReaction`.
    StoryReaction(Box<crate::generated::types::StoryReactionConstructor>),
    /// `storyReactionPublicForward`.
    StoryReactionPublicForward(Box<crate::generated::types::StoryReactionPublicForwardConstructor>),
    /// `storyReactionPublicRepost`.
    StoryReactionPublicRepost(Box<crate::generated::types::StoryReactionPublicRepostConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StoryView {
    /// `storyView`.
    StoryView(Box<crate::generated::types::StoryViewConstructor>),
    /// `storyViewPublicForward`.
    StoryViewPublicForward(Box<crate::generated::types::StoryViewPublicForwardConstructor>),
    /// `storyViewPublicRepost`.
    StoryViewPublicRepost(Box<crate::generated::types::StoryViewPublicRepostConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum StoryViews {
    /// `storyViews`.
    StoryViews(Box<crate::generated::types::StoryViewsConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum SuggestedPost {
    /// `suggestedPost`.
    SuggestedPost(Box<crate::generated::types::SuggestedPostConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum TextWithEntities {
    /// `textWithEntities`.
    TextWithEntities(Box<crate::generated::types::TextWithEntitiesConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum Theme {
    /// `theme`.
    Theme(Box<crate::generated::types::ThemeConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum ThemeSettings {
    /// `themeSettings`.
    ThemeSettings(Box<crate::generated::types::ThemeSettingsConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum Timezone {
    /// `timezone`.
    Timezone(Box<crate::generated::types::TimezoneConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum TodoCompletion {
    /// `todoCompletion`.
    TodoCompletion(Box<crate::generated::types::TodoCompletionConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum TodoItem {
    /// `todoItem`.
    TodoItem(Box<crate::generated::types::TodoItemConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum TodoList {
    /// `todoList`.
    TodoList(Box<crate::generated::types::TodoListConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum TopPeer {
    /// `topPeer`.
    TopPeer(Box<crate::generated::types::TopPeerConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub enum TopPeerCategoryPeers {
    /// `topPeerCategoryPeers`.
    TopPeerCategoryPeers(Box<crate::generated::types::TopPeerCategoryPeersConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum True {
    /// `true`.
    True(Box<crate::generated::types::TrueConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub enum UrlAuthResult {
    /// `urlAuthResultRequest`.
    UrlAuthResultRequest(Box<crate::generated::types::UrlAuthResultRequestConstructor>),
    /// `urlAuthResultAccepted`.
    UrlAuthResultAccepted(Box<crate::generated::types::UrlAuthResultAcceptedConstructor>),
    /// `urlAuthResultDefault`.
    UrlAuthResultDefault(Box<crate::generated::types::UrlAuthResultDefaultConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum User {
    /// `userEmpty`.
    UserEmpty(Box<crate::generated::types::UserEmptyConstructor>),
    /// `user`.
    User(Box<crate::generated::types::UserConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum UserFull {
    /// `userFull`.
    UserFull(Box<crate::generated::types::UserFullConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum UserProfilePhoto {
    /// `userProfilePhotoEmpty`.
    UserProfilePhotoEmpty(Box<crate::generated::types::UserProfilePhotoEmptyConstructor>),
    /// `userProfilePhoto`.
    UserProfilePhoto(Box<crate::generated::types::UserProfilePhotoConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub enum Username {
    /// `username`.
    Username(Box<crate::generated::types::UsernameConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum VideoSize {
    /// `videoSize`.
    VideoSize(Box<crate::generated::types::VideoSizeConstructor>),
    /// `videoSizeEmojiMarkup`.
    VideoSizeEmojiMarkup(Box<crate::generated::types::VideoSizeEmojiMarkupConstructor>),
    /// `videoSizeStickerMarkup`.
    VideoSizeStickerMarkup(Box<crate::generated::types::VideoSizeStickerMarkupConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum WallPaper {
    /// `wallPaper`.
    WallPaper(Box<crate::generated::types::WallPaperConstructor>),
    /// `wallPaperNoFile`.
    WallPaperNoFile(Box<crate::generated::types::WallPaperNoFileConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum WallPaperSettings {
    /// `wallPaperSettings`.
    WallPaperSettings(Box<crate::generated::types::WallPaperSettingsConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum WebAuthorization {
    /// `webAuthorization`.
    WebAuthorization(Box<crate::generated::types::WebAuthorizationConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
pub enum WebDocument {
    /// `webDocument`.
    WebDocument(Box<crate::generated::types::WebDocumentConstructor>),
    /// `webDocumentNoProxy`.
    WebDocumentNoProxy(Box<crate::generated::types::WebDocumentNoProxyConstructor>),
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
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
#[derive(Debug, Clone, PartialEq)]
pub enum WebViewMessageSent {
    /// `webViewMessageSent`.
    WebViewMessageSent(Box<crate::generated::types::WebViewMessageSentConstructor>),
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
