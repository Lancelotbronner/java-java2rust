use crate::com::github::javaparser::ast::Generated;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::expr::PatternExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct PatternExprMetaModel {
	super_node_meta_model: /* Java */ java::util::Optional /**/,
	declared_property_meta_models: Vec<com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel>,
	derived_property_meta_models: Vec<com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel>,
	constructor_parameters: Vec<com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel>,
	type_: /* Java */ java::lang::Class /**/,
	name: String,
	package_name: String,
	is_abstract: bool,
	has_wildcard: bool,
	comment_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl PatternExprMetaModel {
	fn new(super_base_node_meta_model: &/* Java */ java::util::Optional /**/) -> com::github::javaparser::metamodel::pattern_expr_meta_model::PatternExprMetaModel {
		super(super_base_node_meta_model, PatternExpr.class, "PatternExpr", "com.github.javaparser.ast.expr", true, false);
	}

	fn new(super_node_meta_model: &/* Java */ java::util::Optional /**/, type_: &/* Java */ java::lang::Class /**/, name: String, package_name: String, is_abstract: bool, has_wildcard: bool) -> com::github::javaparser::metamodel::pattern_expr_meta_model::PatternExprMetaModel {
		super(super_node_meta_model, type_, name, package_name, is_abstract, has_wildcard);
	}
}