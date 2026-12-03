use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::comments::block_comment::BlockComment;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct BlockCommentMetaModel {
	base: crate::com::github::javaparser::metamodel::comment_meta_model::CommentMetaModel,
}

impl BlockCommentMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::block_comment_meta_model::BlockCommentMetaModel {
		let mut self_ = BlockCommentMetaModel {
			base: CommentMetaModel::new(super_base_node_meta_model, java::lang::class_of::<BlockComment>(), "BlockComment", "com.github.javaparser.ast.comments", false, false),
		};
		self_
	}
}