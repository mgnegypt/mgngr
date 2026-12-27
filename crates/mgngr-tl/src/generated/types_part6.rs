/// `WebViewResult` type.
#[derive(Debug, Clone, PartialEq)]
pub enum WebViewResult {
    /// `webViewResultUrl`.
    WebViewResultUrl(Box<crate::generated::types::WebViewResultUrlConstructor>),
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

