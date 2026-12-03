use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::comments::line_comment::LineComment;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct LineCommentMetaModel {
	base: crate::com::github::javaparser::metamodel::comment_meta_model::CommentMetaModel,
}

impl LineCommentMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::line_comment_meta_model::LineCommentMetaModel {
		let mut self_ = LineCommentMetaModel {
			base: CommentMetaModel::new(super_base_node_meta_model, java::lang::class_of::<LineComment>(), "LineComment", "com.github.javaparser.ast.comments", false, false),
		};
		self_
	}
}