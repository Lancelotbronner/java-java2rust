use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
use javaparser_core::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations;
use javaparser_core::com::github::javaparser::ast::node_types::node_with_members::NodeWithMembers;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
// use com::google::common::collect::ImmutableList;  // no such package in this run
use java::util::List;
use java::util::Optional;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
struct AstResolutionUtils;

impl AstResolutionUtils {
	fn container_name(container: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::lang::String {
		let package_name: String = crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::ast_resolution_utils::AstResolutionUtils::get_package_name(container);
		let class_name: String = crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::ast_resolution_utils::AstResolutionUtils::get_class_name("", container);
		return package_name + (if (!package_name.isEmpty() && !class_name.isEmpty()) { "." } else { "" }) + class_name;
	}

	/*
	     * Returns the package name from a node (that can be null) or an empty string
	     */
	fn get_package_name(container: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::lang::String {
		let mut package_name: String = "";
		if container == null {
			return package_name;
		}
		let cu: Optional = container.find_compilation_unit();
		if cu.isPresent() {
			package_name = cu.get().get_package_declaration().map(|pd| pd.get_name_as_string()).orElse("");
		}
		return package_name;
	}

	fn get_class_name(base: &java::lang::String, container: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::lang::String {
		if java::lang::instance_of::<ClassOrInterfaceDeclaration>(container) {
			let b: String = crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::ast_resolution_utils::AstResolutionUtils::get_class_name(base, &container.get_parent_node().orElse(null));
			let cn: String = (container as ClassOrInterfaceDeclaration).get_name().get_id();
			if b.isEmpty() {
				return cn;
			}
			return b + "." + cn;
		}
		if java::lang::instance_of::<EnumDeclaration>(container) {
			let b: String = crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::ast_resolution_utils::AstResolutionUtils::get_class_name(base, &container.get_parent_node().orElse(null));
			let cn: String = (container as EnumDeclaration).get_name().get_id();
			if b.isEmpty() {
				return cn;
			}
			return b + "." + cn;
		}
		if java::lang::instance_of::<RecordDeclaration>(container) {
			let b: String = crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::ast_resolution_utils::AstResolutionUtils::get_class_name(base, &container.get_parent_node().orElse(null));
			let cn: String = (container as RecordDeclaration).get_name().get_id();
			if b.isEmpty() {
				return cn;
			}
			return b + "." + cn;
		}
		if java::lang::instance_of::<AnnotationDeclaration>(container) {
			let b: String = crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::ast_resolution_utils::AstResolutionUtils::get_class_name(base, &container.get_parent_node().orElse(null));
			let cn: String = (container as AnnotationDeclaration).get_name().get_id();
			if b.isEmpty() {
				return cn;
			}
			return b + "." + cn;
		}
		if container != null {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::ast_resolution_utils::AstResolutionUtils::get_class_name(base, &container.get_parent_node().orElse(null));
		}
		return base;
	}

	fn has_directly_annotation(node_with_annotations: &javaparser_core::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, canonical_name: &java::lang::String) -> bool {
		for annotation_expr in node_with_annotations.get_annotations() {
			let r#ref: SymbolReference<ResolvedTypeDeclaration> = JavaParserFactory::get_context(annotation_expr, type_solver)?.solve_type(&annotation_expr.get_name_as_string());
			if r#ref.is_solved() {
				if r#ref.get_corresponding_declaration().get_qualified_name().equals(canonical_name) {
					return true;
				}
			} else {
				return Err(UnsolvedSymbolException::new(&annotation_expr.get_name().get_id()));
			}
		}
		return false;
	}

	fn get_constructors<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration>(wrapped_node: &javaparser_core::com::github::javaparser::ast::node_types::node_with_members::NodeWithMembers, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, container: N) -> java::util::List {
		let declared: List = wrapped_node.get_constructors().stream().map(|c| JavaParserConstructorDeclaration<N>::new(container, c, type_solver)).collect(&Collectors::toList());
		if declared.isEmpty() {
			// If there are no constructors insert the default constructor
			return ImmutableList.of(DefaultConstructorDeclaration<N>::new(container));
		}
		return declared;
	}
}