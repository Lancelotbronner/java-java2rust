use crate::com::github::javaparser::utils::Utils::nextWord;
use crate::com::github::javaparser::utils::Utils::screamingToCamelCase;

/// An inline tag contained in a Javadoc description.
/// <p>
/// For example <code>{@link String}</code>
pub struct JavadocInlineTag {
	tag_name: java::lang::String,
	r#type: Type,
	content: java::lang::String,
}

impl JavadocInlineTag {
	pub fn from_text(text: &mut java::lang::String) -> com::github::javaparser::javadoc::description::javadoc_description_element::JavadocDescriptionElement {
		if !text.startsWith("{@") {
			return Err(IllegalArgumentException::new(&String::format("Expected to start with '{@'. Text '%s'", text)));
		}
		if !text.endsWith("}") {
			return Err(IllegalArgumentException::new(&String::format("Expected to end with '}'. Text '%s'", text)));
		}
		text = text.substring(2, text.length() - 1);
		let tag_name: String = com::github::javaparser::utils::utils::Utils::next_word(text);
		let r#type: Type = Type::from_name(tag_name);
		let content: String = text.substring(&tag_name.length());
		return JavadocInlineTag::new(tag_name, r#type, content);
	}

	pub fn new(tag_name: &java::lang::String, r#type: &Type, content: &java::lang::String) -> com::github::javaparser::javadoc::description::javadoc_inline_tag::JavadocInlineTag {
		self.tagName = tag_name;
		self.type = r#type;
		self.content = content;
	}

	pub fn get_type(&self) -> Type {
		return self.r#type;
	}

	pub fn get_content(&self) -> java::lang::String {
		return self.content;
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.tag_name;
	}

	pub fn to_text(&self) -> java::lang::String {
		return format!("{@{a0 = self.tag_name}{a1 = self.content}}");
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: JavadocInlineTag = o as JavadocInlineTag;
		if if self.tag_name != null { !self.tag_name.equals(that.tagName) } else { that.tagName != null } {
			return false;
		}
		if self.r#type != that.type {
			return false;
		}
		return if self.content != null { self.content.equals(that.content) } else { that.content == null };
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = if self.tag_name != null { self.tag_name.hashCode() } else { 0 };
		result = 31 * result + (if self.r#type != null { self.r#type.hashCode() } else { 0 });
		result = 31 * result + (if self.content != null { self.content.hashCode() } else { 0 });
		return result;
	}

	pub fn to_string(&self) -> java::lang::String {
		return format!("JavadocInlineTag{tagName='{a0 = self.tag_name}{a1 = '\''}, type={a2 = self.r#type}, content='{a3 = self.content}{a4 = '\''}{a5 = '}'}");
	}
}

impl com::github::javaparser::javadoc::description::javadoc_description_element::JavadocDescriptionElement for JavadocInlineTag {}

/// The type of tag: it could either correspond to a known tag (code, docRoot, etc.) or represent
/// an unknown tag.
pub enum Type {
	Code,
	DocRoot,
	InheritDoc,
	Link,
	Linkplain,
	Literal,
	Value,
	SystemProperty,
	Unknown
}