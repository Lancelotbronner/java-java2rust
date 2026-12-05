use crate::com::github::javaparser::metamodel::*;
use java::lang::*;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct JavadocCommentMetaModel {
	base: CommentMetaModel,
}

impl JavadocCommentMetaModel {
	fn new(super_base_node_meta_model: &Optional) -> JavadocCommentMetaModel {
		JavadocCommentMetaModel {
			base: CommentMetaModel::new(super_base_node_meta_model, java::lang::class_of::<JavadocComment>(), "JavadocComment", "com.github.javaparser.ast.comments", true, false),
		}
	}

	fn new(super_node_meta_model: &Optional, r#type: &Class, name: &String, package_name: &String, is_abstract: bool, has_wildcard: bool) -> JavadocCommentMetaModel {
		JavadocCommentMetaModel {
			base: CommentMetaModel::new(super_node_meta_model, r#type, name, package_name, is_abstract, has_wildcard),
		}
	}
}