/// `sendMessageUploadDocumentAction` combinator.
#[derive(Clone, PartialEq)]
pub struct SendMessageUploadDocumentActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl std::fmt::Debug for SendMessageUploadDocumentActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageUploadDocumentActionConstructor")
            .field("progress", &self.progress)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageGeoLocationActionConstructor {
}
impl std::fmt::Debug for SendMessageGeoLocationActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageGeoLocationActionConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageChooseContactActionConstructor {
}
impl std::fmt::Debug for SendMessageChooseContactActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageChooseContactActionConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageGamePlayActionConstructor {
}
impl std::fmt::Debug for SendMessageGamePlayActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageGamePlayActionConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageRecordRoundActionConstructor {
}
impl std::fmt::Debug for SendMessageRecordRoundActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageRecordRoundActionConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageUploadRoundActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl std::fmt::Debug for SendMessageUploadRoundActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageUploadRoundActionConstructor")
            .field("progress", &self.progress)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SpeakingInGroupCallActionConstructor {
}
impl std::fmt::Debug for SpeakingInGroupCallActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpeakingInGroupCallActionConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageHistoryImportActionConstructor {
    /// Field `progress`.
    pub progress: i32,
}
impl std::fmt::Debug for SendMessageHistoryImportActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageHistoryImportActionConstructor")
            .field("progress", &self.progress)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageChooseStickerActionConstructor {
}
impl std::fmt::Debug for SendMessageChooseStickerActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageChooseStickerActionConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageEmojiInteractionConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `interaction`.
    pub interaction: crate::generated::types::DataJSON,
}
impl std::fmt::Debug for SendMessageEmojiInteractionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageEmojiInteractionConstructor")
            .field("emoticon", &self.emoticon)
            .field("msg_id", &self.msg_id)
            .field("interaction", &self.interaction)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageEmojiInteractionSeenConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
}
impl std::fmt::Debug for SendMessageEmojiInteractionSeenConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageEmojiInteractionSeenConstructor")
            .field("emoticon", &self.emoticon)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct SendMessageTextDraftActionConstructor {
    /// Field `random_id`.
    pub random_id: i64,
    /// Field `text`.
    pub text: crate::generated::types::TextWithEntities,
}
impl std::fmt::Debug for SendMessageTextDraftActionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendMessageTextDraftActionConstructor")
            .field("random_id", &self.random_id)
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyStatusTimestampConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyStatusTimestampConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyStatusTimestampConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyChatInviteConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyChatInviteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyChatInviteConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyPhoneCallConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyPhoneCallConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyPhoneCallConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyPhoneP2PConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyPhoneP2PConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyPhoneP2PConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyForwardsConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyForwardsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyForwardsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyProfilePhotoConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyProfilePhotoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyProfilePhotoConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyPhoneNumberConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyPhoneNumberConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyPhoneNumberConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyAddedByPhoneConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyAddedByPhoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyAddedByPhoneConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyVoiceMessagesConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyVoiceMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyVoiceMessagesConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyAboutConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyAboutConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyAboutConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyBirthdayConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyBirthdayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyBirthdayConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyStarGiftsAutoSaveConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyStarGiftsAutoSaveConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyStarGiftsAutoSaveConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeyNoPaidMessagesConstructor {
}
impl std::fmt::Debug for InputPrivacyKeyNoPaidMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeyNoPaidMessagesConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyKeySavedMusicConstructor {
}
impl std::fmt::Debug for InputPrivacyKeySavedMusicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyKeySavedMusicConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyStatusTimestampConstructor {
}
impl std::fmt::Debug for PrivacyKeyStatusTimestampConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyStatusTimestampConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyChatInviteConstructor {
}
impl std::fmt::Debug for PrivacyKeyChatInviteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyChatInviteConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyPhoneCallConstructor {
}
impl std::fmt::Debug for PrivacyKeyPhoneCallConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyPhoneCallConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyPhoneP2PConstructor {
}
impl std::fmt::Debug for PrivacyKeyPhoneP2PConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyPhoneP2PConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyForwardsConstructor {
}
impl std::fmt::Debug for PrivacyKeyForwardsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyForwardsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyProfilePhotoConstructor {
}
impl std::fmt::Debug for PrivacyKeyProfilePhotoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyProfilePhotoConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyPhoneNumberConstructor {
}
impl std::fmt::Debug for PrivacyKeyPhoneNumberConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyPhoneNumberConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyAddedByPhoneConstructor {
}
impl std::fmt::Debug for PrivacyKeyAddedByPhoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyAddedByPhoneConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyVoiceMessagesConstructor {
}
impl std::fmt::Debug for PrivacyKeyVoiceMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyVoiceMessagesConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyAboutConstructor {
}
impl std::fmt::Debug for PrivacyKeyAboutConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyAboutConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyBirthdayConstructor {
}
impl std::fmt::Debug for PrivacyKeyBirthdayConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyBirthdayConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyStarGiftsAutoSaveConstructor {
}
impl std::fmt::Debug for PrivacyKeyStarGiftsAutoSaveConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyStarGiftsAutoSaveConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeyNoPaidMessagesConstructor {
}
impl std::fmt::Debug for PrivacyKeyNoPaidMessagesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeyNoPaidMessagesConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyKeySavedMusicConstructor {
}
impl std::fmt::Debug for PrivacyKeySavedMusicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyKeySavedMusicConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueAllowContactsConstructor {
}
impl std::fmt::Debug for InputPrivacyValueAllowContactsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueAllowContactsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueAllowAllConstructor {
}
impl std::fmt::Debug for InputPrivacyValueAllowAllConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueAllowAllConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueAllowUsersConstructor {
    /// Field `users`.
    pub users: Vec<crate::generated::types::InputUser>,
}
impl std::fmt::Debug for InputPrivacyValueAllowUsersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueAllowUsersConstructor")
            .field("users", &self.users)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueDisallowContactsConstructor {
}
impl std::fmt::Debug for InputPrivacyValueDisallowContactsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueDisallowContactsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueDisallowAllConstructor {
}
impl std::fmt::Debug for InputPrivacyValueDisallowAllConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueDisallowAllConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueDisallowUsersConstructor {
    /// Field `users`.
    pub users: Vec<crate::generated::types::InputUser>,
}
impl std::fmt::Debug for InputPrivacyValueDisallowUsersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueDisallowUsersConstructor")
            .field("users", &self.users)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueAllowChatParticipantsConstructor {
    /// Field `chats`.
    pub chats: Vec<i64>,
}
impl std::fmt::Debug for InputPrivacyValueAllowChatParticipantsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueAllowChatParticipantsConstructor")
            .field("chats", &self.chats)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueDisallowChatParticipantsConstructor {
    /// Field `chats`.
    pub chats: Vec<i64>,
}
impl std::fmt::Debug for InputPrivacyValueDisallowChatParticipantsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueDisallowChatParticipantsConstructor")
            .field("chats", &self.chats)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueAllowCloseFriendsConstructor {
}
impl std::fmt::Debug for InputPrivacyValueAllowCloseFriendsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueAllowCloseFriendsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueAllowPremiumConstructor {
}
impl std::fmt::Debug for InputPrivacyValueAllowPremiumConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueAllowPremiumConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueAllowBotsConstructor {
}
impl std::fmt::Debug for InputPrivacyValueAllowBotsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueAllowBotsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputPrivacyValueDisallowBotsConstructor {
}
impl std::fmt::Debug for InputPrivacyValueDisallowBotsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPrivacyValueDisallowBotsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueAllowContactsConstructor {
}
impl std::fmt::Debug for PrivacyValueAllowContactsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueAllowContactsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueAllowAllConstructor {
}
impl std::fmt::Debug for PrivacyValueAllowAllConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueAllowAllConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueAllowUsersConstructor {
    /// Field `users`.
    pub users: Vec<i64>,
}
impl std::fmt::Debug for PrivacyValueAllowUsersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueAllowUsersConstructor")
            .field("users", &self.users)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueDisallowContactsConstructor {
}
impl std::fmt::Debug for PrivacyValueDisallowContactsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueDisallowContactsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueDisallowAllConstructor {
}
impl std::fmt::Debug for PrivacyValueDisallowAllConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueDisallowAllConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueDisallowUsersConstructor {
    /// Field `users`.
    pub users: Vec<i64>,
}
impl std::fmt::Debug for PrivacyValueDisallowUsersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueDisallowUsersConstructor")
            .field("users", &self.users)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueAllowChatParticipantsConstructor {
    /// Field `chats`.
    pub chats: Vec<i64>,
}
impl std::fmt::Debug for PrivacyValueAllowChatParticipantsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueAllowChatParticipantsConstructor")
            .field("chats", &self.chats)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueDisallowChatParticipantsConstructor {
    /// Field `chats`.
    pub chats: Vec<i64>,
}
impl std::fmt::Debug for PrivacyValueDisallowChatParticipantsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueDisallowChatParticipantsConstructor")
            .field("chats", &self.chats)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueAllowCloseFriendsConstructor {
}
impl std::fmt::Debug for PrivacyValueAllowCloseFriendsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueAllowCloseFriendsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueAllowPremiumConstructor {
}
impl std::fmt::Debug for PrivacyValueAllowPremiumConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueAllowPremiumConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueAllowBotsConstructor {
}
impl std::fmt::Debug for PrivacyValueAllowBotsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueAllowBotsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PrivacyValueDisallowBotsConstructor {
}
impl std::fmt::Debug for PrivacyValueDisallowBotsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivacyValueDisallowBotsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct AccountDaysTTLConstructor {
    /// Field `days`.
    pub days: i32,
}
impl std::fmt::Debug for AccountDaysTTLConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AccountDaysTTLConstructor")
            .field("days", &self.days)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct DocumentAttributeImageSizeConstructor {
    /// Field `w`.
    pub w: i32,
    /// Field `h`.
    pub h: i32,
}
impl std::fmt::Debug for DocumentAttributeImageSizeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentAttributeImageSizeConstructor")
            .field("w", &self.w)
            .field("h", &self.h)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct DocumentAttributeAnimatedConstructor {
}
impl std::fmt::Debug for DocumentAttributeAnimatedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentAttributeAnimatedConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct DocumentAttributeStickerConstructor {
    /// Field `mask`.
    pub mask: bool,
    /// Field `alt`.
    pub alt: crate::ByteString,
    /// Field `stickerset`.
    pub stickerset: crate::generated::types::InputStickerSet,
    /// Field `mask_coords`.
    pub mask_coords: Option<crate::generated::types::MaskCoords>,
}
impl std::fmt::Debug for DocumentAttributeStickerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentAttributeStickerConstructor")
            .field("mask", &self.mask)
            .field("alt", &self.alt)
            .field("stickerset", &self.stickerset)
            .field("mask_coords", &self.mask_coords)
            .finish()
    }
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
        let flags_out: u32 = if self.mask { 1u32 << 1 } else { 0 } | if self.mask_coords.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let mask = flags & (1u32 << 1) != 0;
        let alt = <crate::ByteString>::deserialize_depth(input, depth)?;
        let stickerset = <crate::generated::types::InputStickerSet>::deserialize_depth(input, depth)?;
        let mask_coords = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::MaskCoords>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { mask, alt, stickerset, mask_coords })
    }
}
/// `documentAttributeVideo` combinator.
#[derive(Clone, PartialEq)]
pub struct DocumentAttributeVideoConstructor {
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
impl std::fmt::Debug for DocumentAttributeVideoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentAttributeVideoConstructor")
            .field("round_message", &self.round_message)
            .field("supports_streaming", &self.supports_streaming)
            .field("nosound", &self.nosound)
            .field("duration", &self.duration)
            .field("w", &self.w)
            .field("h", &self.h)
            .field("preload_prefix_size", &self.preload_prefix_size)
            .field("video_start_ts", &self.video_start_ts)
            .field("video_codec", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.round_message { 1u32 << 0 } else { 0 } | if self.supports_streaming { 1u32 << 1 } else { 0 } | if self.nosound { 1u32 << 3 } else { 0 } | if self.preload_prefix_size.is_some() { 1u32 << 2 } else { 0 } | if self.video_start_ts.is_some() { 1u32 << 4 } else { 0 } | if self.video_codec.is_some() { 1u32 << 5 } else { 0 };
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
        if flags & !0x0000003f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000003f)); }
        let round_message = flags & (1u32 << 0) != 0;
        let supports_streaming = flags & (1u32 << 1) != 0;
        let nosound = flags & (1u32 << 3) != 0;
        let duration = <f64>::deserialize_depth(input, depth)?;
        let w = <i32>::deserialize_depth(input, depth)?;
        let h = <i32>::deserialize_depth(input, depth)?;
        let preload_prefix_size = if flags & (1u32 << 2) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let video_start_ts = if flags & (1u32 << 4) != 0 { Some(<f64>::deserialize_depth(input, depth)?) } else { None };
        let video_codec = if flags & (1u32 << 5) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { round_message, supports_streaming, nosound, duration, w, h, preload_prefix_size, video_start_ts, video_codec })
    }
}
/// `documentAttributeAudio` combinator.
#[derive(Clone, PartialEq)]
pub struct DocumentAttributeAudioConstructor {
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
impl std::fmt::Debug for DocumentAttributeAudioConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentAttributeAudioConstructor")
            .field("voice", &self.voice)
            .field("duration", &self.duration)
            .field("title", &self.title)
            .field("performer", &self.performer)
            .field("waveform", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.voice { 1u32 << 10 } else { 0 } | if self.title.is_some() { 1u32 << 0 } else { 0 } | if self.performer.is_some() { 1u32 << 1 } else { 0 } | if self.waveform.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000407 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000407)); }
        let voice = flags & (1u32 << 10) != 0;
        let duration = <i32>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let performer = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let waveform = if flags & (1u32 << 2) != 0 { Some(<crate::Bytes>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { voice, duration, title, performer, waveform })
    }
}
/// `documentAttributeFilename` combinator.
#[derive(Clone, PartialEq)]
pub struct DocumentAttributeFilenameConstructor {
    /// Field `file_name`.
    pub file_name: crate::ByteString,
}
impl std::fmt::Debug for DocumentAttributeFilenameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentAttributeFilenameConstructor")
            .field("file_name", &self.file_name)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct DocumentAttributeHasStickersConstructor {
}
impl std::fmt::Debug for DocumentAttributeHasStickersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentAttributeHasStickersConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct DocumentAttributeCustomEmojiConstructor {
    /// Field `free`.
    pub free: bool,
    /// Field `text_color`.
    pub text_color: bool,
    /// Field `alt`.
    pub alt: crate::ByteString,
    /// Field `stickerset`.
    pub stickerset: crate::generated::types::InputStickerSet,
}
impl std::fmt::Debug for DocumentAttributeCustomEmojiConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentAttributeCustomEmojiConstructor")
            .field("free", &self.free)
            .field("text_color", &self.text_color)
            .field("alt", &self.alt)
            .field("stickerset", &self.stickerset)
            .finish()
    }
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
        let flags_out: u32 = if self.free { 1u32 << 0 } else { 0 } | if self.text_color { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let free = flags & (1u32 << 0) != 0;
        let text_color = flags & (1u32 << 1) != 0;
        let alt = <crate::ByteString>::deserialize_depth(input, depth)?;
        let stickerset = <crate::generated::types::InputStickerSet>::deserialize_depth(input, depth)?;
        Ok(Self { free, text_color, alt, stickerset })
    }
}
/// `stickerPack` combinator.
#[derive(Clone, PartialEq)]
pub struct StickerPackConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
    /// Field `documents`.
    pub documents: Vec<i64>,
}
impl std::fmt::Debug for StickerPackConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StickerPackConstructor")
            .field("emoticon", &self.emoticon)
            .field("documents", &self.documents)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct WebPageEmptyConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `url`.
    pub url: Option<crate::ByteString>,
}
impl std::fmt::Debug for WebPageEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageEmptyConstructor")
            .field("id", &self.id)
            .field("url", &self.url)
            .finish()
    }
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
        let flags_out: u32 = if self.url.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let id = <i64>::deserialize_depth(input, depth)?;
        let url = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { id, url })
    }
}
/// `webPagePending` combinator.
#[derive(Clone, PartialEq)]
pub struct WebPagePendingConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `url`.
    pub url: Option<crate::ByteString>,
    /// Field `date`.
    pub date: i32,
}
impl std::fmt::Debug for WebPagePendingConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPagePendingConstructor")
            .field("id", &self.id)
            .field("url", &self.url)
            .field("date", &self.date)
            .finish()
    }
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
        let flags_out: u32 = if self.url.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let id = <i64>::deserialize_depth(input, depth)?;
        let url = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { id, url, date })
    }
}
/// Fields sharing bit 5 of `flags` in `webPage`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct WebPageConstructorFlags5 {
    /// Field `embed_url`.
    pub embed_url: crate::ByteString,
    /// Field `embed_type`.
    pub embed_type: crate::ByteString,
}
impl std::fmt::Debug for WebPageConstructorFlags5 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageConstructorFlags5")
            .field("embed_url", &self.embed_url)
            .field("embed_type", &self.embed_type)
            .finish()
    }
}
/// Fields sharing bit 6 of `flags` in `webPage`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct WebPageConstructorFlags6 {
    /// Field `embed_width`.
    pub embed_width: i32,
    /// Field `embed_height`.
    pub embed_height: i32,
}
impl std::fmt::Debug for WebPageConstructorFlags6 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageConstructorFlags6")
            .field("embed_width", &self.embed_width)
            .field("embed_height", &self.embed_height)
            .finish()
    }
}
/// `webPage` combinator.
#[derive(Clone, PartialEq)]
pub struct WebPageConstructor {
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
    /// Shared-bit group for bit 5 of `flags`.
    pub flags_bit5: Option<WebPageConstructorFlags5>,
    /// Shared-bit group for bit 6 of `flags`.
    pub flags_bit6: Option<WebPageConstructorFlags6>,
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
impl std::fmt::Debug for WebPageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageConstructor")
            .field("has_large_media", &self.has_large_media)
            .field("video_cover_photo", &self.video_cover_photo)
            .field("id", &self.id)
            .field("url", &self.url)
            .field("display_url", &self.display_url)
            .field("hash", &format_args!("<redacted>"))
            .field("type_", &self.type_)
            .field("site_name", &self.site_name)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("photo", &self.photo)
            .field("flags_bit5", &self.flags_bit5)
            .field("flags_bit6", &self.flags_bit6)
            .field("duration", &self.duration)
            .field("author", &self.author)
            .field("document", &self.document)
            .field("cached_page", &self.cached_page)
            .field("attributes", &self.attributes)
            .finish()
    }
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
        let flags_out: u32 = if self.has_large_media { 1u32 << 13 } else { 0 } | if self.video_cover_photo { 1u32 << 14 } else { 0 } | if self.type_.is_some() { 1u32 << 0 } else { 0 } | if self.site_name.is_some() { 1u32 << 1 } else { 0 } | if self.title.is_some() { 1u32 << 2 } else { 0 } | if self.description.is_some() { 1u32 << 3 } else { 0 } | if self.photo.is_some() { 1u32 << 4 } else { 0 } | if self.flags_bit5.is_some() { 1u32 << 5 } else { 0 } | if self.flags_bit6.is_some() { 1u32 << 6 } else { 0 } | if self.duration.is_some() { 1u32 << 7 } else { 0 } | if self.author.is_some() { 1u32 << 8 } else { 0 } | if self.document.is_some() { 1u32 << 9 } else { 0 } | if self.cached_page.is_some() { 1u32 << 10 } else { 0 } | if self.attributes.is_some() { 1u32 << 12 } else { 0 };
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
        if let Some(g) = &self.flags_bit5 {
            g.embed_url.serialize(out);
        }
        if let Some(g) = &self.flags_bit5 {
            g.embed_type.serialize(out);
        }
        if let Some(g) = &self.flags_bit6 {
            g.embed_width.serialize(out);
        }
        if let Some(g) = &self.flags_bit6 {
            g.embed_height.serialize(out);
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
        if flags & !0x000077ff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000077ff)); }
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
        Ok(Self { has_large_media, video_cover_photo, id, url, display_url, hash, type_, site_name, title, description, photo, flags_bit5: match (embed_url, embed_type) { (Some(embed_url), Some(embed_type)) => Some(WebPageConstructorFlags5 { embed_url, embed_type }), _ => None }, flags_bit6: match (embed_width, embed_height) { (Some(embed_width), Some(embed_height)) => Some(WebPageConstructorFlags6 { embed_width, embed_height }), _ => None }, duration, author, document, cached_page, attributes })
    }
}
/// `webPageNotModified` combinator.
#[derive(Clone, PartialEq)]
pub struct WebPageNotModifiedConstructor {
    /// Field `cached_page_views`.
    pub cached_page_views: Option<i32>,
}
impl std::fmt::Debug for WebPageNotModifiedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebPageNotModifiedConstructor")
            .field("cached_page_views", &self.cached_page_views)
            .finish()
    }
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
        let flags_out: u32 = if self.cached_page_views.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let cached_page_views = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { cached_page_views })
    }
}
/// `authorization` combinator.
#[derive(Clone, PartialEq)]
pub struct AuthorizationConstructor {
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
impl std::fmt::Debug for AuthorizationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthorizationConstructor")
            .field("current", &self.current)
            .field("official_app", &self.official_app)
            .field("password_pending", &format_args!("<redacted>"))
            .field("encrypted_requests_disabled", &self.encrypted_requests_disabled)
            .field("call_requests_disabled", &self.call_requests_disabled)
            .field("unconfirmed", &self.unconfirmed)
            .field("hash", &format_args!("<redacted>"))
            .field("device_model", &self.device_model)
            .field("platform", &self.platform)
            .field("system_version", &self.system_version)
            .field("api_id", &self.api_id)
            .field("app_name", &self.app_name)
            .field("app_version", &self.app_version)
            .field("date_created", &self.date_created)
            .field("date_active", &self.date_active)
            .field("ip", &self.ip)
            .field("country", &self.country)
            .field("region", &self.region)
            .finish()
    }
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
        let flags_out: u32 = if self.current { 1u32 << 0 } else { 0 } | if self.official_app { 1u32 << 1 } else { 0 } | if self.password_pending { 1u32 << 2 } else { 0 } | if self.encrypted_requests_disabled { 1u32 << 3 } else { 0 } | if self.call_requests_disabled { 1u32 << 4 } else { 0 } | if self.unconfirmed { 1u32 << 5 } else { 0 };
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
        if flags & !0x0000003f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000003f)); }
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
        Ok(Self { current, official_app, password_pending, encrypted_requests_disabled, call_requests_disabled, unconfirmed, hash, device_model, platform, system_version, api_id, app_name, app_version, date_created, date_active, ip, country, region })
    }
}
/// `receivedNotifyMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct ReceivedNotifyMessageConstructor {
    /// Field `id`.
    pub id: i32,
    /// Field `flags`.
    pub flags: i32,
}
impl std::fmt::Debug for ReceivedNotifyMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReceivedNotifyMessageConstructor")
            .field("id", &self.id)
            .field("flags", &self.flags)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChatInviteExportedConstructor {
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
impl std::fmt::Debug for ChatInviteExportedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatInviteExportedConstructor")
            .field("revoked", &self.revoked)
            .field("permanent", &self.permanent)
            .field("request_needed", &self.request_needed)
            .field("link", &self.link)
            .field("admin_id", &self.admin_id)
            .field("date", &self.date)
            .field("start_date", &self.start_date)
            .field("expire_date", &self.expire_date)
            .field("usage_limit", &self.usage_limit)
            .field("usage", &self.usage)
            .field("requested", &self.requested)
            .field("subscription_expired", &self.subscription_expired)
            .field("title", &self.title)
            .field("subscription_pricing", &self.subscription_pricing)
            .finish()
    }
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
        let flags_out: u32 = if self.revoked { 1u32 << 0 } else { 0 } | if self.permanent { 1u32 << 5 } else { 0 } | if self.request_needed { 1u32 << 6 } else { 0 } | if self.start_date.is_some() { 1u32 << 4 } else { 0 } | if self.expire_date.is_some() { 1u32 << 1 } else { 0 } | if self.usage_limit.is_some() { 1u32 << 2 } else { 0 } | if self.usage.is_some() { 1u32 << 3 } else { 0 } | if self.requested.is_some() { 1u32 << 7 } else { 0 } | if self.subscription_expired.is_some() { 1u32 << 10 } else { 0 } | if self.title.is_some() { 1u32 << 8 } else { 0 } | if self.subscription_pricing.is_some() { 1u32 << 9 } else { 0 };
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
        if flags & !0x000007ff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000007ff)); }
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
        Ok(Self { revoked, permanent, request_needed, link, admin_id, date, start_date, expire_date, usage_limit, usage, requested, subscription_expired, title, subscription_pricing })
    }
}
/// `chatInvitePublicJoinRequests` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatInvitePublicJoinRequestsConstructor {
}
impl std::fmt::Debug for ChatInvitePublicJoinRequestsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatInvitePublicJoinRequestsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChatInviteAlreadyConstructor {
    /// Field `chat`.
    pub chat: crate::generated::types::Chat,
}
impl std::fmt::Debug for ChatInviteAlreadyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatInviteAlreadyConstructor")
            .field("chat", &self.chat)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChatInviteConstructor {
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
impl std::fmt::Debug for ChatInviteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatInviteConstructor")
            .field("channel", &self.channel)
            .field("broadcast", &self.broadcast)
            .field("public", &self.public)
            .field("megagroup", &self.megagroup)
            .field("request_needed", &self.request_needed)
            .field("verified", &self.verified)
            .field("scam", &self.scam)
            .field("fake", &self.fake)
            .field("can_refulfill_subscription", &self.can_refulfill_subscription)
            .field("title", &self.title)
            .field("about", &self.about)
            .field("photo", &self.photo)
            .field("participants_count", &self.participants_count)
            .field("participants", &self.participants)
            .field("color", &self.color)
            .field("subscription_pricing", &self.subscription_pricing)
            .field("subscription_form_id", &self.subscription_form_id)
            .field("bot_verification", &self.bot_verification)
            .finish()
    }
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
        let flags_out: u32 = if self.channel { 1u32 << 0 } else { 0 } | if self.broadcast { 1u32 << 1 } else { 0 } | if self.public { 1u32 << 2 } else { 0 } | if self.megagroup { 1u32 << 3 } else { 0 } | if self.request_needed { 1u32 << 6 } else { 0 } | if self.verified { 1u32 << 7 } else { 0 } | if self.scam { 1u32 << 8 } else { 0 } | if self.fake { 1u32 << 9 } else { 0 } | if self.can_refulfill_subscription { 1u32 << 11 } else { 0 } | if self.about.is_some() { 1u32 << 5 } else { 0 } | if self.participants.is_some() { 1u32 << 4 } else { 0 } | if self.subscription_pricing.is_some() { 1u32 << 10 } else { 0 } | if self.subscription_form_id.is_some() { 1u32 << 12 } else { 0 } | if self.bot_verification.is_some() { 1u32 << 13 } else { 0 };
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
        if flags & !0x00003fff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00003fff)); }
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
        Ok(Self { channel, broadcast, public, megagroup, request_needed, verified, scam, fake, can_refulfill_subscription, title, about, photo, participants_count, participants, color, subscription_pricing, subscription_form_id, bot_verification })
    }
}
/// `chatInvitePeek` combinator.
#[derive(Clone, PartialEq)]
pub struct ChatInvitePeekConstructor {
    /// Field `chat`.
    pub chat: crate::generated::types::Chat,
    /// Field `expires`.
    pub expires: i32,
}
impl std::fmt::Debug for ChatInvitePeekConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatInvitePeekConstructor")
            .field("chat", &self.chat)
            .field("expires", &self.expires)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetEmptyConstructor {
}
impl std::fmt::Debug for InputStickerSetEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetEmptyConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetIDConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputStickerSetIDConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetIDConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetShortNameConstructor {
    /// Field `short_name`.
    pub short_name: crate::ByteString,
}
impl std::fmt::Debug for InputStickerSetShortNameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetShortNameConstructor")
            .field("short_name", &self.short_name)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetAnimatedEmojiConstructor {
}
impl std::fmt::Debug for InputStickerSetAnimatedEmojiConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetAnimatedEmojiConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetDiceConstructor {
    /// Field `emoticon`.
    pub emoticon: crate::ByteString,
}
impl std::fmt::Debug for InputStickerSetDiceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetDiceConstructor")
            .field("emoticon", &self.emoticon)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetAnimatedEmojiAnimationsConstructor {
}
impl std::fmt::Debug for InputStickerSetAnimatedEmojiAnimationsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetAnimatedEmojiAnimationsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetPremiumGiftsConstructor {
}
impl std::fmt::Debug for InputStickerSetPremiumGiftsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetPremiumGiftsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetEmojiGenericAnimationsConstructor {
}
impl std::fmt::Debug for InputStickerSetEmojiGenericAnimationsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetEmojiGenericAnimationsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetEmojiDefaultStatusesConstructor {
}
impl std::fmt::Debug for InputStickerSetEmojiDefaultStatusesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetEmojiDefaultStatusesConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetEmojiDefaultTopicIconsConstructor {
}
impl std::fmt::Debug for InputStickerSetEmojiDefaultTopicIconsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetEmojiDefaultTopicIconsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetEmojiChannelDefaultStatusesConstructor {
}
impl std::fmt::Debug for InputStickerSetEmojiChannelDefaultStatusesConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetEmojiChannelDefaultStatusesConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickerSetTonGiftsConstructor {
}
impl std::fmt::Debug for InputStickerSetTonGiftsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickerSetTonGiftsConstructor")
            .finish()
    }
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
/// Fields sharing bit 4 of `flags` in `stickerSet`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct StickerSetConstructorFlags4 {
    /// Field `thumbs`.
    pub thumbs: Vec<crate::generated::types::PhotoSize>,
    /// Field `thumb_dc_id`.
    pub thumb_dc_id: i32,
    /// Field `thumb_version`.
    pub thumb_version: i32,
}
impl std::fmt::Debug for StickerSetConstructorFlags4 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StickerSetConstructorFlags4")
            .field("thumbs", &self.thumbs)
            .field("thumb_dc_id", &self.thumb_dc_id)
            .field("thumb_version", &self.thumb_version)
            .finish()
    }
}
/// `stickerSet` combinator.
#[derive(Clone, PartialEq)]
pub struct StickerSetConstructor {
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
    /// Shared-bit group for bit 4 of `flags`.
    pub flags_bit4: Option<StickerSetConstructorFlags4>,
    /// Field `thumb_document_id`.
    pub thumb_document_id: Option<i64>,
    /// Field `count`.
    pub count: i32,
    /// Field `hash`.
    pub hash: i32,
}
impl std::fmt::Debug for StickerSetConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StickerSetConstructor")
            .field("archived", &self.archived)
            .field("official", &self.official)
            .field("masks", &self.masks)
            .field("emojis", &self.emojis)
            .field("text_color", &self.text_color)
            .field("channel_emoji_status", &self.channel_emoji_status)
            .field("creator", &self.creator)
            .field("installed_date", &self.installed_date)
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("title", &self.title)
            .field("short_name", &self.short_name)
            .field("flags_bit4", &self.flags_bit4)
            .field("thumb_document_id", &self.thumb_document_id)
            .field("count", &self.count)
            .field("hash", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.archived { 1u32 << 1 } else { 0 } | if self.official { 1u32 << 2 } else { 0 } | if self.masks { 1u32 << 3 } else { 0 } | if self.emojis { 1u32 << 7 } else { 0 } | if self.text_color { 1u32 << 9 } else { 0 } | if self.channel_emoji_status { 1u32 << 10 } else { 0 } | if self.creator { 1u32 << 11 } else { 0 } | if self.installed_date.is_some() { 1u32 << 0 } else { 0 } | if self.flags_bit4.is_some() { 1u32 << 4 } else { 0 } | if self.thumb_document_id.is_some() { 1u32 << 8 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        if let Some(v) = &self.installed_date {
            v.serialize(out);
        }
        self.id.serialize(out);
        self.access_hash.serialize(out);
        self.title.serialize(out);
        self.short_name.serialize(out);
        if let Some(g) = &self.flags_bit4 {
            g.thumbs.serialize(out);
        }
        if let Some(g) = &self.flags_bit4 {
            g.thumb_dc_id.serialize(out);
        }
        if let Some(g) = &self.flags_bit4 {
            g.thumb_version.serialize(out);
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
        if flags & !0x00000f9f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000f9f)); }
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
        Ok(Self { archived, official, masks, emojis, text_color, channel_emoji_status, creator, installed_date, id, access_hash, title, short_name, flags_bit4: match (thumbs, thumb_dc_id, thumb_version) { (Some(thumbs), Some(thumb_dc_id), Some(thumb_version)) => Some(StickerSetConstructorFlags4 { thumbs, thumb_dc_id, thumb_version }), _ => None }, thumb_document_id, count, hash })
    }
}
/// `botCommand` combinator.
#[derive(Clone, PartialEq)]
pub struct BotCommandConstructor {
    /// Field `command`.
    pub command: crate::ByteString,
    /// Field `description`.
    pub description: crate::ByteString,
}
impl std::fmt::Debug for BotCommandConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotCommandConstructor")
            .field("command", &self.command)
            .field("description", &self.description)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct BotInfoConstructor {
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
impl std::fmt::Debug for BotInfoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotInfoConstructor")
            .field("has_preview_medias", &self.has_preview_medias)
            .field("user_id", &self.user_id)
            .field("description", &self.description)
            .field("description_photo", &self.description_photo)
            .field("description_document", &self.description_document)
            .field("commands", &self.commands)
            .field("menu_button", &self.menu_button)
            .field("privacy_policy_url", &self.privacy_policy_url)
            .field("app_settings", &self.app_settings)
            .field("verifier_settings", &self.verifier_settings)
            .finish()
    }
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
        let flags_out: u32 = if self.has_preview_medias { 1u32 << 6 } else { 0 } | if self.user_id.is_some() { 1u32 << 0 } else { 0 } | if self.description.is_some() { 1u32 << 1 } else { 0 } | if self.description_photo.is_some() { 1u32 << 4 } else { 0 } | if self.description_document.is_some() { 1u32 << 5 } else { 0 } | if self.commands.is_some() { 1u32 << 2 } else { 0 } | if self.menu_button.is_some() { 1u32 << 3 } else { 0 } | if self.privacy_policy_url.is_some() { 1u32 << 7 } else { 0 } | if self.app_settings.is_some() { 1u32 << 8 } else { 0 } | if self.verifier_settings.is_some() { 1u32 << 9 } else { 0 };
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
        if flags & !0x000003ff != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000003ff)); }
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
        Ok(Self { has_preview_medias, user_id, description, description_photo, description_document, commands, menu_button, privacy_policy_url, app_settings, verifier_settings })
    }
}
/// `keyboardButton` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for KeyboardButtonConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { style, text })
    }
}
/// `keyboardButtonUrl` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonUrlConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for KeyboardButtonUrlConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonUrlConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .field("url", &self.url)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { style, text, url })
    }
}
/// `keyboardButtonCallback` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonCallbackConstructor {
    /// Field `requires_password`.
    pub requires_password: bool,
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `data`.
    pub data: crate::Bytes,
}
impl std::fmt::Debug for KeyboardButtonCallbackConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonCallbackConstructor")
            .field("requires_password", &format_args!("<redacted>"))
            .field("style", &self.style)
            .field("text", &self.text)
            .field("data", &format_args!("<redacted>"))
            .finish()
    }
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
        let flags_out: u32 = if self.requires_password { 1u32 << 0 } else { 0 } | if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000401 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000401)); }
        let requires_password = flags & (1u32 << 0) != 0;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let data = <crate::Bytes>::deserialize_depth(input, depth)?;
        Ok(Self { requires_password, style, text, data })
    }
}
/// `keyboardButtonRequestPhone` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonRequestPhoneConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for KeyboardButtonRequestPhoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonRequestPhoneConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { style, text })
    }
}
/// `keyboardButtonRequestGeoLocation` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonRequestGeoLocationConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for KeyboardButtonRequestGeoLocationConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonRequestGeoLocationConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { style, text })
    }
}
/// `keyboardButtonSwitchInline` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonSwitchInlineConstructor {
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
impl std::fmt::Debug for KeyboardButtonSwitchInlineConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonSwitchInlineConstructor")
            .field("same_peer", &self.same_peer)
            .field("style", &self.style)
            .field("text", &self.text)
            .field("query", &self.query)
            .field("peer_types", &self.peer_types)
            .finish()
    }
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
        let flags_out: u32 = if self.same_peer { 1u32 << 0 } else { 0 } | if self.style.is_some() { 1u32 << 10 } else { 0 } | if self.peer_types.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000403 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000403)); }
        let same_peer = flags & (1u32 << 0) != 0;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let query = <crate::ByteString>::deserialize_depth(input, depth)?;
        let peer_types = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::InlineQueryPeerType>>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { same_peer, style, text, query, peer_types })
    }
}
/// `keyboardButtonGame` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonGameConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for KeyboardButtonGameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonGameConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { style, text })
    }
}
/// `keyboardButtonBuy` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonBuyConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for KeyboardButtonBuyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonBuyConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { style, text })
    }
}
/// `keyboardButtonUrlAuth` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonUrlAuthConstructor {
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
impl std::fmt::Debug for KeyboardButtonUrlAuthConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonUrlAuthConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .field("fwd_text", &self.fwd_text)
            .field("url", &self.url)
            .field("button_id", &self.button_id)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 } | if self.fwd_text.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000401 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000401)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let fwd_text = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let button_id = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { style, text, fwd_text, url, button_id })
    }
}
/// `inputKeyboardButtonUrlAuth` combinator.
#[derive(Clone, PartialEq)]
pub struct InputKeyboardButtonUrlAuthConstructor {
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
impl std::fmt::Debug for InputKeyboardButtonUrlAuthConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputKeyboardButtonUrlAuthConstructor")
            .field("request_write_access", &self.request_write_access)
            .field("style", &self.style)
            .field("text", &self.text)
            .field("fwd_text", &self.fwd_text)
            .field("url", &self.url)
            .field("bot", &self.bot)
            .finish()
    }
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
        let flags_out: u32 = if self.request_write_access { 1u32 << 0 } else { 0 } | if self.style.is_some() { 1u32 << 10 } else { 0 } | if self.fwd_text.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000403 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000403)); }
        let request_write_access = flags & (1u32 << 0) != 0;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let fwd_text = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let bot = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        Ok(Self { request_write_access, style, text, fwd_text, url, bot })
    }
}
/// `keyboardButtonRequestPoll` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonRequestPollConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `quiz`.
    pub quiz: Option<crate::generated::types::Bool>,
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for KeyboardButtonRequestPollConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonRequestPollConstructor")
            .field("style", &self.style)
            .field("quiz", &self.quiz)
            .field("text", &self.text)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 } | if self.quiz.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000401 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000401)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let quiz = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Bool>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { style, quiz, text })
    }
}
/// `inputKeyboardButtonUserProfile` combinator.
#[derive(Clone, PartialEq)]
pub struct InputKeyboardButtonUserProfileConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `user_id`.
    pub user_id: crate::generated::types::InputUser,
}
impl std::fmt::Debug for InputKeyboardButtonUserProfileConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputKeyboardButtonUserProfileConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .field("user_id", &self.user_id)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let user_id = <crate::generated::types::InputUser>::deserialize_depth(input, depth)?;
        Ok(Self { style, text, user_id })
    }
}
/// `keyboardButtonUserProfile` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonUserProfileConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `user_id`.
    pub user_id: i64,
}
impl std::fmt::Debug for KeyboardButtonUserProfileConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonUserProfileConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .field("user_id", &self.user_id)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        Ok(Self { style, text, user_id })
    }
}
/// `keyboardButtonWebView` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonWebViewConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for KeyboardButtonWebViewConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonWebViewConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .field("url", &self.url)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { style, text, url })
    }
}
/// `keyboardButtonSimpleWebView` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonSimpleWebViewConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for KeyboardButtonSimpleWebViewConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonSimpleWebViewConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .field("url", &self.url)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { style, text, url })
    }
}
/// `keyboardButtonRequestPeer` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonRequestPeerConstructor {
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
impl std::fmt::Debug for KeyboardButtonRequestPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonRequestPeerConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .field("button_id", &self.button_id)
            .field("peer_type", &self.peer_type)
            .field("max_quantity", &self.max_quantity)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let button_id = <i32>::deserialize_depth(input, depth)?;
        let peer_type = <crate::generated::types::RequestPeerType>::deserialize_depth(input, depth)?;
        let max_quantity = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { style, text, button_id, peer_type, max_quantity })
    }
}
/// `inputKeyboardButtonRequestPeer` combinator.
#[derive(Clone, PartialEq)]
pub struct InputKeyboardButtonRequestPeerConstructor {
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
impl std::fmt::Debug for InputKeyboardButtonRequestPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputKeyboardButtonRequestPeerConstructor")
            .field("name_requested", &self.name_requested)
            .field("username_requested", &self.username_requested)
            .field("photo_requested", &self.photo_requested)
            .field("style", &self.style)
            .field("text", &self.text)
            .field("button_id", &self.button_id)
            .field("peer_type", &self.peer_type)
            .field("max_quantity", &self.max_quantity)
            .finish()
    }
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
        let flags_out: u32 = if self.name_requested { 1u32 << 0 } else { 0 } | if self.username_requested { 1u32 << 1 } else { 0 } | if self.photo_requested { 1u32 << 2 } else { 0 } | if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000407 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000407)); }
        let name_requested = flags & (1u32 << 0) != 0;
        let username_requested = flags & (1u32 << 1) != 0;
        let photo_requested = flags & (1u32 << 2) != 0;
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let button_id = <i32>::deserialize_depth(input, depth)?;
        let peer_type = <crate::generated::types::RequestPeerType>::deserialize_depth(input, depth)?;
        let max_quantity = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { name_requested, username_requested, photo_requested, style, text, button_id, peer_type, max_quantity })
    }
}
/// `keyboardButtonCopy` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonCopyConstructor {
    /// Field `style`.
    pub style: Option<crate::generated::types::KeyboardButtonStyle>,
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `copy_text`.
    pub copy_text: crate::ByteString,
}
impl std::fmt::Debug for KeyboardButtonCopyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonCopyConstructor")
            .field("style", &self.style)
            .field("text", &self.text)
            .field("copy_text", &self.copy_text)
            .finish()
    }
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
        let flags_out: u32 = if self.style.is_some() { 1u32 << 10 } else { 0 };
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
        if flags & !0x00000400 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000400)); }
        let style = if flags & (1u32 << 10) != 0 { Some(<crate::generated::types::KeyboardButtonStyle>::deserialize_depth(input, depth)?) } else { None };
        let text = <crate::ByteString>::deserialize_depth(input, depth)?;
        let copy_text = <crate::ByteString>::deserialize_depth(input, depth)?;
        Ok(Self { style, text, copy_text })
    }
}
/// `keyboardButtonRow` combinator.
#[derive(Clone, PartialEq)]
pub struct KeyboardButtonRowConstructor {
    /// Field `buttons`.
    pub buttons: Vec<crate::generated::types::KeyboardButton>,
}
impl std::fmt::Debug for KeyboardButtonRowConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyboardButtonRowConstructor")
            .field("buttons", &self.buttons)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ReplyKeyboardHideConstructor {
    /// Field `selective`.
    pub selective: bool,
}
impl std::fmt::Debug for ReplyKeyboardHideConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReplyKeyboardHideConstructor")
            .field("selective", &self.selective)
            .finish()
    }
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
        let flags_out: u32 = if self.selective { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000004 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000004)); }
        let selective = flags & (1u32 << 2) != 0;
        Ok(Self { selective })
    }
}
/// `replyKeyboardForceReply` combinator.
#[derive(Clone, PartialEq)]
pub struct ReplyKeyboardForceReplyConstructor {
    /// Field `single_use`.
    pub single_use: bool,
    /// Field `selective`.
    pub selective: bool,
    /// Field `placeholder`.
    pub placeholder: Option<crate::ByteString>,
}
impl std::fmt::Debug for ReplyKeyboardForceReplyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReplyKeyboardForceReplyConstructor")
            .field("single_use", &self.single_use)
            .field("selective", &self.selective)
            .field("placeholder", &self.placeholder)
            .finish()
    }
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
        let flags_out: u32 = if self.single_use { 1u32 << 1 } else { 0 } | if self.selective { 1u32 << 2 } else { 0 } | if self.placeholder.is_some() { 1u32 << 3 } else { 0 };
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
        if flags & !0x0000000e != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000e)); }
        let single_use = flags & (1u32 << 1) != 0;
        let selective = flags & (1u32 << 2) != 0;
        let placeholder = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { single_use, selective, placeholder })
    }
}
/// `replyKeyboardMarkup` combinator.
#[derive(Clone, PartialEq)]
pub struct ReplyKeyboardMarkupConstructor {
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
impl std::fmt::Debug for ReplyKeyboardMarkupConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReplyKeyboardMarkupConstructor")
            .field("resize", &self.resize)
            .field("single_use", &self.single_use)
            .field("selective", &self.selective)
            .field("persistent", &self.persistent)
            .field("rows", &self.rows)
            .field("placeholder", &self.placeholder)
            .finish()
    }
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
        let flags_out: u32 = if self.resize { 1u32 << 0 } else { 0 } | if self.single_use { 1u32 << 1 } else { 0 } | if self.selective { 1u32 << 2 } else { 0 } | if self.persistent { 1u32 << 4 } else { 0 } | if self.placeholder.is_some() { 1u32 << 3 } else { 0 };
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
        if flags & !0x0000001f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000001f)); }
        let resize = flags & (1u32 << 0) != 0;
        let single_use = flags & (1u32 << 1) != 0;
        let selective = flags & (1u32 << 2) != 0;
        let persistent = flags & (1u32 << 4) != 0;
        let rows = <Vec<crate::generated::types::KeyboardButtonRow>>::deserialize_depth(input, depth)?;
        let placeholder = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { resize, single_use, selective, persistent, rows, placeholder })
    }
}
/// `replyInlineMarkup` combinator.
#[derive(Clone, PartialEq)]
pub struct ReplyInlineMarkupConstructor {
    /// Field `rows`.
    pub rows: Vec<crate::generated::types::KeyboardButtonRow>,
}
impl std::fmt::Debug for ReplyInlineMarkupConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReplyInlineMarkupConstructor")
            .field("rows", &self.rows)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityUnknownConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityUnknownConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityUnknownConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityMentionConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityMentionConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityMentionConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityHashtagConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityHashtagConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityHashtagConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityBotCommandConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityBotCommandConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityBotCommandConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityUrlConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityUrlConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityUrlConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityEmailConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityEmailConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityEmailConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityBoldConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityBoldConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityBoldConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityItalicConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityItalicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityItalicConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityCodeConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityCodeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityCodeConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityPreConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `language`.
    pub language: crate::ByteString,
}
impl std::fmt::Debug for MessageEntityPreConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityPreConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .field("language", &self.language)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityTextUrlConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `url`.
    pub url: crate::ByteString,
}
impl std::fmt::Debug for MessageEntityTextUrlConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityTextUrlConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .field("url", &self.url)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityMentionNameConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `user_id`.
    pub user_id: i64,
}
impl std::fmt::Debug for MessageEntityMentionNameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityMentionNameConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .field("user_id", &self.user_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputMessageEntityMentionNameConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `user_id`.
    pub user_id: crate::generated::types::InputUser,
}
impl std::fmt::Debug for InputMessageEntityMentionNameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMessageEntityMentionNameConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .field("user_id", &self.user_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityPhoneConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityPhoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityPhoneConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityCashtagConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityCashtagConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityCashtagConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityUnderlineConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityUnderlineConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityUnderlineConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityStrikeConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityStrikeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityStrikeConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityBankCardConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityBankCardConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityBankCardConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntitySpoilerConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntitySpoilerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntitySpoilerConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityCustomEmojiConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `document_id`.
    pub document_id: i64,
}
impl std::fmt::Debug for MessageEntityCustomEmojiConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityCustomEmojiConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .field("document_id", &self.document_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityBlockquoteConstructor {
    /// Field `collapsed`.
    pub collapsed: bool,
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityBlockquoteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityBlockquoteConstructor")
            .field("collapsed", &self.collapsed)
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
        let flags_out: u32 = if self.collapsed { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let collapsed = flags & (1u32 << 0) != 0;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { collapsed, offset, length })
    }
}
/// `messageEntityFormattedDate` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageEntityFormattedDateConstructor {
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
impl std::fmt::Debug for MessageEntityFormattedDateConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityFormattedDateConstructor")
            .field("relative", &self.relative)
            .field("short_time", &self.short_time)
            .field("long_time", &self.long_time)
            .field("short_date", &self.short_date)
            .field("long_date", &self.long_date)
            .field("day_of_week", &self.day_of_week)
            .field("offset", &self.offset)
            .field("length", &self.length)
            .field("date", &self.date)
            .finish()
    }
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
        let flags_out: u32 = if self.relative { 1u32 << 0 } else { 0 } | if self.short_time { 1u32 << 1 } else { 0 } | if self.long_time { 1u32 << 2 } else { 0 } | if self.short_date { 1u32 << 3 } else { 0 } | if self.long_date { 1u32 << 4 } else { 0 } | if self.day_of_week { 1u32 << 5 } else { 0 };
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
        if flags & !0x0000003f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000003f)); }
        let relative = flags & (1u32 << 0) != 0;
        let short_time = flags & (1u32 << 1) != 0;
        let long_time = flags & (1u32 << 2) != 0;
        let short_date = flags & (1u32 << 3) != 0;
        let long_date = flags & (1u32 << 4) != 0;
        let day_of_week = flags & (1u32 << 5) != 0;
        let offset = <i32>::deserialize_depth(input, depth)?;
        let length = <i32>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        Ok(Self { relative, short_time, long_time, short_date, long_date, day_of_week, offset, length, date })
    }
}
/// `messageEntityDiffInsert` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageEntityDiffInsertConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityDiffInsertConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityDiffInsertConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityDiffReplaceConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
    /// Field `old_text`.
    pub old_text: crate::ByteString,
}
impl std::fmt::Debug for MessageEntityDiffReplaceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityDiffReplaceConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .field("old_text", &self.old_text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageEntityDiffDeleteConstructor {
    /// Field `offset`.
    pub offset: i32,
    /// Field `length`.
    pub length: i32,
}
impl std::fmt::Debug for MessageEntityDiffDeleteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageEntityDiffDeleteConstructor")
            .field("offset", &self.offset)
            .field("length", &self.length)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputChannelEmptyConstructor {
}
impl std::fmt::Debug for InputChannelEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputChannelEmptyConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputChannelConstructor {
    /// Field `channel_id`.
    pub channel_id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputChannelConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputChannelConstructor")
            .field("channel_id", &self.channel_id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputChannelFromMessageConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::InputPeer,
    /// Field `msg_id`.
    pub msg_id: i32,
    /// Field `channel_id`.
    pub channel_id: i64,
}
impl std::fmt::Debug for InputChannelFromMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputChannelFromMessageConstructor")
            .field("peer", &self.peer)
            .field("msg_id", &self.msg_id)
            .field("channel_id", &self.channel_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct MessageRangeConstructor {
    /// Field `min_id`.
    pub min_id: i32,
    /// Field `max_id`.
    pub max_id: i32,
}
impl std::fmt::Debug for MessageRangeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageRangeConstructor")
            .field("min_id", &self.min_id)
            .field("max_id", &self.max_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelMessagesFilterEmptyConstructor {
}
impl std::fmt::Debug for ChannelMessagesFilterEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelMessagesFilterEmptyConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelMessagesFilterConstructor {
    /// Field `exclude_new_messages`.
    pub exclude_new_messages: bool,
    /// Field `ranges`.
    pub ranges: Vec<crate::generated::types::MessageRange>,
}
impl std::fmt::Debug for ChannelMessagesFilterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelMessagesFilterConstructor")
            .field("exclude_new_messages", &self.exclude_new_messages)
            .field("ranges", &self.ranges)
            .finish()
    }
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
        let flags_out: u32 = if self.exclude_new_messages { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000002 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000002)); }
        let exclude_new_messages = flags & (1u32 << 1) != 0;
        let ranges = <Vec<crate::generated::types::MessageRange>>::deserialize_depth(input, depth)?;
        Ok(Self { exclude_new_messages, ranges })
    }
}
/// `channelParticipant` combinator.
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `subscription_until_date`.
    pub subscription_until_date: Option<i32>,
    /// Field `rank`.
    pub rank: Option<crate::ByteString>,
}
impl std::fmt::Debug for ChannelParticipantConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantConstructor")
            .field("user_id", &self.user_id)
            .field("date", &self.date)
            .field("subscription_until_date", &self.subscription_until_date)
            .field("rank", &self.rank)
            .finish()
    }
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
        let flags_out: u32 = if self.subscription_until_date.is_some() { 1u32 << 0 } else { 0 } | if self.rank.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000005 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000005)); }
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let subscription_until_date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let rank = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { user_id, date, subscription_until_date, rank })
    }
}
/// `channelParticipantSelf` combinator.
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantSelfConstructor {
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
impl std::fmt::Debug for ChannelParticipantSelfConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantSelfConstructor")
            .field("via_request", &self.via_request)
            .field("user_id", &self.user_id)
            .field("inviter_id", &self.inviter_id)
            .field("date", &self.date)
            .field("subscription_until_date", &self.subscription_until_date)
            .field("rank", &self.rank)
            .finish()
    }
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
        let flags_out: u32 = if self.via_request { 1u32 << 0 } else { 0 } | if self.subscription_until_date.is_some() { 1u32 << 1 } else { 0 } | if self.rank.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let via_request = flags & (1u32 << 0) != 0;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let inviter_id = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let subscription_until_date = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let rank = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { via_request, user_id, inviter_id, date, subscription_until_date, rank })
    }
}
/// `channelParticipantCreator` combinator.
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantCreatorConstructor {
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `admin_rights`.
    pub admin_rights: crate::generated::types::ChatAdminRights,
    /// Field `rank`.
    pub rank: Option<crate::ByteString>,
}
impl std::fmt::Debug for ChannelParticipantCreatorConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantCreatorConstructor")
            .field("user_id", &self.user_id)
            .field("admin_rights", &self.admin_rights)
            .field("rank", &self.rank)
            .finish()
    }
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
        let flags_out: u32 = if self.rank.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let admin_rights = <crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?;
        let rank = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { user_id, admin_rights, rank })
    }
}
/// Fields sharing bit 1 of `flags` in `channelParticipantAdmin`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantAdminConstructorFlags1 {
    /// Field `inviter_id`.
    pub inviter_id: i64,
}
impl std::fmt::Debug for ChannelParticipantAdminConstructorFlags1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantAdminConstructorFlags1")
            .field("inviter_id", &self.inviter_id)
            .finish()
    }
}
/// `channelParticipantAdmin` combinator.
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantAdminConstructor {
    /// Field `can_edit`.
    pub can_edit: bool,
    /// Shared-bit group for bit 1 of `flags`.
    pub self_: Option<ChannelParticipantAdminConstructorFlags1>,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `promoted_by`.
    pub promoted_by: i64,
    /// Field `date`.
    pub date: i32,
    /// Field `admin_rights`.
    pub admin_rights: crate::generated::types::ChatAdminRights,
    /// Field `rank`.
    pub rank: Option<crate::ByteString>,
}
impl std::fmt::Debug for ChannelParticipantAdminConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantAdminConstructor")
            .field("can_edit", &self.can_edit)
            .field("self_", &self.self_)
            .field("user_id", &self.user_id)
            .field("promoted_by", &self.promoted_by)
            .field("date", &self.date)
            .field("admin_rights", &self.admin_rights)
            .field("rank", &self.rank)
            .finish()
    }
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
        let flags_out: u32 = if self.can_edit { 1u32 << 0 } else { 0 } | if self.self_.is_some() { 1u32 << 1 } else { 0 } | if self.rank.is_some() { 1u32 << 2 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.user_id.serialize(out);
        if let Some(g) = &self.self_ {
            g.inviter_id.serialize(out);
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
        if flags & !0x00000007 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000007)); }
        let can_edit = flags & (1u32 << 0) != 0;
        let user_id = <i64>::deserialize_depth(input, depth)?;
        let inviter_id = if flags & (1u32 << 1) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let promoted_by = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let admin_rights = <crate::generated::types::ChatAdminRights>::deserialize_depth(input, depth)?;
        let rank = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { can_edit, self_: inviter_id.map(|inviter_id| ChannelParticipantAdminConstructorFlags1 { inviter_id }), user_id, promoted_by, date, admin_rights, rank })
    }
}
/// `channelParticipantBanned` combinator.
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantBannedConstructor {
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
impl std::fmt::Debug for ChannelParticipantBannedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantBannedConstructor")
            .field("left", &self.left)
            .field("peer", &self.peer)
            .field("kicked_by", &self.kicked_by)
            .field("date", &self.date)
            .field("banned_rights", &self.banned_rights)
            .field("rank", &self.rank)
            .finish()
    }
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
        let flags_out: u32 = if self.left { 1u32 << 0 } else { 0 } | if self.rank.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000005 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000005)); }
        let left = flags & (1u32 << 0) != 0;
        let peer = <crate::generated::types::Peer>::deserialize_depth(input, depth)?;
        let kicked_by = <i64>::deserialize_depth(input, depth)?;
        let date = <i32>::deserialize_depth(input, depth)?;
        let banned_rights = <crate::generated::types::ChatBannedRights>::deserialize_depth(input, depth)?;
        let rank = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { left, peer, kicked_by, date, banned_rights, rank })
    }
}
/// `channelParticipantLeft` combinator.
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantLeftConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
}
impl std::fmt::Debug for ChannelParticipantLeftConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantLeftConstructor")
            .field("peer", &self.peer)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantsRecentConstructor {
}
impl std::fmt::Debug for ChannelParticipantsRecentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantsRecentConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantsAdminsConstructor {
}
impl std::fmt::Debug for ChannelParticipantsAdminsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantsAdminsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantsKickedConstructor {
    /// Field `q`.
    pub q: crate::ByteString,
}
impl std::fmt::Debug for ChannelParticipantsKickedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantsKickedConstructor")
            .field("q", &self.q)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantsBotsConstructor {
}
impl std::fmt::Debug for ChannelParticipantsBotsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantsBotsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantsBannedConstructor {
    /// Field `q`.
    pub q: crate::ByteString,
}
impl std::fmt::Debug for ChannelParticipantsBannedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantsBannedConstructor")
            .field("q", &self.q)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantsSearchConstructor {
    /// Field `q`.
    pub q: crate::ByteString,
}
impl std::fmt::Debug for ChannelParticipantsSearchConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantsSearchConstructor")
            .field("q", &self.q)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantsContactsConstructor {
    /// Field `q`.
    pub q: crate::ByteString,
}
impl std::fmt::Debug for ChannelParticipantsContactsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantsContactsConstructor")
            .field("q", &self.q)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct ChannelParticipantsMentionsConstructor {
    /// Field `q`.
    pub q: Option<crate::ByteString>,
    /// Field `top_msg_id`.
    pub top_msg_id: Option<i32>,
}
impl std::fmt::Debug for ChannelParticipantsMentionsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChannelParticipantsMentionsConstructor")
            .field("q", &self.q)
            .field("top_msg_id", &self.top_msg_id)
            .finish()
    }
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
        let flags_out: u32 = if self.q.is_some() { 1u32 << 0 } else { 0 } | if self.top_msg_id.is_some() { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let q = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let top_msg_id = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { q, top_msg_id })
    }
}
/// `inputBotInlineMessageMediaAuto` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotInlineMessageMediaAutoConstructor {
    /// Field `invert_media`.
    pub invert_media: bool,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl std::fmt::Debug for InputBotInlineMessageMediaAutoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineMessageMediaAutoConstructor")
            .field("invert_media", &self.invert_media)
            .field("message", &self.message)
            .field("entities", &self.entities)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.invert_media { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x0000000e != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000e)); }
        let invert_media = flags & (1u32 << 3) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { invert_media, message, entities, reply_markup })
    }
}
/// `inputBotInlineMessageText` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotInlineMessageTextConstructor {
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
impl std::fmt::Debug for InputBotInlineMessageTextConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineMessageTextConstructor")
            .field("no_webpage", &self.no_webpage)
            .field("invert_media", &self.invert_media)
            .field("message", &self.message)
            .field("entities", &self.entities)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.no_webpage { 1u32 << 0 } else { 0 } | if self.invert_media { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let no_webpage = flags & (1u32 << 0) != 0;
        let invert_media = flags & (1u32 << 3) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { no_webpage, invert_media, message, entities, reply_markup })
    }
}
/// `inputBotInlineMessageMediaGeo` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotInlineMessageMediaGeoConstructor {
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
impl std::fmt::Debug for InputBotInlineMessageMediaGeoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineMessageMediaGeoConstructor")
            .field("geo_point", &self.geo_point)
            .field("heading", &self.heading)
            .field("period", &self.period)
            .field("proximity_notification_radius", &self.proximity_notification_radius)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.heading.is_some() { 1u32 << 0 } else { 0 } | if self.period.is_some() { 1u32 << 1 } else { 0 } | if self.proximity_notification_radius.is_some() { 1u32 << 3 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let geo_point = <crate::generated::types::InputGeoPoint>::deserialize_depth(input, depth)?;
        let heading = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let period = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let proximity_notification_radius = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { geo_point, heading, period, proximity_notification_radius, reply_markup })
    }
}
/// `inputBotInlineMessageMediaVenue` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotInlineMessageMediaVenueConstructor {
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
impl std::fmt::Debug for InputBotInlineMessageMediaVenueConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineMessageMediaVenueConstructor")
            .field("geo_point", &self.geo_point)
            .field("title", &self.title)
            .field("address", &self.address)
            .field("provider", &self.provider)
            .field("venue_id", &self.venue_id)
            .field("venue_type", &self.venue_type)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000004 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000004)); }
        let geo_point = <crate::generated::types::InputGeoPoint>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let address = <crate::ByteString>::deserialize_depth(input, depth)?;
        let provider = <crate::ByteString>::deserialize_depth(input, depth)?;
        let venue_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let venue_type = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { geo_point, title, address, provider, venue_id, venue_type, reply_markup })
    }
}
/// `inputBotInlineMessageMediaContact` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotInlineMessageMediaContactConstructor {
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
impl std::fmt::Debug for InputBotInlineMessageMediaContactConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineMessageMediaContactConstructor")
            .field("phone_number", &self.phone_number)
            .field("first_name", &self.first_name)
            .field("last_name", &self.last_name)
            .field("vcard", &self.vcard)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000004 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000004)); }
        let phone_number = <crate::ByteString>::deserialize_depth(input, depth)?;
        let first_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let last_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let vcard = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { phone_number, first_name, last_name, vcard, reply_markup })
    }
}
/// `inputBotInlineMessageGame` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotInlineMessageGameConstructor {
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl std::fmt::Debug for InputBotInlineMessageGameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineMessageGameConstructor")
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000004 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000004)); }
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { reply_markup })
    }
}
/// `inputBotInlineMessageMediaInvoice` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotInlineMessageMediaInvoiceConstructor {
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
impl std::fmt::Debug for InputBotInlineMessageMediaInvoiceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineMessageMediaInvoiceConstructor")
            .field("title", &self.title)
            .field("description", &self.description)
            .field("photo", &self.photo)
            .field("invoice", &self.invoice)
            .field("payload", &format_args!("<redacted>"))
            .field("provider", &self.provider)
            .field("provider_data", &self.provider_data)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.photo.is_some() { 1u32 << 0 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000005 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000005)); }
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::InputWebDocument>::deserialize_depth(input, depth)?) } else { None };
        let invoice = <crate::generated::types::Invoice>::deserialize_depth(input, depth)?;
        let payload = <crate::Bytes>::deserialize_depth(input, depth)?;
        let provider = <crate::ByteString>::deserialize_depth(input, depth)?;
        let provider_data = <crate::generated::types::DataJSON>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { title, description, photo, invoice, payload, provider, provider_data, reply_markup })
    }
}
/// `inputBotInlineMessageMediaWebPage` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotInlineMessageMediaWebPageConstructor {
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
impl std::fmt::Debug for InputBotInlineMessageMediaWebPageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineMessageMediaWebPageConstructor")
            .field("invert_media", &self.invert_media)
            .field("force_large_media", &self.force_large_media)
            .field("force_small_media", &self.force_small_media)
            .field("optional", &self.optional)
            .field("message", &self.message)
            .field("entities", &self.entities)
            .field("url", &self.url)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.invert_media { 1u32 << 3 } else { 0 } | if self.force_large_media { 1u32 << 4 } else { 0 } | if self.force_small_media { 1u32 << 5 } else { 0 } | if self.optional { 1u32 << 6 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x0000007e != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000007e)); }
        let invert_media = flags & (1u32 << 3) != 0;
        let force_large_media = flags & (1u32 << 4) != 0;
        let force_small_media = flags & (1u32 << 5) != 0;
        let optional = flags & (1u32 << 6) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { invert_media, force_large_media, force_small_media, optional, message, entities, url, reply_markup })
    }
}
/// `inputBotInlineResult` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotInlineResultConstructor {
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
impl std::fmt::Debug for InputBotInlineResultConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineResultConstructor")
            .field("id", &self.id)
            .field("type_", &self.type_)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("url", &self.url)
            .field("thumb", &self.thumb)
            .field("content", &self.content)
            .field("send_message", &self.send_message)
            .finish()
    }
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
        let flags_out: u32 = if self.title.is_some() { 1u32 << 1 } else { 0 } | if self.description.is_some() { 1u32 << 2 } else { 0 } | if self.url.is_some() { 1u32 << 3 } else { 0 } | if self.thumb.is_some() { 1u32 << 4 } else { 0 } | if self.content.is_some() { 1u32 << 5 } else { 0 };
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
        if flags & !0x0000003e != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000003e)); }
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let url = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let thumb = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::InputWebDocument>::deserialize_depth(input, depth)?) } else { None };
        let content = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::InputWebDocument>::deserialize_depth(input, depth)?) } else { None };
        let send_message = <crate::generated::types::InputBotInlineMessage>::deserialize_depth(input, depth)?;
        Ok(Self { id, type_, title, description, url, thumb, content, send_message })
    }
}
/// `inputBotInlineResultPhoto` combinator.
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for InputBotInlineResultPhotoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineResultPhotoConstructor")
            .field("id", &self.id)
            .field("type_", &self.type_)
            .field("photo", &self.photo)
            .field("send_message", &self.send_message)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputBotInlineResultDocumentConstructor {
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
impl std::fmt::Debug for InputBotInlineResultDocumentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineResultDocumentConstructor")
            .field("id", &self.id)
            .field("type_", &self.type_)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("document", &self.document)
            .field("send_message", &self.send_message)
            .finish()
    }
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
        let flags_out: u32 = if self.title.is_some() { 1u32 << 1 } else { 0 } | if self.description.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000006 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000006)); }
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let document = <crate::generated::types::InputDocument>::deserialize_depth(input, depth)?;
        let send_message = <crate::generated::types::InputBotInlineMessage>::deserialize_depth(input, depth)?;
        Ok(Self { id, type_, title, description, document, send_message })
    }
}
/// `inputBotInlineResultGame` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotInlineResultGameConstructor {
    /// Field `id`.
    pub id: crate::ByteString,
    /// Field `short_name`.
    pub short_name: crate::ByteString,
    /// Field `send_message`.
    pub send_message: crate::generated::types::InputBotInlineMessage,
}
impl std::fmt::Debug for InputBotInlineResultGameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineResultGameConstructor")
            .field("id", &self.id)
            .field("short_name", &self.short_name)
            .field("send_message", &self.send_message)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct BotInlineMessageMediaAutoConstructor {
    /// Field `invert_media`.
    pub invert_media: bool,
    /// Field `message`.
    pub message: crate::ByteString,
    /// Field `entities`.
    pub entities: Option<Vec<crate::generated::types::MessageEntity>>,
    /// Field `reply_markup`.
    pub reply_markup: Option<crate::generated::types::ReplyMarkup>,
}
impl std::fmt::Debug for BotInlineMessageMediaAutoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotInlineMessageMediaAutoConstructor")
            .field("invert_media", &self.invert_media)
            .field("message", &self.message)
            .field("entities", &self.entities)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.invert_media { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x0000000e != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000e)); }
        let invert_media = flags & (1u32 << 3) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { invert_media, message, entities, reply_markup })
    }
}
/// `botInlineMessageText` combinator.
#[derive(Clone, PartialEq)]
pub struct BotInlineMessageTextConstructor {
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
impl std::fmt::Debug for BotInlineMessageTextConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotInlineMessageTextConstructor")
            .field("no_webpage", &self.no_webpage)
            .field("invert_media", &self.invert_media)
            .field("message", &self.message)
            .field("entities", &self.entities)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.no_webpage { 1u32 << 0 } else { 0 } | if self.invert_media { 1u32 << 3 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let no_webpage = flags & (1u32 << 0) != 0;
        let invert_media = flags & (1u32 << 3) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { no_webpage, invert_media, message, entities, reply_markup })
    }
}
/// `botInlineMessageMediaGeo` combinator.
#[derive(Clone, PartialEq)]
pub struct BotInlineMessageMediaGeoConstructor {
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
impl std::fmt::Debug for BotInlineMessageMediaGeoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotInlineMessageMediaGeoConstructor")
            .field("geo", &self.geo)
            .field("heading", &self.heading)
            .field("period", &self.period)
            .field("proximity_notification_radius", &self.proximity_notification_radius)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.heading.is_some() { 1u32 << 0 } else { 0 } | if self.period.is_some() { 1u32 << 1 } else { 0 } | if self.proximity_notification_radius.is_some() { 1u32 << 3 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let geo = <crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?;
        let heading = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let period = if flags & (1u32 << 1) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let proximity_notification_radius = if flags & (1u32 << 3) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { geo, heading, period, proximity_notification_radius, reply_markup })
    }
}
/// `botInlineMessageMediaVenue` combinator.
#[derive(Clone, PartialEq)]
pub struct BotInlineMessageMediaVenueConstructor {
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
impl std::fmt::Debug for BotInlineMessageMediaVenueConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotInlineMessageMediaVenueConstructor")
            .field("geo", &self.geo)
            .field("title", &self.title)
            .field("address", &self.address)
            .field("provider", &self.provider)
            .field("venue_id", &self.venue_id)
            .field("venue_type", &self.venue_type)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000004 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000004)); }
        let geo = <crate::generated::types::GeoPoint>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let address = <crate::ByteString>::deserialize_depth(input, depth)?;
        let provider = <crate::ByteString>::deserialize_depth(input, depth)?;
        let venue_id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let venue_type = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { geo, title, address, provider, venue_id, venue_type, reply_markup })
    }
}
/// `botInlineMessageMediaContact` combinator.
#[derive(Clone, PartialEq)]
pub struct BotInlineMessageMediaContactConstructor {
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
impl std::fmt::Debug for BotInlineMessageMediaContactConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotInlineMessageMediaContactConstructor")
            .field("phone_number", &self.phone_number)
            .field("first_name", &self.first_name)
            .field("last_name", &self.last_name)
            .field("vcard", &self.vcard)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x00000004 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000004)); }
        let phone_number = <crate::ByteString>::deserialize_depth(input, depth)?;
        let first_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let last_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let vcard = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { phone_number, first_name, last_name, vcard, reply_markup })
    }
}
/// `botInlineMessageMediaInvoice` combinator.
#[derive(Clone, PartialEq)]
pub struct BotInlineMessageMediaInvoiceConstructor {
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
impl std::fmt::Debug for BotInlineMessageMediaInvoiceConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotInlineMessageMediaInvoiceConstructor")
            .field("shipping_address_requested", &self.shipping_address_requested)
            .field("test", &self.test)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("photo", &self.photo)
            .field("currency", &self.currency)
            .field("total_amount", &self.total_amount)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.shipping_address_requested { 1u32 << 1 } else { 0 } | if self.test { 1u32 << 3 } else { 0 } | if self.photo.is_some() { 1u32 << 0 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let shipping_address_requested = flags & (1u32 << 1) != 0;
        let test = flags & (1u32 << 3) != 0;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::WebDocument>::deserialize_depth(input, depth)?) } else { None };
        let currency = <crate::ByteString>::deserialize_depth(input, depth)?;
        let total_amount = <i64>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { shipping_address_requested, test, title, description, photo, currency, total_amount, reply_markup })
    }
}
/// `botInlineMessageMediaWebPage` combinator.
#[derive(Clone, PartialEq)]
pub struct BotInlineMessageMediaWebPageConstructor {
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
impl std::fmt::Debug for BotInlineMessageMediaWebPageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotInlineMessageMediaWebPageConstructor")
            .field("invert_media", &self.invert_media)
            .field("force_large_media", &self.force_large_media)
            .field("force_small_media", &self.force_small_media)
            .field("manual", &self.manual)
            .field("safe", &self.safe)
            .field("message", &self.message)
            .field("entities", &self.entities)
            .field("url", &self.url)
            .field("reply_markup", &self.reply_markup)
            .finish()
    }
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
        let flags_out: u32 = if self.invert_media { 1u32 << 3 } else { 0 } | if self.force_large_media { 1u32 << 4 } else { 0 } | if self.force_small_media { 1u32 << 5 } else { 0 } | if self.manual { 1u32 << 7 } else { 0 } | if self.safe { 1u32 << 8 } else { 0 } | if self.entities.is_some() { 1u32 << 1 } else { 0 } | if self.reply_markup.is_some() { 1u32 << 2 } else { 0 };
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
        if flags & !0x000001be != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000001be)); }
        let invert_media = flags & (1u32 << 3) != 0;
        let force_large_media = flags & (1u32 << 4) != 0;
        let force_small_media = flags & (1u32 << 5) != 0;
        let manual = flags & (1u32 << 7) != 0;
        let safe = flags & (1u32 << 8) != 0;
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 1) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let url = <crate::ByteString>::deserialize_depth(input, depth)?;
        let reply_markup = if flags & (1u32 << 2) != 0 { Some(<crate::generated::types::ReplyMarkup>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { invert_media, force_large_media, force_small_media, manual, safe, message, entities, url, reply_markup })
    }
}
/// `botInlineResult` combinator.
#[derive(Clone, PartialEq)]
pub struct BotInlineResultConstructor {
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
impl std::fmt::Debug for BotInlineResultConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotInlineResultConstructor")
            .field("id", &self.id)
            .field("type_", &self.type_)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("url", &self.url)
            .field("thumb", &self.thumb)
            .field("content", &self.content)
            .field("send_message", &self.send_message)
            .finish()
    }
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
        let flags_out: u32 = if self.title.is_some() { 1u32 << 1 } else { 0 } | if self.description.is_some() { 1u32 << 2 } else { 0 } | if self.url.is_some() { 1u32 << 3 } else { 0 } | if self.thumb.is_some() { 1u32 << 4 } else { 0 } | if self.content.is_some() { 1u32 << 5 } else { 0 };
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
        if flags & !0x0000003e != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000003e)); }
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let url = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let thumb = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::WebDocument>::deserialize_depth(input, depth)?) } else { None };
        let content = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::WebDocument>::deserialize_depth(input, depth)?) } else { None };
        let send_message = <crate::generated::types::BotInlineMessage>::deserialize_depth(input, depth)?;
        Ok(Self { id, type_, title, description, url, thumb, content, send_message })
    }
}
/// `botInlineMediaResult` combinator.
#[derive(Clone, PartialEq)]
pub struct BotInlineMediaResultConstructor {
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
impl std::fmt::Debug for BotInlineMediaResultConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BotInlineMediaResultConstructor")
            .field("id", &self.id)
            .field("type_", &self.type_)
            .field("photo", &self.photo)
            .field("document", &self.document)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("send_message", &self.send_message)
            .finish()
    }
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
        let flags_out: u32 = if self.photo.is_some() { 1u32 << 0 } else { 0 } | if self.document.is_some() { 1u32 << 1 } else { 0 } | if self.title.is_some() { 1u32 << 2 } else { 0 } | if self.description.is_some() { 1u32 << 3 } else { 0 };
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
        if flags & !0x0000000f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000000f)); }
        let id = <crate::ByteString>::deserialize_depth(input, depth)?;
        let type_ = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Photo>::deserialize_depth(input, depth)?) } else { None };
        let document = if flags & (1u32 << 1) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        let title = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let description = if flags & (1u32 << 3) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let send_message = <crate::generated::types::BotInlineMessage>::deserialize_depth(input, depth)?;
        Ok(Self { id, type_, photo, document, title, description, send_message })
    }
}
/// `exportedMessageLink` combinator.
#[derive(Clone, PartialEq)]
pub struct ExportedMessageLinkConstructor {
    /// Field `link`.
    pub link: crate::ByteString,
    /// Field `html`.
    pub html: crate::ByteString,
}
impl std::fmt::Debug for ExportedMessageLinkConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExportedMessageLinkConstructor")
            .field("link", &self.link)
            .field("html", &self.html)
            .finish()
    }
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
/// Fields sharing bit 4 of `flags` in `messageFwdHeader`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct MessageFwdHeaderConstructorFlags4 {
    /// Field `saved_from_peer`.
    pub saved_from_peer: crate::generated::types::Peer,
    /// Field `saved_from_msg_id`.
    pub saved_from_msg_id: i32,
}
impl std::fmt::Debug for MessageFwdHeaderConstructorFlags4 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageFwdHeaderConstructorFlags4")
            .field("saved_from_peer", &self.saved_from_peer)
            .field("saved_from_msg_id", &self.saved_from_msg_id)
            .finish()
    }
}
/// `messageFwdHeader` combinator.
#[derive(Clone, PartialEq)]
pub struct MessageFwdHeaderConstructor {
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
    /// Shared-bit group for bit 4 of `flags`.
    pub flags_bit4: Option<MessageFwdHeaderConstructorFlags4>,
    /// Field `saved_from_id`.
    pub saved_from_id: Option<crate::generated::types::Peer>,
    /// Field `saved_from_name`.
    pub saved_from_name: Option<crate::ByteString>,
    /// Field `saved_date`.
    pub saved_date: Option<i32>,
    /// Field `psa_type`.
    pub psa_type: Option<crate::ByteString>,
}
impl std::fmt::Debug for MessageFwdHeaderConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageFwdHeaderConstructor")
            .field("imported", &self.imported)
            .field("saved_out", &self.saved_out)
            .field("from_id", &self.from_id)
            .field("from_name", &self.from_name)
            .field("date", &self.date)
            .field("channel_post", &self.channel_post)
            .field("post_author", &self.post_author)
            .field("flags_bit4", &self.flags_bit4)
            .field("saved_from_id", &self.saved_from_id)
            .field("saved_from_name", &self.saved_from_name)
            .field("saved_date", &self.saved_date)
            .field("psa_type", &self.psa_type)
            .finish()
    }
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
        let flags_out: u32 = if self.imported { 1u32 << 7 } else { 0 } | if self.saved_out { 1u32 << 11 } else { 0 } | if self.from_id.is_some() { 1u32 << 0 } else { 0 } | if self.from_name.is_some() { 1u32 << 5 } else { 0 } | if self.channel_post.is_some() { 1u32 << 2 } else { 0 } | if self.post_author.is_some() { 1u32 << 3 } else { 0 } | if self.flags_bit4.is_some() { 1u32 << 4 } else { 0 } | if self.saved_from_id.is_some() { 1u32 << 8 } else { 0 } | if self.saved_from_name.is_some() { 1u32 << 9 } else { 0 } | if self.saved_date.is_some() { 1u32 << 10 } else { 0 } | if self.psa_type.is_some() { 1u32 << 6 } else { 0 };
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
        if let Some(g) = &self.flags_bit4 {
            g.saved_from_peer.serialize(out);
        }
        if let Some(g) = &self.flags_bit4 {
            g.saved_from_msg_id.serialize(out);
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
        if flags & !0x00000ffd != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000ffd)); }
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
        Ok(Self { imported, saved_out, from_id, from_name, date, channel_post, post_author, flags_bit4: match (saved_from_peer, saved_from_msg_id) { (Some(saved_from_peer), Some(saved_from_msg_id)) => Some(MessageFwdHeaderConstructorFlags4 { saved_from_peer, saved_from_msg_id }), _ => None }, saved_from_id, saved_from_name, saved_date, psa_type })
    }
}
/// `inputBotInlineMessageID` combinator.
#[derive(Clone, PartialEq)]
pub struct InputBotInlineMessageIDConstructor {
    /// Field `dc_id`.
    pub dc_id: i32,
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputBotInlineMessageIDConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineMessageIDConstructor")
            .field("dc_id", &self.dc_id)
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for InputBotInlineMessageID64Constructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputBotInlineMessageID64Constructor")
            .field("dc_id", &self.dc_id)
            .field("owner_id", &self.owner_id)
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InlineBotSwitchPMConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
    /// Field `start_param`.
    pub start_param: crate::ByteString,
}
impl std::fmt::Debug for InlineBotSwitchPMConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InlineBotSwitchPMConstructor")
            .field("text", &self.text)
            .field("start_param", &self.start_param)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerConstructor {
    /// Field `peer`.
    pub peer: crate::generated::types::Peer,
    /// Field `rating`.
    pub rating: f64,
}
impl std::fmt::Debug for TopPeerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerConstructor")
            .field("peer", &self.peer)
            .field("rating", &self.rating)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerCategoryBotsPMConstructor {
}
impl std::fmt::Debug for TopPeerCategoryBotsPMConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerCategoryBotsPMConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerCategoryBotsInlineConstructor {
}
impl std::fmt::Debug for TopPeerCategoryBotsInlineConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerCategoryBotsInlineConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerCategoryCorrespondentsConstructor {
}
impl std::fmt::Debug for TopPeerCategoryCorrespondentsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerCategoryCorrespondentsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerCategoryGroupsConstructor {
}
impl std::fmt::Debug for TopPeerCategoryGroupsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerCategoryGroupsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerCategoryChannelsConstructor {
}
impl std::fmt::Debug for TopPeerCategoryChannelsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerCategoryChannelsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerCategoryPhoneCallsConstructor {
}
impl std::fmt::Debug for TopPeerCategoryPhoneCallsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerCategoryPhoneCallsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerCategoryForwardUsersConstructor {
}
impl std::fmt::Debug for TopPeerCategoryForwardUsersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerCategoryForwardUsersConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerCategoryForwardChatsConstructor {
}
impl std::fmt::Debug for TopPeerCategoryForwardChatsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerCategoryForwardChatsConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerCategoryBotsAppConstructor {
}
impl std::fmt::Debug for TopPeerCategoryBotsAppConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerCategoryBotsAppConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerCategoryBotsGuestChatConstructor {
}
impl std::fmt::Debug for TopPeerCategoryBotsGuestChatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerCategoryBotsGuestChatConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TopPeerCategoryPeersConstructor {
    /// Field `category`.
    pub category: crate::generated::types::TopPeerCategory,
    /// Field `count`.
    pub count: i32,
    /// Field `peers`.
    pub peers: Vec<crate::generated::types::TopPeer>,
}
impl std::fmt::Debug for TopPeerCategoryPeersConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TopPeerCategoryPeersConstructor")
            .field("category", &self.category)
            .field("count", &self.count)
            .field("peers", &self.peers)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct DraftMessageEmptyConstructor {
    /// Field `date`.
    pub date: Option<i32>,
}
impl std::fmt::Debug for DraftMessageEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DraftMessageEmptyConstructor")
            .field("date", &self.date)
            .finish()
    }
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
        let flags_out: u32 = if self.date.is_some() { 1u32 << 0 } else { 0 };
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let date = if flags & (1u32 << 0) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { date })
    }
}
/// `draftMessage` combinator.
#[derive(Clone, PartialEq)]
pub struct DraftMessageConstructor {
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
impl std::fmt::Debug for DraftMessageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DraftMessageConstructor")
            .field("no_webpage", &self.no_webpage)
            .field("invert_media", &self.invert_media)
            .field("reply_to", &self.reply_to)
            .field("message", &self.message)
            .field("entities", &self.entities)
            .field("media", &self.media)
            .field("date", &self.date)
            .field("effect", &self.effect)
            .field("suggested_post", &self.suggested_post)
            .finish()
    }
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
        let flags_out: u32 = if self.no_webpage { 1u32 << 1 } else { 0 } | if self.invert_media { 1u32 << 6 } else { 0 } | if self.reply_to.is_some() { 1u32 << 4 } else { 0 } | if self.entities.is_some() { 1u32 << 3 } else { 0 } | if self.media.is_some() { 1u32 << 5 } else { 0 } | if self.effect.is_some() { 1u32 << 7 } else { 0 } | if self.suggested_post.is_some() { 1u32 << 8 } else { 0 };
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
        if flags & !0x000001fa != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x000001fa)); }
        let no_webpage = flags & (1u32 << 1) != 0;
        let invert_media = flags & (1u32 << 6) != 0;
        let reply_to = if flags & (1u32 << 4) != 0 { Some(<crate::generated::types::InputReplyTo>::deserialize_depth(input, depth)?) } else { None };
        let message = <crate::ByteString>::deserialize_depth(input, depth)?;
        let entities = if flags & (1u32 << 3) != 0 { Some(<Vec<crate::generated::types::MessageEntity>>::deserialize_depth(input, depth)?) } else { None };
        let media = if flags & (1u32 << 5) != 0 { Some(<crate::generated::types::InputMedia>::deserialize_depth(input, depth)?) } else { None };
        let date = <i32>::deserialize_depth(input, depth)?;
        let effect = if flags & (1u32 << 7) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let suggested_post = if flags & (1u32 << 8) != 0 { Some(<crate::generated::types::SuggestedPost>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { no_webpage, invert_media, reply_to, message, entities, media, date, effect, suggested_post })
    }
}
/// `stickerSetCovered` combinator.
#[derive(Clone, PartialEq)]
pub struct StickerSetCoveredConstructor {
    /// Field `set`.
    pub set: crate::generated::types::StickerSet,
    /// Field `cover`.
    pub cover: crate::generated::types::Document,
}
impl std::fmt::Debug for StickerSetCoveredConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StickerSetCoveredConstructor")
            .field("set", &self.set)
            .field("cover", &self.cover)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct StickerSetMultiCoveredConstructor {
    /// Field `set`.
    pub set: crate::generated::types::StickerSet,
    /// Field `covers`.
    pub covers: Vec<crate::generated::types::Document>,
}
impl std::fmt::Debug for StickerSetMultiCoveredConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StickerSetMultiCoveredConstructor")
            .field("set", &self.set)
            .field("covers", &self.covers)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for StickerSetFullCoveredConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StickerSetFullCoveredConstructor")
            .field("set", &self.set)
            .field("packs", &self.packs)
            .field("keywords", &format_args!("<redacted>"))
            .field("documents", &self.documents)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct StickerSetNoCoveredConstructor {
    /// Field `set`.
    pub set: crate::generated::types::StickerSet,
}
impl std::fmt::Debug for StickerSetNoCoveredConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StickerSetNoCoveredConstructor")
            .field("set", &self.set)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for MaskCoordsConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MaskCoordsConstructor")
            .field("n", &self.n)
            .field("x", &self.x)
            .field("y", &self.y)
            .field("zoom", &self.zoom)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickeredMediaPhotoConstructor {
    /// Field `id`.
    pub id: crate::generated::types::InputPhoto,
}
impl std::fmt::Debug for InputStickeredMediaPhotoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickeredMediaPhotoConstructor")
            .field("id", &self.id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputStickeredMediaDocumentConstructor {
    /// Field `id`.
    pub id: crate::generated::types::InputDocument,
}
impl std::fmt::Debug for InputStickeredMediaDocumentConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputStickeredMediaDocumentConstructor")
            .field("id", &self.id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct GameConstructor {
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
impl std::fmt::Debug for GameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .field("short_name", &self.short_name)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("photo", &self.photo)
            .field("document", &self.document)
            .finish()
    }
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let id = <i64>::deserialize_depth(input, depth)?;
        let access_hash = <i64>::deserialize_depth(input, depth)?;
        let short_name = <crate::ByteString>::deserialize_depth(input, depth)?;
        let title = <crate::ByteString>::deserialize_depth(input, depth)?;
        let description = <crate::ByteString>::deserialize_depth(input, depth)?;
        let photo = <crate::generated::types::Photo>::deserialize_depth(input, depth)?;
        let document = if flags & (1u32 << 0) != 0 { Some(<crate::generated::types::Document>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { id, access_hash, short_name, title, description, photo, document })
    }
}
/// `inputGameID` combinator.
#[derive(Clone, PartialEq)]
pub struct InputGameIDConstructor {
    /// Field `id`.
    pub id: i64,
    /// Field `access_hash`.
    pub access_hash: i64,
}
impl std::fmt::Debug for InputGameIDConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputGameIDConstructor")
            .field("id", &self.id)
            .field("access_hash", &format_args!("<redacted>"))
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct InputGameShortNameConstructor {
    /// Field `bot_id`.
    pub bot_id: crate::generated::types::InputUser,
    /// Field `short_name`.
    pub short_name: crate::ByteString,
}
impl std::fmt::Debug for InputGameShortNameConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputGameShortNameConstructor")
            .field("bot_id", &self.bot_id)
            .field("short_name", &self.short_name)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct HighScoreConstructor {
    /// Field `pos`.
    pub pos: i32,
    /// Field `user_id`.
    pub user_id: i64,
    /// Field `score`.
    pub score: i32,
}
impl std::fmt::Debug for HighScoreConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HighScoreConstructor")
            .field("pos", &self.pos)
            .field("user_id", &self.user_id)
            .field("score", &self.score)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextEmptyConstructor {
}
impl std::fmt::Debug for TextEmptyConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextEmptyConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextPlainConstructor {
    /// Field `text`.
    pub text: crate::ByteString,
}
impl std::fmt::Debug for TextPlainConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextPlainConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextBoldConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for TextBoldConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextBoldConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextItalicConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for TextItalicConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextItalicConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextUnderlineConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for TextUnderlineConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextUnderlineConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextStrikeConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for TextStrikeConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextStrikeConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextFixedConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for TextFixedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextFixedConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextUrlConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `webpage_id`.
    pub webpage_id: i64,
}
impl std::fmt::Debug for TextUrlConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextUrlConstructor")
            .field("text", &self.text)
            .field("url", &self.url)
            .field("webpage_id", &self.webpage_id)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextEmailConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `email`.
    pub email: crate::ByteString,
}
impl std::fmt::Debug for TextEmailConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextEmailConstructor")
            .field("text", &self.text)
            .field("email", &self.email)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextConcatConstructor {
    /// Field `texts`.
    pub texts: Vec<crate::generated::types::RichText>,
}
impl std::fmt::Debug for TextConcatConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextConcatConstructor")
            .field("texts", &self.texts)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextSubscriptConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for TextSubscriptConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextSubscriptConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextSuperscriptConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for TextSuperscriptConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextSuperscriptConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextMarkedConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for TextMarkedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextMarkedConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextPhoneConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `phone`.
    pub phone: crate::ByteString,
}
impl std::fmt::Debug for TextPhoneConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextPhoneConstructor")
            .field("text", &self.text)
            .field("phone", &self.phone)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextImageConstructor {
    /// Field `document_id`.
    pub document_id: i64,
    /// Field `w`.
    pub w: i32,
    /// Field `h`.
    pub h: i32,
}
impl std::fmt::Debug for TextImageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextImageConstructor")
            .field("document_id", &self.document_id)
            .field("w", &self.w)
            .field("h", &self.h)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct TextAnchorConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `name`.
    pub name: crate::ByteString,
}
impl std::fmt::Debug for TextAnchorConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextAnchorConstructor")
            .field("text", &self.text)
            .field("name", &self.name)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockUnsupportedConstructor {
}
impl std::fmt::Debug for PageBlockUnsupportedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockUnsupportedConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockTitleConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageBlockTitleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockTitleConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockSubtitleConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageBlockSubtitleConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockSubtitleConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockAuthorDateConstructor {
    /// Field `author`.
    pub author: crate::generated::types::RichText,
    /// Field `published_date`.
    pub published_date: i32,
}
impl std::fmt::Debug for PageBlockAuthorDateConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockAuthorDateConstructor")
            .field("author", &self.author)
            .field("published_date", &self.published_date)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockHeaderConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageBlockHeaderConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockHeaderConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockSubheaderConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageBlockSubheaderConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockSubheaderConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockParagraphConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageBlockParagraphConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockParagraphConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockPreformattedConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `language`.
    pub language: crate::ByteString,
}
impl std::fmt::Debug for PageBlockPreformattedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockPreformattedConstructor")
            .field("text", &self.text)
            .field("language", &self.language)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockFooterConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageBlockFooterConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockFooterConstructor")
            .field("text", &self.text)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockDividerConstructor {
}
impl std::fmt::Debug for PageBlockDividerConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockDividerConstructor")
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockAnchorConstructor {
    /// Field `name`.
    pub name: crate::ByteString,
}
impl std::fmt::Debug for PageBlockAnchorConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockAnchorConstructor")
            .field("name", &self.name)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockListConstructor {
    /// Field `items`.
    pub items: Vec<crate::generated::types::PageListItem>,
}
impl std::fmt::Debug for PageBlockListConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockListConstructor")
            .field("items", &self.items)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockBlockquoteConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `caption`.
    pub caption: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageBlockBlockquoteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockBlockquoteConstructor")
            .field("text", &self.text)
            .field("caption", &self.caption)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockPullquoteConstructor {
    /// Field `text`.
    pub text: crate::generated::types::RichText,
    /// Field `caption`.
    pub caption: crate::generated::types::RichText,
}
impl std::fmt::Debug for PageBlockPullquoteConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockPullquoteConstructor")
            .field("text", &self.text)
            .field("caption", &self.caption)
            .finish()
    }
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
/// Fields sharing bit 0 of `flags` in `pageBlockPhoto`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct PageBlockPhotoConstructorFlags0 {
    /// Field `url`.
    pub url: crate::ByteString,
    /// Field `webpage_id`.
    pub webpage_id: i64,
}
impl std::fmt::Debug for PageBlockPhotoConstructorFlags0 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockPhotoConstructorFlags0")
            .field("url", &self.url)
            .field("webpage_id", &self.webpage_id)
            .finish()
    }
}
/// `pageBlockPhoto` combinator.
#[derive(Clone, PartialEq)]
pub struct PageBlockPhotoConstructor {
    /// Field `photo_id`.
    pub photo_id: i64,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
    /// Shared-bit group for bit 0 of `flags`.
    pub flags_bit0: Option<PageBlockPhotoConstructorFlags0>,
}
impl std::fmt::Debug for PageBlockPhotoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockPhotoConstructor")
            .field("photo_id", &self.photo_id)
            .field("caption", &self.caption)
            .field("flags_bit0", &self.flags_bit0)
            .finish()
    }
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
        let flags_out: u32 = if self.flags_bit0.is_some() { 1u32 << 0 } else { 0 };
        out.extend_from_slice(&flags_out.to_le_bytes());
        self.photo_id.serialize(out);
        self.caption.serialize(out);
        if let Some(g) = &self.flags_bit0 {
            g.url.serialize(out);
        }
        if let Some(g) = &self.flags_bit0 {
            g.webpage_id.serialize(out);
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
        if flags & !0x00000001 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000001)); }
        let photo_id = <i64>::deserialize_depth(input, depth)?;
        let caption = <crate::generated::types::PageCaption>::deserialize_depth(input, depth)?;
        let url = if flags & (1u32 << 0) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let webpage_id = if flags & (1u32 << 0) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        Ok(Self { photo_id, caption, flags_bit0: match (url, webpage_id) { (Some(url), Some(webpage_id)) => Some(PageBlockPhotoConstructorFlags0 { url, webpage_id }), _ => None } })
    }
}
/// `pageBlockVideo` combinator.
#[derive(Clone, PartialEq)]
pub struct PageBlockVideoConstructor {
    /// Field `autoplay`.
    pub autoplay: bool,
    /// Field `loop`.
    pub loop_: bool,
    /// Field `video_id`.
    pub video_id: i64,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl std::fmt::Debug for PageBlockVideoConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockVideoConstructor")
            .field("autoplay", &self.autoplay)
            .field("loop_", &self.loop_)
            .field("video_id", &self.video_id)
            .field("caption", &self.caption)
            .finish()
    }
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
        let flags_out: u32 = if self.autoplay { 1u32 << 0 } else { 0 } | if self.loop_ { 1u32 << 1 } else { 0 };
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
        if flags & !0x00000003 != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x00000003)); }
        let autoplay = flags & (1u32 << 0) != 0;
        let loop_ = flags & (1u32 << 1) != 0;
        let video_id = <i64>::deserialize_depth(input, depth)?;
        let caption = <crate::generated::types::PageCaption>::deserialize_depth(input, depth)?;
        Ok(Self { autoplay, loop_, video_id, caption })
    }
}
/// `pageBlockCover` combinator.
#[derive(Clone, PartialEq)]
pub struct PageBlockCoverConstructor {
    /// Field `cover`.
    pub cover: crate::generated::types::PageBlock,
}
impl std::fmt::Debug for PageBlockCoverConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockCoverConstructor")
            .field("cover", &self.cover)
            .finish()
    }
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
/// Fields sharing bit 5 of `flags` in `pageBlockEmbed`; presence of the group is the bit.
#[derive(Clone, PartialEq)]
pub struct PageBlockEmbedConstructorFlags5 {
    /// Field `w`.
    pub w: i32,
    /// Field `h`.
    pub h: i32,
}
impl std::fmt::Debug for PageBlockEmbedConstructorFlags5 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockEmbedConstructorFlags5")
            .field("w", &self.w)
            .field("h", &self.h)
            .finish()
    }
}
/// `pageBlockEmbed` combinator.
#[derive(Clone, PartialEq)]
pub struct PageBlockEmbedConstructor {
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
    /// Shared-bit group for bit 5 of `flags`.
    pub flags_bit5: Option<PageBlockEmbedConstructorFlags5>,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl std::fmt::Debug for PageBlockEmbedConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockEmbedConstructor")
            .field("full_width", &self.full_width)
            .field("allow_scrolling", &self.allow_scrolling)
            .field("url", &self.url)
            .field("html", &self.html)
            .field("poster_photo_id", &self.poster_photo_id)
            .field("flags_bit5", &self.flags_bit5)
            .field("caption", &self.caption)
            .finish()
    }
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
        let flags_out: u32 = if self.full_width { 1u32 << 0 } else { 0 } | if self.allow_scrolling { 1u32 << 3 } else { 0 } | if self.url.is_some() { 1u32 << 1 } else { 0 } | if self.html.is_some() { 1u32 << 2 } else { 0 } | if self.poster_photo_id.is_some() { 1u32 << 4 } else { 0 } | if self.flags_bit5.is_some() { 1u32 << 5 } else { 0 };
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
        if let Some(g) = &self.flags_bit5 {
            g.w.serialize(out);
        }
        if let Some(g) = &self.flags_bit5 {
            g.h.serialize(out);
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
        if flags & !0x0000003f != 0 { return Err(crate::Error::UnknownFlagBits(flags & !0x0000003f)); }
        let full_width = flags & (1u32 << 0) != 0;
        let allow_scrolling = flags & (1u32 << 3) != 0;
        let url = if flags & (1u32 << 1) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let html = if flags & (1u32 << 2) != 0 { Some(<crate::ByteString>::deserialize_depth(input, depth)?) } else { None };
        let poster_photo_id = if flags & (1u32 << 4) != 0 { Some(<i64>::deserialize_depth(input, depth)?) } else { None };
        let w = if flags & (1u32 << 5) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let h = if flags & (1u32 << 5) != 0 { Some(<i32>::deserialize_depth(input, depth)?) } else { None };
        let caption = <crate::generated::types::PageCaption>::deserialize_depth(input, depth)?;
        Ok(Self { full_width, allow_scrolling, url, html, poster_photo_id, flags_bit5: match (w, h) { (Some(w), Some(h)) => Some(PageBlockEmbedConstructorFlags5 { w, h }), _ => None }, caption })
    }
}
/// `pageBlockEmbedPost` combinator.
#[derive(Clone, PartialEq)]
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
impl std::fmt::Debug for PageBlockEmbedPostConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockEmbedPostConstructor")
            .field("url", &self.url)
            .field("webpage_id", &self.webpage_id)
            .field("author_photo_id", &self.author_photo_id)
            .field("author", &self.author)
            .field("date", &self.date)
            .field("blocks", &self.blocks)
            .field("caption", &self.caption)
            .finish()
    }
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
#[derive(Clone, PartialEq)]
pub struct PageBlockCollageConstructor {
    /// Field `items`.
    pub items: Vec<crate::generated::types::PageBlock>,
    /// Field `caption`.
    pub caption: crate::generated::types::PageCaption,
}
impl std::fmt::Debug for PageBlockCollageConstructor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageBlockCollageConstructor")
            .field("items", &self.items)
            .field("caption", &self.caption)
            .finish()
    }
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
