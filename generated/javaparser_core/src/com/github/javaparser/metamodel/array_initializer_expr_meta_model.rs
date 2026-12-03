use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ArrayInitializerExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	values_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ArrayInitializerExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::array_initializer_expr_meta_model::ArrayInitializerExprMetaModel {
		let mut self_ = ArrayInitializerExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ArrayInitializerExpr>(), "ArrayInitializerExpr", "com.github.javaparser.ast.expr", false, false),
			values_property_meta_model: null,
		};
		self_
	}
}