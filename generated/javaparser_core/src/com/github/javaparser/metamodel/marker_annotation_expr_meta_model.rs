use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::marker_annotation_expr::MarkerAnnotationExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct MarkerAnnotationExprMetaModel {
	base: crate::com::github::javaparser::metamodel::annotation_expr_meta_model::AnnotationExprMetaModel,
}

impl MarkerAnnotationExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::marker_annotation_expr_meta_model::MarkerAnnotationExprMetaModel {
		let mut self_ = MarkerAnnotationExprMetaModel {
			base: AnnotationExprMetaModel::new(super_base_node_meta_model, java::lang::class_of::<MarkerAnnotationExpr>(), "MarkerAnnotationExpr", "com.github.javaparser.ast.expr", false, false),
		};
		self_
	}
}