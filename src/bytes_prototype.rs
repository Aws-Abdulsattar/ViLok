#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactDecimal {
    pub unscaled: i128,
    pub scale: u32,
}

impl ExactDecimal {
    pub fn integer(value: i128) -> Self {
        Self {
            unscaled: value,
            scale: 0,
        }
    }

    pub fn new(unscaled: i128, scale: u32) -> Self {
        Self { unscaled, scale }
    }

    pub const MAX_SCALE: u32 = 18;

    pub fn to_exact_byte(self, one_based_index: usize) -> Result<u8, BytesError> {
        if self.scale > Self::MAX_SCALE {
            return Err(BytesError::new(format!(
                "Decimal scale {} at index {one_based_index} exceeds maximum scale {}",
                self.scale,
                Self::MAX_SCALE
            )));
        }
        let mut unscaled = self.unscaled;
        let mut scale = self.scale;
        while scale > 0 {
            if unscaled % 10 != 0 {
                return Err(BytesError::new(format!(
                    "Byte value at index {one_based_index} must be a whole integer in 0..=255, not a fractional number"
                )));
            }
            unscaled /= 10;
            scale -= 1;
        }
        if (0..=255).contains(&unscaled) {
            Ok(unscaled as u8)
        } else {
            Err(BytesError::new(format!(
                "Byte value at index {one_based_index} is out of range (expected 0..=255, got {unscaled})"
            )))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytesError {
    pub message: String,
}

impl BytesError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteSeq {
    bytes: Vec<u8>,
}

impl ByteSeq {
    pub fn from_decimals(inputs: &[ExactDecimal], max_bytes: usize) -> Result<Self, BytesError> {
        if inputs.len() > max_bytes {
            return Err(BytesError::new(format!(
                "Byte sequence exceeds limit ({} bytes > {} bytes)",
                inputs.len(),
                max_bytes
            )));
        }

        let mut out = Vec::with_capacity(inputs.len());
        for (pos, item) in inputs.iter().enumerate() {
            out.push(item.to_exact_byte(pos + 1)?);
        }

        Ok(Self { bytes: out })
    }

    pub fn from_utf8_text(text: &str, max_bytes: usize) -> Result<Self, BytesError> {
        let len = text.len();
        if len > max_bytes {
            return Err(BytesError::new(format!(
                "UTF-8 byte length exceeds limit ({len} bytes > {max_bytes} bytes)"
            )));
        }
        let mut out = Vec::with_capacity(len);
        out.extend_from_slice(text.as_bytes());
        Ok(Self { bytes: out })
    }

    pub fn to_utf8_text(&self, max_bytes: usize) -> Result<String, BytesError> {
        let len = self.bytes.len();
        if len > max_bytes {
            return Err(BytesError::new(format!(
                "Decoded text exceeds limit ({len} bytes > {max_bytes} bytes)"
            )));
        }
        std::str::from_utf8(&self.bytes)
            .map(str::to_owned)
            .map_err(|err| {
                BytesError::new(format!(
                    "Invalid UTF-8 byte sequence at byte index {}",
                    err.valid_up_to() + 1
                ))
            })
    }

    pub fn byte_len(&self) -> usize {
        self.bytes.len()
    }

    pub fn byte_at_one_based(&self, index: usize) -> Result<u8, BytesError> {
        if index == 0 || index > self.bytes.len() {
            return Err(BytesError::new(format!(
                "Byte index {index} is out of range for length {}",
                self.bytes.len()
            )));
        }
        Ok(self.bytes[index - 1])
    }

    #[allow(dead_code)]
    pub fn as_slice(&self) -> &[u8] {
        &self.bytes
    }
}
