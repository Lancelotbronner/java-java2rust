use crate::com::github::javaparser::metamodel::*;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ObjectCreationExprMetaModel {
	base: ExpressionMetaModel,
	anonymous_class_body_property_meta_model: PropertyMetaModel,
	arguments_property_meta_model: PropertyMetaModel,
	scope_property_meta_model: PropertyMetaModel,
	type_property_meta_model: PropertyMetaModel,
	type_arguments_property_meta_model: PropertyMetaModel,
	using_diamond_operator_property_meta_model: PropertyMetaModel,
}

impl ObjectCreationExprMetaModel {
	fn new(super_base_node_meta_model: &Optional) -> ObjectCreationExprMetaModel {
		ObjectCreationExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ObjectCreationExpr>(), "ObjectCreationExpr", "com.github.javaparser.ast.expr", false, false),
			anonymous_class_body_property_meta_model: null,
			arguments_property_meta_model: null,
			scope_property_meta_model: null,
			type_property_meta_model: null,
			type_arguments_property_meta_model: null,
			using_diamond_operator_property_meta_model: null,
		}
	}
}