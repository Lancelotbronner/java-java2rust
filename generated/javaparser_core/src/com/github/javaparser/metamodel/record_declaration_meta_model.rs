use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct RecordDeclarationMetaModel {
	base: crate::com::github::javaparser::metamodel::type_declaration_meta_model::TypeDeclarationMetaModel,
	implemented_types_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	parameters_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	receiver_parameter_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_parameters_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl RecordDeclarationMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::record_declaration_meta_model::RecordDeclarationMetaModel {
		let mut self_ = RecordDeclarationMetaModel {
			base: TypeDeclarationMetaModel::new(super_base_node_meta_model, java::lang::class_of::<RecordDeclaration>(), "RecordDeclaration", "com.github.javaparser.ast.body", false, false),
			implemented_types_property_meta_model: null,
			parameters_property_meta_model: null,
			receiver_parameter_property_meta_model: null,
			type_parameters_property_meta_model: null,
		};
		self_
	}
}