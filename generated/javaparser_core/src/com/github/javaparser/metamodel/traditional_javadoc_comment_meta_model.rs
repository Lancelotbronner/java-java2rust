use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct TraditionalJavadocCommentMetaModel {
	base: crate::com::github::javaparser::metamodel::javadoc_comment_meta_model::JavadocCommentMetaModel,
}

impl TraditionalJavadocCommentMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::traditional_javadoc_comment_meta_model::TraditionalJavadocCommentMetaModel {
		let mut self_ = TraditionalJavadocCommentMetaModel {
			base: JavadocCommentMetaModel::new(super_base_node_meta_model, java::lang::class_of::<TraditionalJavadocComment>(), "TraditionalJavadocComment", "com.github.javaparser.ast.comments", false, false),
		};
		self_
	}
}