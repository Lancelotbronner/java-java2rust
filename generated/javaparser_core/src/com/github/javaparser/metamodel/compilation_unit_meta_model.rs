use crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use crate::com::github::javaparser::ast::generated::Generated;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct CompilationUnitMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
	imports_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	module_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	package_declaration_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	types_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl CompilationUnitMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::compilation_unit_meta_model::CompilationUnitMetaModel {
		let mut self_ = CompilationUnitMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<CompilationUnit>(), "CompilationUnit", "com.github.javaparser.ast", false, false),
			imports_property_meta_model: null,
			module_property_meta_model: null,
			package_declaration_property_meta_model: null,
			types_property_meta_model: null,
		};
		self_
	}
}