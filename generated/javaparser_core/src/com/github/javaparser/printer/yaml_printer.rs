use crate::com::github::javaparser::utils::Utils::assertNotNull;
use java::util::stream::Collectors::toList;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::NodeList;
use crate::com::github::javaparser::metamodel::NodeMetaModel;
use crate::com::github::javaparser::metamodel::PropertyMetaModel;
use java::util::List;

/// Outputs a YAML file containing the AST meant for inspecting it.
pub struct YamlPrinter {
	output_node_type: bool,
}

impl YamlPrinter {
	const NUM_SPACES_FOR_INDENT: i32 = 4;

	pub fn new(output_node_type: bool) -> com::github::javaparser::printer::yaml_printer::YamlPrinter {
		self.outputNodeType = output_node_type;
	}

	pub fn output(&self, node: &com::github::javaparser::ast::node::Node) -> java::lang::String {
		let output: StringBuilder = StringBuilder::new();
		output.append("---");
		self.output(node, "root", 0, output);
		output.append(format!("{a0 = System::lineSeparator()}..."));
		return output.toString();
	}

	pub fn output(&self, node: &com::github::javaparser::ast::node::Node, name: &java::lang::String, mut level: i32, builder: &java::lang::StringBuilder) /* thrown(java.lang.AssertionError | java.lang.NoSuchFieldError | java.lang.RuntimeException) */ {
		com::github::javaparser::utils::utils::Utils::assert_not_null(node)?;
		let meta_model: NodeMetaModel = node.get_meta_model();
		let all_property_meta_models: List<PropertyMetaModel> = meta_model.get_all_property_meta_models();
		let attributes: List<PropertyMetaModel> = all_property_meta_models.stream().filter(PropertyMetaModel::isAttribute).filter(PropertyMetaModel::isSingular).collect(&java::util::stream::Collectors::toList());
		let sub_nodes: List<PropertyMetaModel> = all_property_meta_models.stream().filter(PropertyMetaModel::isNode).filter(PropertyMetaModel::isSingular).collect(&java::util::stream::Collectors::toList());
		let sub_lists: List<PropertyMetaModel> = all_property_meta_models.stream().filter(PropertyMetaModel::isNodeList).collect(&java::util::stream::Collectors::toList());
		if self.output_node_type {
			builder.append(format!("{a0 = System::lineSeparator()}{a1 = self.indent(level)}{name}(Type={a2 = meta_model.get_type_name()}): "));
		}else {builder.append(format!("{a0 = System::lineSeparator()}{a1 = self.indent(level)}{name}: "));
		}
		level += 1;
		for a in attributes {
			builder.append(format!("{a0 = System::lineSeparator()}{a1 = self.indent(level)}{a2 = a.get_name()}: {a3 = self.escape_value(&a.get_value(node)?.toString())}"));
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
				builder.append(format!("{a0 = System::lineSeparator()}{a1 = self.indent(level)}{a2 = sl.get_name()}: "));
				let mut sl_name: String = sl.get_name();
				sl_name = if sl_name.endsWith("s") { sl_name.substring(0, sl.get_name().length() - 1) } else { sl_name };
				for nd in nl {
					self.output(nd, format!("- {sl_name}"), level + 1, builder)?;
				}
			}
		}
	}

	fn indent(&self, level: i32) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		for i in 0..level {
			for j in 0..self.NUM_SPACES_FOR_INDENT {
				sb.append(" ");
			}
		}
		return sb.toString();
	}

	fn escape_value(&self, value: &java::lang::String) -> java::lang::String {
		return format!("\"{a0 = value.replace("\\", "\\\\").replaceAll("\"", "\\\\\"").replace("\n", "\\n").replace("\r", "\\r").replace("\f", "\\f").replace("\b", "\\b").replace("\t", "\\t")}\"");
	}

	pub fn print(node: &com::github::javaparser::ast::node::Node) {
		System::out.println(&YamlPrinter::new(true).output(node));
	}
}