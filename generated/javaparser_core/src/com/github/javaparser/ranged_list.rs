use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;

/// Helper class for {@link GeneratedJavaParser}
struct RangedList<T> {
	range: crate::com::github::javaparser::token_range::TokenRange = TokenRange::new(crate::com::github::javaparser::java_token::INVALID, crate::com::github::javaparser::java_token::INVALID),
	list: crate::com::github::javaparser::ast::node_list::NodeList,
}

impl<T> RangedList {
	fn new(list: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ranged_list::RangedList {
		let mut self_ = RangedList {
			list: null,
			..
		};

		self_.list = list;
		self_
	}

	fn begin_at(&mut self, begin: &crate::com::github::javaparser::java_token::JavaToken) /* thrown(java.lang.AssertionError) */ {
		self.range = self.range.with_begin(begin)?;
	}

	fn end_at(&mut self, end: &crate::com::github::javaparser::java_token::JavaToken) /* thrown(java.lang.AssertionError) */ {
		self.range = self.range.with_end(end)?;
	}

	fn add(&mut self, t: T) {
		if self.list == null {
			self.list = NodeList::new();
		}
		self.list.add(t);
	}
}