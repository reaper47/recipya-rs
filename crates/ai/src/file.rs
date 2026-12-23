/// A binary file transferred as base64-encoded text.
pub struct BinaryFile {
    pub content_type: String,
    pub b64_content: String,
    pub name: String,
}
