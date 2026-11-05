use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct MarkdownCommentMetaModel {
	base: crate::com::github::javaparser::metamodel::javadoc_comment_meta_model::JavadocCommentMetaModel,
}

impl MarkdownCommentMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::markdown_comment_meta_model::MarkdownCommentMetaModel {
		let mut self_ = MarkdownCommentMetaModel {
			base: JavadocCommentMetaModel::new(super_base_node_meta_model, java::lang::class_of::<MarkdownComment>(), "MarkdownComment", "com.github.javaparser.ast.comments", false, false),
		};
		self_
	}
}