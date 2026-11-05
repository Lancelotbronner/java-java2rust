use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use crate::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::validator::simple_validator::SimpleValidator;
use crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::tree_visitor_validator::TreeVisitorValidator;
use crate::com::github::javaparser::ast::validator::validators::Validators;
use crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel;
use crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel;

/// Contains validations that are valid for every Java version.
pub struct CommonValidators {
	base: crate::com::github::javaparser::ast::validator::validators::Validators,
}

impl CommonValidators {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::chunks::common_validators::CommonValidators {
		let mut self_ = CommonValidators {
			base: Validators::new(SimpleValidator::new(java::lang::class_of::<ClassOrInterfaceDeclaration>(), |n| !n.is_interface() && n.get_extended_types().size() > 1, |n, reporter| reporter.report(&n.get_extended_types(1), "A class cannot extend more than one other class.")), SimpleValidator::new(java::lang::class_of::<ClassOrInterfaceDeclaration>(), |n| n.is_interface() && !n.get_implemented_types().is_empty(), |n, reporter| reporter.report(&n.get_implemented_types(0), "An interface cannot implement other interfaces.")), SingleNodeTypeValidator::new(java::lang::class_of::<ClassOrInterfaceDeclaration>(), |n, reporter| {
		if n.is_interface() {
			n.get_members().for_each(|mem| {
				if java::lang::instance_of::<InitializerDeclaration>(mem) {
					reporter.report(mem, "An interface cannot have initializers.");
				}
			});
		}
	}), SingleNodeTypeValidator::new(java::lang::class_of::<AssignExpr>(), |n, reporter| {
		// https://docs.oracle.com/javase/specs/jls/se8/html/jls-15.html#jls-15.26
		let mut target: Expression = n.get_target();
		while java::lang::instance_of::<EnclosedExpr>(target) {
			target = (target as EnclosedExpr).get_inner();
		}
		if java::lang::instance_of::<NameExpr>(target) || java::lang::instance_of::<ArrayAccessExpr>(target) || java::lang::instance_of::<FieldAccessExpr>(target) {
			return;
		}
		reporter.report(&n.get_target(), "Illegal left hand side of an assignment.");
	}), TreeVisitorValidator::new(|node, problem_reporter| {
		let mm: NodeMetaModel = node.get_meta_model();
		for ppm in mm.get_all_property_meta_models() {
			if ppm.is_non_empty() {
				if ppm.is_node_list() {
					let value: NodeList<?> = ppm.get_value(node)? as NodeList<?>;
					if value.is_empty() {
						problem_reporter.report(node, "%s.%s can not be empty.", &mm.get_type_name(), &ppm.get_name());
					}
				}
			// No need to check empty strings, it should be impossible to set them to ""
			}
		}
	})),
		};
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for CommonValidators {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for CommonValidators {}

impl java::util::function::BiConsumer for CommonValidators {}