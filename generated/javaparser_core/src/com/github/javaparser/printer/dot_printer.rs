use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use java::util::stream::Collectors::toList;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel;
use crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::util::List;

/// Outputs a Graphviz diagram of the AST.
pub struct DotPrinter {
	node_count: i32,
	output_node_type: bool,
}

impl DotPrinter {
	pub fn new(output_node_type: bool) -> crate::com::github::javaparser::printer::dot_printer::DotPrinter {
		let mut self_ = DotPrinter {
			node_count: 0,
			output_node_type: false,
		};

		self_.outputNodeType = output_node_type;
		self_
	}

	pub fn output(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::String {
		self.node_count = 0;
		let output: StringBuilder = StringBuilder::new();
		output.append("digraph {");
		self.output(node, null, "root", output);
		output.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System + "}");
		return output.toString();
	}

	pub fn output(&mut self, node: &crate::com::github::javaparser::ast::node::Node, parent_node_name: &java::lang::String, name: &java::lang::String, builder: &java::lang::StringBuilder) /* thrown(java.lang.AssertionError | java.lang.NoSuchFieldError | java.lang.RuntimeException) */ {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(node)?;
		let meta_model: NodeMetaModel = node.get_meta_model();
		let all_property_meta_models: List = meta_model.get_all_property_meta_models();
		let attributes: List = all_property_meta_models.stream().filter(PropertyMetaModel::isAttribute).filter(PropertyMetaModel::isSingular).collect(&java::util::stream::Collectors::toList());
		let sub_nodes: List = all_property_meta_models.stream().filter(PropertyMetaModel::isNode).filter(PropertyMetaModel::isSingular).collect(&java::util::stream::Collectors::toList());
		let sub_lists: List = all_property_meta_models.stream().filter(PropertyMetaModel::isNodeList).collect(&java::util::stream::Collectors::toList());
		let nd_name: String = self.next_node_name();
		if self.output_node_type {
			builder.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System + nd_name + " [label=\"" + crate::com::github::javaparser::printer::dot_printer::DotPrinter::escape(name) + " (" + meta_model.get_type_name() + ")\"];");
		}else {builder.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System + nd_name + " [label=\"" + crate::com::github::javaparser::printer::dot_printer::DotPrinter::escape(name) + "\"];");
		}
		if parent_node_name != null {
			builder.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System + parent_node_name + " -> " + nd_name + ";");
		}
		for a in attributes {
			let attr_name: String = self.next_node_name();
			builder.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System + attr_name + " [label=\"" + crate::com::github::javaparser::printer::dot_printer::DotPrinter::escape(&a.get_name()) + "='" + crate::com::github::javaparser::printer::dot_printer::DotPrinter::escape(&a.get_value(node)?.toString()) + "'\"];");
			builder.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System + nd_name + " -> " + attr_name + ";");
		}
		for sn in sub_nodes {
			let nd: Node = sn.get_value(node)? as Node;
			if nd != null {
				self.output(nd, nd_name, &sn.get_name(), builder)?;
			}
		}
		for sl in sub_lists {
			let nl: NodeList<? extends Node> = sl.get_value(node)? as NodeList<? extends Node>;
			if nl != null && nl.is_non_empty() {
				let nd_lst_name: String = self.next_node_name();
				builder.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System + nd_lst_name + " [label=\"" + crate::com::github::javaparser::printer::dot_printer::DotPrinter::escape(&sl.get_name()) + "\"];");
				builder.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System + nd_name + " -> " + nd_lst_name + ";");
				let sl_name: String = sl.get_name().substring(0, sl.get_name().length() - 1);
				for nd in nl {
					self.output(nd, nd_lst_name, sl_name, builder)?;
				}
			}
		}
	}

	fn next_node_name(&mut self) -> java::lang::String {
		return "n" + ({ let node_count_ = self.node_count; self.node_count += 1; node_count_ });
	}

	fn escape(value: &java::lang::String) -> java::lang::String {
		return value.replace("\"", "\\\"");
	}
}