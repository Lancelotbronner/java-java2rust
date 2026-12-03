use crate::com::github::javaparser::utils::position_utils::PositionUtils::sortByBeginPosition;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::comments::comment::Comment;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;
use java::util::LinkedList;
use java::util::List;

pub struct CsmOrphanCommentsEnding;

impl CsmOrphanCommentsEnding {
	pub fn pretty_print(&self, node: &crate::com::github::javaparser::ast::node::Node, printer: &crate::com::github::javaparser::printer::source_printer::SourcePrinter) {
		let everything: List = LinkedList::new();
		everything.addAll(&node.get_child_nodes());
		crate::com::github::javaparser::utils::position_utils::PositionUtils::sort_by_begin_position(everything);
		if everything.isEmpty() {
			return;
		}
		let mut comments_at_end: i32 = 0;
		let mut finding_comments: bool = true;
		while finding_comments && comments_at_end < everything.size() {
			let last: Node = everything.get(everything.size() - 1 - comments_at_end);
			finding_comments = (java::lang::instance_of::<Comment>(last));
			if finding_comments {
				comments_at_end += 1;
			}
		}
		for i in 0..comments_at_end {
			let c: Comment = everything.get(everything.size() - comments_at_end + i) as Comment;
			CsmComment::process(c, printer);
		}
	}
}

impl crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement for CsmOrphanCommentsEnding {}