use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::CsmConditional;
use crate::com::github::javaparser::utils::utils::Utils;

/// This represents a change that has happened to a specific Node.
pub trait Change {
	fn evaluate(&self, csm_conditional: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::CsmConditional, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		match csm_conditional.get_condition() {
			Condition::Flag => csm_conditional.get_properties().stream().anyMatch(|p| self.get_value(p, node) as Boolean),
			Condition::IsNotEmpty => !Utils::value_is_null_or_empty(&self.get_value(&csm_conditional.get_property()?, node)),
			Condition::IsEmpty => Utils::value_is_null_or_empty(&self.get_value(&csm_conditional.get_property()?, node)),
			Condition::IsPresent => !Utils::value_is_null_or_empty_string_or_optional(&self.get_value(&csm_conditional.get_property()?, node)) && !self.is_evaluated_on_derived_property(&csm_conditional.get_property()?),
			_ => {
				return Err(UnsupportedOperationException::new("" + csm_conditional.get_property()? + " " + csm_conditional.get_condition()));
			}
		}
	}

	/*
	     * Evaluate on derived property.
	     *
	     * Currently the evaluation of the conditions is carried out in relation to the
	     * presence of value in the field/attribute of a class referenced by a property
	     * (for example the BODY property is referenced to the body field in the
	     * LambdaExpr class) but this is not quite correct.
	     *
	     * Indeed, there are attributes that are derived. The meaning of a derived
	     * attribute (annotated with the DerivedProperty annotation) is not very clear.
	     * Assuming that it is an existing attribute and accessible by another property,
	     * for example this is the case for the EXPRESSION_BODY property which allows
	     * access to a derived field (which is also accessible by the BODY property).
	     *
	     * The 2 properties EXPRESSION_BODY and BODY have a different meaning because
	     * one references a simple expression while the other references a list of
	     * expressions (this distinction is particularly interesting in the case of
	     * lambda expressions).
	     *
	     * In this particular case, the verification of the condition defined in the
	     * syntax model used by LPP must not succeed if the nature of the property is
	     * modified. So if we modify a lamba expression composed of a single expression
	     * by replacing it with a list of expressions, the evaluation of a condition
	     * relating to the presence of the EXPRESSION_BODY property, which makes it
	     * possible to determine the nature of the change, cannot not lead to a verified
	     * proposition which could be the case if we only consider that the field
	     * referenced by the EXPRESSION_BODY property has an acceptable value before the
	     * actual modification.
	     *
	     * This is why we also check if it is a derived property whose name coincides
	     * (*) with the updated property. If this is the case, we admit that the
	     * verification of the condition must fail so that we can execute the else
	     * clause of the condition. I'm not sure this issue #3949 is completely resolved
	     * by this change.
	     *
	     * (*) Assuming that by convention the derived property is suffixed with the
	     * name of the property it derives from (e.g.. EXPRESSION_BODY which matches an
	     * expression would derive from BODY which matches a list of expressions), we
	     * could deduce that EXPRESSION_BODY and BODY actually represent the same field
	     * but the validation condition must not be checked.
	     */
	fn is_evaluated_on_derived_property(&self, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty) -> bool {
		let current_property: ObservableProperty = self.get_property();
		/* 
	         * By convention we admit that the derived property is suffixed with the name of
	         * the property it derives from (e.g. EXPRESSION_BODY which matches an
	         * expression would derive from BODY which matches a list of expressions), so we
	         * could deduce that EXPRESSION_BODY and BODY actually represent the same
	         * field but the validation condition must not be checked.
	         * Be careful because NoChange property must not affect this evaluation.
	         */ 
		return current_property != null && (property.is_derived() && property.name().endsWith(&current_property.name()));
	}

	/*
	     * Assuming that by convention the derived property is suffixed
	     * with the name of the property it derives from (e.g. EXPRESSION_BODY which
	     * matches an expression vs a list of expressions would derive from BODY) We
	     * could deduce that EXPRESSION_BODY and BODY actually represent the same
	     * property but the validation condition is not checked.
	     */
	fn get_property(&self) -> crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;

	fn get_value(&self, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::Object;
}