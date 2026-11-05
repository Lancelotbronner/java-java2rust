use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct AnnotationExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl AnnotationExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::annotation_expr_meta_model::AnnotationExprMetaModel {
		let mut self_ = AnnotationExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<AnnotationExpr>(), "AnnotationExpr", "com.github.javaparser.ast.expr", true, false),
			name_property_meta_model: null,
		};
		self_
	}

	fn new(super_node_meta_model: &java::util::Optional, r#type: &java::lang::Class, name: &java::lang::String, package_name: &java::lang::String, is_abstract: bool, has_wildcard: bool) -> crate::com::github::javaparser::metamodel::annotation_expr_meta_model::AnnotationExprMetaModel {
		let mut self_ = AnnotationExprMetaModel {
			base: ExpressionMetaModel::new(super_node_meta_model, r#type, name, package_name, is_abstract, has_wildcard),
			name_property_meta_model: null,
		};
		self_
	}
}