use crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment;
use crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment;
use crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
use crate::com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::util::LinkedList;
use java::util::List;

/// The structured content of a single Javadoc comment.
/// <p>
/// It is composed by a description and a list of block tags.
/// <p>
/// An example would be the text contained in this very Javadoc comment. At the moment
/// of this writing this comment does not contain any block tags (such as {@code @see AnotherClass})
pub struct Javadoc {
	description: crate::com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription,
	block_tags: java::util::List,
	is_markdown_comment: bool,
}

impl Javadoc {
	pub fn new(description: &crate::com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription) -> crate::com::github::javaparser::javadoc::javadoc::Javadoc {
		let mut self_ = Javadoc {
			description: null,
			block_tags: null,
			is_markdown_comment: false,
		};

		self_.description = description;
		self_.blockTags = LinkedList::new();
		self_
	}

	pub fn new(description: &crate::com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription, is_markdown_comment: bool) -> crate::com::github::javaparser::javadoc::javadoc::Javadoc {
		let mut self_ = Javadoc::new(description);

		self_.isMarkdownComment = is_markdown_comment;
		self_
	}

	pub fn add_block_tag(&self, block_tag: &crate::com::github::javaparser::javadoc::javadoc_block_tag::JavadocBlockTag) -> crate::com::github::javaparser::javadoc::javadoc::Javadoc {
		self.blockTags.add(block_tag);
		return self;
	}

	/// For tags like "@return good things" where
	/// tagName is "return",
	/// and the rest is content.
	pub fn add_block_tag(&self, tag_name: &java::lang::String, content: &java::lang::String) -> crate::com::github::javaparser::javadoc::javadoc::Javadoc {
		return self.add_block_tag(JavadocBlockTag::new(tag_name, content));
	}

	/// For tags like "@param abc this is a parameter" where
	/// tagName is "param",
	/// parameter is "abc"
	/// and the rest is content.
	pub fn add_block_tag(&self, tag_name: &java::lang::String, parameter: &java::lang::String, content: &java::lang::String) -> crate::com::github::javaparser::javadoc::javadoc::Javadoc {
		return self.add_block_tag(tag_name, parameter + " " + content);
	}

	pub fn add_block_tag(&self, tag_name: &java::lang::String) -> crate::com::github::javaparser::javadoc::javadoc::Javadoc {
		return self.add_block_tag(tag_name, "");
	}

	/// Return the text content of the document. It does not containing trailing spaces and asterisks
	/// at the start of the line.
	pub fn to_text(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		if !self.description.is_empty() {
			sb.append(&self.description.to_text());
			sb.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
		}
		if !self.block_tags.isEmpty() {
			sb.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
		}
		self.block_tags.forEach(|bt| {
			sb.append(&bt.to_text());
			sb.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
		});
		return sb.toString();
	}

	/// Create a JavadocComment, by formatting the text of the Javadoc using no indentation (expecting the pretty printer to do the formatting.)
	pub fn to_comment(&self) -> crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment {
		return self.to_comment("")?;
	}

	/// Create a JavadocComment, by formatting the text of the Javadoc using the given indentation.
	pub fn to_comment(&self, indentation: &java::lang::String) -> crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment {
		for c in indentation.toCharArray() {
			if !Character::isWhitespace(c) {
				return Err(IllegalArgumentException::new("The indentation string should be composed only by whitespace characters"));
			}
		}
		let sb: StringBuilder = StringBuilder::new();
		sb.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
		/* final */ let text: String = self.to_text();
		let comment_prefix: String = if self.is_markdown_comment { "/// " } else { " * " };
		if !text.isEmpty() {
			for line in text.split(&crate::com::github::javaparser::utils::line_separator::LineSeparator::System.as_raw_string()) {
				sb.append(indentation);
				sb.append(comment_prefix);
				sb.append(line);
				sb.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
			}
		}
		if self.is_markdown_comment {
			return MarkdownComment::new(&sb.toString());
		} else {
			sb.append(indentation);
			sb.append(" ");
			return TraditionalJavadocComment::new(&sb.toString());
		}
	}

	pub fn get_description(&self) -> crate::com::github::javaparser::javadoc::description::javadoc_description::JavadocDescription {
		return self.description;
	}

	/// @return the current List of associated JavadocBlockTags
	pub fn get_block_tags(&self) -> java::util::List {
		return self.blockTags;
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let document: Javadoc = o as Javadoc;
		return self.description.equals(document.description) && self.block_tags.equals(document.blockTags);
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = self.description.hash_code();
		result = 31 * result + self.block_tags.hashCode();
		return result;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "Javadoc{" + "description=" + self.description + ", blockTags=" + self.block_tags + '}';
	}
}