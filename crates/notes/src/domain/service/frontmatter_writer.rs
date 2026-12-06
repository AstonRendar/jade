use super::frontmatter::Frontmatter;
use super::yaml_writer::YamlWriter;
use crate::domain::value_object::Data;

#[derive(Debug, Clone, Copy, Default)]
pub struct FrontmatterWriter;

impl FrontmatterWriter {
    pub fn write(&self, content: &str, properties: &[(String, Data)]) -> String {
        let body = Frontmatter::split(content).body;
        if properties.is_empty() {
            return body.to_string();
        }
        let yaml = YamlWriter.write(&Data::Map(properties.to_vec()));
        format!("---\n{yaml}---\n{body}")
    }
}
