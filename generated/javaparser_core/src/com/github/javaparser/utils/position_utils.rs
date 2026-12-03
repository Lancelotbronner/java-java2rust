use java::lang::Integer::signum;
use crate::com::github::javaparser::position::Position;
use crate::com::github::javaparser::range::Range;
use crate::com::github::javaparser::ast::modifier::Modifier;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
use crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
use crate::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations;
use java::util::Comparator;
use java::util::List;

pub struct PositionUtils;

impl PositionUtils {
	fn new() -> crate::com::github::javaparser::utils::position_utils::PositionUtils {
		let mut self_ = PositionUtils;
	// prevent instantiation
		self_
	}

	pub fn sort_by_begin_position<T>(nodes: &java::util::List) {
		crate::com::github::javaparser::utils::position_utils::PositionUtils::sort_by_begin_position(nodes, false);
	}

	pub fn sort_by_begin_position<T>(nodes: &crate::com::github::javaparser::ast::node_list::NodeList) {
		crate::com::github::javaparser::utils::position_utils::PositionUtils::sort_by_begin_position(nodes, false);
	}

	pub fn sort_by_begin_position<T>(nodes: &java::util::List, ignoring_annotations: bool) {
		nodes.sort(|o1, o2| PositionUtils::compare(o1, o2, ignoring_annotations));
	}

	pub fn are_in_order(a: &crate::com::github::javaparser::ast::node::Node, b: &crate::com::github::javaparser::ast::node::Node) -> bool {
		return crate::com::github::javaparser::utils::position_utils::PositionUtils::are_in_order(a, b, false);
	}

	pub fn are_in_order(a: &crate::com::github::javaparser::ast::node::Node, b: &crate::com::github::javaparser::ast::node::Node, ignoring_annotations: bool) -> bool {
		return crate::com::github::javaparser::utils::position_utils::PositionUtils::compare(a, b, ignoring_annotations) <= 0;
	}

	fn compare(a: &crate::com::github::javaparser::ast::node::Node, b: &crate::com::github::javaparser::ast::node::Node, ignoring_annotations: bool) -> i32 {
		if a.has_range() && !b.has_range() {
			return -1;
		}
		if !a.has_range() && b.has_range() {
			return 1;
		}
		if !a.has_range() && !b.has_range() {
			return 0;
		}
		if ignoring_annotations {
			let sign_line: i32 = java::lang::Integer::signum(crate::com::github::javaparser::utils::position_utils::PositionUtils::begin_line_without_considering_annotation(a) - crate::com::github::javaparser::utils::position_utils::PositionUtils::begin_line_without_considering_annotation(b));
			if sign_line == 0 {
				return java::lang::Integer::signum(crate::com::github::javaparser::utils::position_utils::PositionUtils::begin_column_without_considering_annotation(a) - crate::com::github::javaparser::utils::position_utils::PositionUtils::begin_column_without_considering_annotation(b));
			}
			return sign_line;
		}
		let a_begin: Position = a.get_begin().get();
		let b_begin: Position = b.get_begin().get();
		let sign_line: i32 = java::lang::Integer::signum(a_begin.line - b_begin.line);
		if sign_line == 0 {
			return java::lang::Integer::signum(a_begin.column - b_begin.column);
		}
		return sign_line;
	}

	pub fn get_last_annotation(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr {
		if java::lang::instance_of::<NodeWithAnnotations>(node) {
			let annotations: NodeList<AnnotationExpr> = NodeList::node_list(&(node as NodeWithAnnotations<?>).get_annotations());
			if annotations.is_empty() {
				unimplemented!();
			}
			crate::com::github::javaparser::utils::position_utils::PositionUtils::sort_by_begin_position(annotations);
			return annotations.get(annotations.size() - 1);
		}
		unimplemented!();
	}

	fn begin_line_without_considering_annotation(node: &crate::com::github::javaparser::ast::node::Node) -> i32 {
		return crate::com::github::javaparser::utils::position_utils::PositionUtils::first_non_annotation_node(node).get_range().get().begin.line;
	}

	fn begin_column_without_considering_annotation(node: &crate::com::github::javaparser::ast::node::Node) -> i32 {
		return crate::com::github::javaparser::utils::position_utils::PositionUtils::first_non_annotation_node(node).get_range().get().begin.column;
	}

	fn first_non_annotation_node(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::Node {
		if java::lang::instance_of::<ClassOrInterfaceDeclaration>(node) {
			// Modifiers appear before the class name --
			let casted: ClassOrInterfaceDeclaration = node as ClassOrInterfaceDeclaration;
			let earliest_modifier: Modifier = casted.get_modifiers().stream().filter(|modifier| modifier.has_range()).min(&Comparator::comparing(|o| o.get_range().get().begin)).orElse(null);
			if earliest_modifier == null {
				return casted.get_name();
			}
			return earliest_modifier;
		}
		if java::lang::instance_of::<MethodDeclaration>(node) {
			// Modifiers appear before the class name --
			let casted: MethodDeclaration = node as MethodDeclaration;
			let earliest_modifier: Modifier = casted.get_modifiers().stream().filter(|modifier| modifier.has_range()).min(&Comparator::comparing(|o| o.get_range().get().begin)).orElse(null);
			if earliest_modifier == null {
				return casted.get_type();
			}
			return earliest_modifier;
		}
		if java::lang::instance_of::<FieldDeclaration>(node) {
			// Modifiers appear before the class name --
			let casted: FieldDeclaration = node as FieldDeclaration;
			let earliest_modifier: Modifier = casted.get_modifiers().stream().filter(|modifier| modifier.has_range()).min(&Comparator::comparing(|o| o.get_range().get().begin)).orElse(null);
			if earliest_modifier == null {
				return casted.get_variable(0).get_type();
			}
			return earliest_modifier;
		}
		return node;
	}

	/// Compare the position of two nodes. Optionally include annotations within the range checks.
	/// This method takes into account whether the nodes are within the same compilation unit.
	/// <p>
	/// Note that this performs a "strict contains", where the container must extend beyond the other node in both
	/// directions (otherwise it would count as an overlap, rather than "contain").
	/// <p>
	/// If `ignoringAnnotations` is false, annotations on the container are ignored. For this reason, where
	/// `container == other`, the raw `other` may extend beyond the sans-annotations `container` thus return false.
	pub fn node_contains(container: &crate::com::github::javaparser::ast::node::Node, other: &crate::com::github::javaparser::ast::node::Node, ignoring_annotations: bool) -> bool {
		if !container.has_range() {
			return Err(IllegalArgumentException::new("Cannot compare the positions of nodes if container node does not have a range."));
		}
		if !other.has_range() {
			return Err(IllegalArgumentException::new("Cannot compare the positions of nodes if contained node does not have a range."));
		}
		// // FIXME: Not all nodes seem to have the compilation unit available?
		// if (!Objects.equals(container.findCompilationUnit(), other.findCompilationUnit())) {
		// // Allow the check to complete if they are both within a known CU (i.e. the CUs are the same),
		// // ... or both not within a CU (i.e. both are Optional.empty())
		// return false;
		// }
		/* final */ let node_can_have_annotations: bool = java::lang::instance_of::<NodeWithAnnotations>(container);
		// final boolean hasAnnotations = PositionUtils.getLastAnnotation(container) != null;
		if !ignoring_annotations || PositionUtils::get_last_annotation(container) == null {
			// No special consideration required - perform simple range check.
			return container.contains_within_range(other);
		}
		if !container.contains_within_range(other) {
			return false;
		}
		if !node_can_have_annotations {
			return true;
		}
		// If the node is contained, but it comes immediately after the annotations,
		// let's not consider it contained (i.e. it must be "strictly contained").
		let node_without_annotations: Node = crate::com::github::javaparser::utils::position_utils::PositionUtils::first_non_annotation_node(container);
		let range_without_annotations: Range = container.get_range().get().with_begin(&node_without_annotations.get_begin().get());
		return // .contains(other.getRange().get());
		range_without_annotations.strictly_contains(&other.get_range().get())?;
	}
}