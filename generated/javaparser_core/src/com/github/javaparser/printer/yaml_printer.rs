use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use java::util::stream::Collectors::toList;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel;
use crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel;
use java::util::List;

/// Outputs a YAML file containing the AST meant for inspecting it.
pub struct YamlPrinter {
	output_node_type: bool,
}

impl YamlPrinter {
	const NUM_SPACES_FOR_INDENT: i32 = 4;

	pub fn new(output_node_type: bool) -> crate::com::github::javaparser::printer::yaml_printer::YamlPrinter {
		let mut self_ = YamlPrinter {
			output_node_type: false,
		};

		self_.outputNodeType = output_node_type;
		self_
	}

	pub fn output(&self, node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::String {
		let output: StringBuilder = StringBuilder::new();
		output.append("---");
		self.output(node, "root", 0, output);
		output.append(System::lineSeparator() + "...");
		return output.toString();
	}

	pub fn output(&self, node: &crate::com::github::javaparser::ast::node::Node, name: &java::lang::String, mut level: i32, builder: &java::lang::StringBuilder) /* thrown(java.lang.AssertionError | java.lang.NoSuchFieldError | java.lang.RuntimeException) */ {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(node)?;
		let meta_model: NodeMetaModel = node.get_meta_model();
		let all_property_meta_models: List = meta_model.get_all_property_meta_models();
		let attributes: List = all_property_meta_models.stream().filter(PropertyMetaModel::isAttribute).filter(PropertyMetaModel::isSingular).collect(&java::util::stream::Collectors::toList());
		let sub_nodes: List = all_property_meta_models.stream().filter(PropertyMetaModel::isNode).filter(PropertyMetaModel::isSingular).collect(&java::util::stream::Collectors::toList());
		let sub_lists: List = all_property_meta_models.stream().filter(PropertyMetaModel::isNodeList).collect(&java::util::stream::Collectors::toList());
		if self.output_node_type {
			builder.append(System::lineSeparator() + self.indent(level) + name + "(Type=" + meta_model.get_type_name() + "): ");
		}else {builder.append(System::lineSeparator() + self.indent(level) + name + ": ");
		}
		level += 1;
		for a in attributes {
			builder.append(System::lineSeparator() + self.indent(level) + a.get_name() + ": " + self.escape_value(&a.get_value(node)?.toString()));
		}
		for sn in sub_nodes {
			let nd: Node = sn.get_value(node)? as Node;
			if nd != null {
				self.output(nd, &sn.get_name(), level, builder)?;
			}
		}
		for sl in sub_lists {
			let nl: NodeList<? extends Node> = sl.get_value(node)? as NodeList<? extends Node>;
			if nl != null && nl.is_non_empty() {
				builder.append(System::lineSeparator() + self.indent(level) + sl.get_name() + ": ");
				let mut sl_name: String = sl.get_name();
				sl_name = if sl_name.endsWith("s") { sl_name.substring(0, sl.get_name().length() - 1) } else { sl_name };
				for nd in nl {
					self.output(nd, "- " + sl_name, level + 1, builder)?;
				}
			}
		}
	}

	fn indent(&self, level: i32) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		for i in 0..level {
			for j in 0..crate::com::github::javaparser::printer::yaml_printer::YamlPrinter::NUM_SPACES_FOR_INDENT {
				sb.append(" ");
			}
		}
		return sb.toString();
	}

	fn escape_value(&self, value: &java::lang::String) -> java::lang::String {
		return "\"" + value.replace("\\", "\\\\").replaceAll("\"", "\\\\\"").replace("\n", "\\n").replace("\r", "\\r").replace("\f", "\\f").replace("\b", "\\b").replace("\t", "\\t") + "\"";
	}

	pub fn print(node: &crate::com::github::javaparser::ast::node::Node) {
		System::out.println(&YamlPrinter::new(true).output(node));
	}
}