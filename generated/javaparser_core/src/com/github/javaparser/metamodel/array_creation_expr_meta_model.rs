use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ArrayCreationExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	element_type_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	initializer_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	levels_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ArrayCreationExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::array_creation_expr_meta_model::ArrayCreationExprMetaModel {
		let mut self_ = ArrayCreationExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ArrayCreationExpr>(), "ArrayCreationExpr", "com.github.javaparser.ast.expr", false, false),
			element_type_property_meta_model: null,
			initializer_property_meta_model: null,
			levels_property_meta_model: null,
		};
		self_
	}
}