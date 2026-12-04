use crate::com::github::javaparser::ast::node::Node::NODE_BY_BEGIN_POSITION;
use crate::com::github::javaparser::range::Range;
use java::util::Collection;
use java::util::Set;
use java::util::TreeSet;
use java::util::stream::Collectors;

/// The comments contained in a certain parsed piece of source code.
pub struct CommentsCollection {
	comments: java::util::TreeSet = TreeSet::new(crate::com::github::javaparser::ast::node::NODE_BY_BEGIN_POSITION),
}

impl CommentsCollection {
	pub fn new() -> crate::com::github::javaparser::ast::comments::comments_collection::CommentsCollection {
		let mut self_ = CommentsCollection {
			..
		};
		self_
	}

	pub fn new(comments_to_copy: &java::util::Collection) -> crate::com::github::javaparser::ast::comments::comments_collection::CommentsCollection {
		let mut self_ = CommentsCollection {
			..
		};

		self_.comments.addAll(comments_to_copy);
		self_
	}

	pub fn get_line_comments(&self) -> java::util::Set {
		return self.comments.stream().filter(|comment| java::lang::instance_of::<LineComment>(comment)).map(|comment| comment as LineComment).collect(&Collectors::toCollection(|| TreeSet::new(crate::com::github::javaparser::ast::node::NODE_BY_BEGIN_POSITION)));
	}

	pub fn get_block_comments(&self) -> java::util::Set {
		return self.comments.stream().filter(|comment| java::lang::instance_of::<BlockComment>(comment)).map(|comment| comment as BlockComment).collect(&Collectors::toCollection(|| TreeSet::new(crate::com::github::javaparser::ast::node::NODE_BY_BEGIN_POSITION)));
	}

	pub fn get_javadoc_comments(&self) -> java::util::Set {
		return self.comments.stream().filter(|comment| java::lang::instance_of::<JavadocComment>(comment)).map(|comment| comment as JavadocComment).collect(&Collectors::toCollection(|| TreeSet::new(crate::com::github::javaparser::ast::node::NODE_BY_BEGIN_POSITION)));
	}

	pub fn add_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) {
		self.comments.add(comment);
	}

	pub fn contains(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> bool {
		if !comment.has_range() {
			return false;
		}
		let comment_range: Range = comment.get_range().get();
		for c in self.get_comments() {
			if !c.has_range() {
				return false;
			}
			let c_range: Range = c.get_range().get();
			// it depends how \r and \n are calculated...
			if c_range.begin.equals(comment_range.begin) && c_range.end.line == comment_range.end.line && Math::abs(c_range.end.column - comment_range.end.column) < 2 {
				return true;
			}
		}
		return false;
	}

	pub fn get_comments(&self) -> java::util::TreeSet {
		return self.comments;
	}

	pub fn size(&self) -> i32 {
		return self.comments.size();
	}

	pub fn minus(&self, other: &crate::com::github::javaparser::ast::comments::comments_collection::CommentsCollection) -> crate::com::github::javaparser::ast::comments::comments_collection::CommentsCollection {
		let result: CommentsCollection = CommentsCollection::new();
		result.comments.addAll(&self.comments.stream().filter(|comment| !other.contains(comment)).collect(&Collectors::toList()));
		return result;
	}

	pub fn copy(&self) -> crate::com::github::javaparser::ast::comments::comments_collection::CommentsCollection {
		return CommentsCollection::new(self.comments);
	}
}