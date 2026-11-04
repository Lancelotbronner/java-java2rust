use crate::com::github::javaparser::ast::Generated;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::expr::ComponentPatternExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ComponentPatternExprMetaModel {
	super_node_meta_model: java::util::Optional,
	declared_property_meta_models: java::util::List,
	derived_property_meta_models: java::util::List,
	constructor_parameters: java::util::List,
	r#type: java::lang::Class,
	name: java::lang::String,
	package_name: java::lang::String,
	is_abstract: bool,
	has_wildcard: bool,
}

impl ComponentPatternExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::component_pattern_expr_meta_model::ComponentPatternExprMetaModel {
		super(super_base_node_meta_model, ComponentPatternExpr.class, "ComponentPatternExpr", "com.github.javaparser.ast.expr", true, false);
	}

	fn new(super_node_meta_model: &java::util::Optional, r#type: &java::lang::Class, name: &java::lang::String, package_name: &java::lang::String, is_abstract: bool, has_wildcard: bool) -> crate::com::github::javaparser::metamodel::component_pattern_expr_meta_model::ComponentPatternExprMetaModel {
		super(super_node_meta_model, r#type, name, package_name, is_abstract, has_wildcard);
	}
}