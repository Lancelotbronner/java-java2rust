use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ArrayAccessExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	index_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ArrayAccessExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::array_access_expr_meta_model::ArrayAccessExprMetaModel {
		let mut self_ = ArrayAccessExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ArrayAccessExpr>(), "ArrayAccessExpr", "com.github.javaparser.ast.expr", false, false),
			index_property_meta_model: null,
			name_property_meta_model: null,
		};
		self_
	}
}