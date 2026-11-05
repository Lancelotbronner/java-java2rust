use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::record_pattern_expr::RecordPatternExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct RecordPatternExprMetaModel {
	base: crate::com::github::javaparser::metamodel::pattern_expr_meta_model::PatternExprMetaModel,
	modifiers_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	pattern_list_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl RecordPatternExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::record_pattern_expr_meta_model::RecordPatternExprMetaModel {
		let mut self_ = RecordPatternExprMetaModel {
			base: PatternExprMetaModel::new(super_base_node_meta_model, java::lang::class_of::<RecordPatternExpr>(), "RecordPatternExpr", "com.github.javaparser.ast.expr", false, false),
			modifiers_property_meta_model: null,
			pattern_list_property_meta_model: null,
		};
		self_
	}
}