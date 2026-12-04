use crate::com::github::javaparser::utils::utils::Utils::nextWord;
use crate::com::github::javaparser::utils::utils::Utils::screamingToCamelCase;
use crate::com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription;
use java::util::Optional;

/// A block tag.
/// <p>
/// Typically they are found at the end of Javadoc comments.
/// <p>
/// Examples:
/// {@code @see AnotherClass}
/// {@code @since v0.0.1}
/// {@code @author Jim O'Java}
pub struct JavadocBlockTag {
	r#type: crate::com::github::javaparser::javadoc::javadoc_block_tag::Type,
	content: crate::com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription,
	name: java::util::Optional = Optional::empty(),
	tag_name: java::lang::String,
}

impl JavadocBlockTag {
	pub fn new(r#type: &crate::com::github::javaparser::javadoc::javadoc_block_tag::Type, content: &mut java::lang::String) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::javadoc::javadoc_block_tag::JavadocBlockTag {
		let mut self_ = JavadocBlockTag {
			r#type: null,
			content: null,
			tag_name: null,
			..
		};

		self_.type = r#type;
		self_.tagName = r#type.keyword;
		if r#type.has_name() {
			self_.name = Optional::of(&crate::com::github::javaparser::utils::utils::Utils::next_word(content));
			content = content.substring(&self_.name.get().length()).trim();
		}
		self_.content = JavadocDescription::parse_text(content)?;
		self_
	}

	pub fn new(tag_name: &java::lang::String, content: &java::lang::String) -> crate::com::github::javaparser::javadoc::javadoc_block_tag::JavadocBlockTag {
		let mut self_ = JavadocBlockTag::new(&Type::from_name(tag_name), content);

		self_.tagName = tag_name;
		self_
	}

	pub fn create_param_block_tag(param_name: &java::lang::String, content: &java::lang::String) -> crate::com::github::javaparser::javadoc::javadoc_block_tag::JavadocBlockTag {
		return JavadocBlockTag::new(crate::com::github::javaparser::javadoc::javadoc_block_tag::Type::Param, param_name + " " + content);
	}

	pub fn get_type(&self) -> crate::com::github::javaparser::javadoc::javadoc_block_tag::Type {
		return self.r#type;
	}

	pub fn get_content(&self) -> crate::com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription {
		return self.content;
	}

	pub fn get_name(&self) -> java::util::Optional {
		return self.name;
	}

	pub fn get_tag_name(&self) -> java::lang::String {
		return self.tag_name;
	}

	pub fn to_text(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append("@");
		sb.append(self.tag_name);
		self.name.ifPresent(|s| sb.append(" ").append(s));
		if !self.content.is_empty() {
			sb.append(" ");
			sb.append(&self.content.to_text());
		}
		return sb.toString();
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: JavadocBlockTag = o as JavadocBlockTag;
		if self.r#type != that.type {
			return false;
		}
		if !self.content.equals(that.content) {
			return false;
		}
		return self.name.equals(that.name);
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = self.r#type.hashCode();
		result = 31 * result + self.content.hash_code();
		result = 31 * result + self.name.hashCode();
		return result;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "JavadocBlockTag{" + "type=" + self.r#type + ", content='" + self.content + '\'' + ", name=" + self.name + '}';
	}
}

/// The type of tag: it could either correspond to a known tag (param, return, etc.) or represent
/// an unknown tag.
pub enum Type {
	Author,
	Deprecated,
	Exception,
	Param,
	Return,
	See,
	Serial,
	SerialData,
	SerialField,
	Since,
	Throws,
	Version,
	Unknown
}