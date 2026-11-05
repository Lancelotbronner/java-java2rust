use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::comments::comment::Comment;
use crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment;
use crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment;
use crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
use crate::com::github::javaparser::javadoc::javadoc::Javadoc;
use java::util::Optional;

/// A node that can be documented with a Javadoc comment.
pub trait NodeWithJavadoc<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_comment(&self) -> java::util::Optional;

	fn set_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> crate::com::github::javaparser::ast::node::Node;

	/// Gets the JavadocComment for this node. You can set the JavadocComment by calling setJavadocComment passing a
	/// JavadocComment.
	/// @return The JavadocComment for this node wrapped in an optional as it may be absent.
	fn get_javadoc_comment(&self) -> java::util::Optional {
		return self.get_comment().filter(|comment| java::lang::instance_of::<JavadocComment>(comment)).map(|comment| comment as JavadocComment);
	}

	/// Gets the Javadoc for this node. You can set the Javadoc by calling setJavadocComment passing a Javadoc.
	/// @return The Javadoc for this node wrapped in an optional as it may be absent.
	fn get_javadoc(&self) -> java::util::Optional {
		return self.get_javadoc_comment().map(JavadocComment::parse);
	}

	/// Set a JavadocComment for this node
	fn set_javadoc_comment(&self, comment: &java::lang::String, is_markdown_comment: bool) -> N {
		let javadoc_comment: JavadocComment = if is_markdown_comment { MarkdownComment::new(comment) } else { TraditionalJavadocComment::new(comment) };
		return self.set_javadoc_comment(javadoc_comment);
	}

	/// Set a JavadocComment for this node
	fn set_javadoc_comment(&self, comment: &java::lang::String) -> N {
		return self.set_javadoc_comment(comment, false);
	}

	fn set_javadoc_comment(&self, comment: &crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment) -> N {
		self.set_comment(comment);
		return self as N;
	}

	fn set_javadoc_comment(&self, indentation: &java::lang::String, javadoc: &crate::com::github::javaparser::javadoc::javadoc::Javadoc) -> N {
		return self.set_javadoc_comment(&javadoc.to_comment(indentation)?);
	}

	fn set_javadoc_comment(&self, javadoc: &crate::com::github::javaparser::javadoc::javadoc::Javadoc) -> N {
		return self.set_javadoc_comment(&javadoc.to_comment());
	}

	fn remove_java_doc_comment(&self) -> bool {
		return self.has_java_doc_comment() && self.get_comment().get().remove();
	}

	fn has_java_doc_comment(&self) -> bool {
		return self.get_comment().isPresent() && java::lang::instance_of::<JavadocComment>(self.get_comment().get());
	}
}