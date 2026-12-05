use crate::com::github::javaparser::printer::concretesyntaxmodel::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::printer::concrete_syntax_model::ConcreteSyntaxModel;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;
use java::util::Collection;
use java::util::Iterator;

pub struct CsmList {
	property: ObservableProperty,
	separator_post: CsmElement,
	separator_pre: CsmElement,
	preceeding: CsmElement,
	following: CsmElement,
}

impl CsmList {
	pub fn get_property(&self) -> ObservableProperty {
		return self.property;
	}

	pub fn get_separator_post(&self) -> CsmElement {
		return self.separator_post;
	}

	pub fn get_separator_pre(&self) -> CsmElement {
		return self.separator_pre;
	}

	pub fn get_preceeding(&self) -> CsmElement {
		return self.preceeding;
	}

	pub fn get_following(&self) -> CsmElement {
		return self.following;
	}

	pub fn new(property: &ObservableProperty, separator: &CsmElement) -> CsmList {
		CsmList::new(property, CsmNone::new(), separator, CsmNone::new(), CsmNone::new())
	}

	pub fn new(property: &ObservableProperty) -> CsmList {
		CsmList::new(property, CsmNone::new(), CsmNone::new(), CsmNone::new(), CsmNone::new())
	}

	pub fn new(property: &ObservableProperty, separator_pre: &CsmElement, separator_post: &CsmElement, preceeding: &CsmElement, following: &CsmElement) -> CsmList {
		let mut self_ = CsmList {
			property: null,
			separator_post: null,
			separator_pre: null,
			preceeding: null,
			following: null,
		};

		self_.property = property;
		self_.separatorPre = separator_pre;
		self_.separatorPost = separator_post;
		self_.preceeding = preceeding;
		self_.following = following;
		self_
	}

	pub fn pretty_print(&self, node: &Node, printer: &SourcePrinter) /* thrown(java.lang.RuntimeException) */ {
		if self.property.is_about_nodes() {
			let node_list: NodeList<? extends Node> = self.property.get_value_as_multiple_reference(node)?;
			if node_list == null {
				return;
			}
			if !node_list.is_empty() && self.preceeding != null {
				self.preceeding.pretty_print(node, printer);
			}
			for i in 0..node_list.size() {
				if self.separator_pre != null && i != 0 {
					self.separator_pre.pretty_print(node, printer);
				}
				ConcreteSyntaxModel::generic_pretty_print(&node_list.get(i), printer);
				if self.separator_post != null && i != (node_list.size() - 1) {
					self.separator_post.pretty_print(node, printer);
				}
			}
			if !node_list.is_empty() && self.following != null {
				self.following.pretty_print(node, printer);
			}
		} else {
			let values: Collection = self.property.get_value_as_collection(node)?;
			if values == null {
				return;
			}
			if !values.isEmpty() && self.preceeding != null {
				self.preceeding.pretty_print(node, printer);
			}
			{
				let mut it: Iterator = values.iterator();
				while it.hasNext() {
					if self.separator_pre != null && it.hasNext() {
						self.separator_pre.pretty_print(node, printer);
					}
					printer.print(&PrintingHelper::print_to_string(&it.next()));
					if self.separator_post != null && it.hasNext() {
						self.separator_post.pretty_print(node, printer);
					}
				}
			}
			if !values.isEmpty() && self.following != null {
				self.following.pretty_print(node, printer);
			}
		}
	}

	pub fn to_string(&self) -> String {
		return String::format("%s(property:%s)", &self.getClass().getSimpleName(), &self.get_property());
	}
}

impl CsmElement for CsmList {}