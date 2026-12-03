use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::single_member_annotation_expr::SingleMemberAnnotationExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct SingleMemberAnnotationExprMetaModel {
	base: crate::com::github::javaparser::metamodel::annotation_expr_meta_model::AnnotationExprMetaModel,
	member_value_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl SingleMemberAnnotationExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::single_member_annotation_expr_meta_model::SingleMemberAnnotationExprMetaModel {
		let mut self_ = SingleMemberAnnotationExprMetaModel {
			base: AnnotationExprMetaModel::new(super_base_node_meta_model, java::lang::class_of::<SingleMemberAnnotationExpr>(), "SingleMemberAnnotationExpr", "com.github.javaparser.ast.expr", false, false),
			member_value_property_meta_model: null,
		};
		self_
	}
}