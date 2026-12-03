use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct SwitchExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	entries_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	selector_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl SwitchExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::switch_expr_meta_model::SwitchExprMetaModel {
		let mut self_ = SwitchExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<SwitchExpr>(), "SwitchExpr", "com.github.javaparser.ast.expr", false, false),
			entries_property_meta_model: null,
			selector_property_meta_model: null,
		};
		self_
	}
}