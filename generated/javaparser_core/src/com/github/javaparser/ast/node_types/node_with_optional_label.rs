use crate::com::github::javaparser::utils::utils::Utils::assertNonEmpty;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;
use java::util::Optional;

/// A node that has an optional label.
pub trait NodeWithOptionalLabel<T: crate::com::github::javaparser::ast::node::Node> {
	fn get_label(&self) -> java::util::Optional;

	fn set_label(&self, label: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName) -> T;

	fn remove_label(&self) -> T;

	fn set_label(&self, label: &java::lang::String) -> T {
		crate::com::github::javaparser::utils::utils::Utils::assert_non_empty(label)?;
		return self.set_label(SimpleName::new(label));
	}

	fn get_label_as_string(&self) -> java::util::Optional {
		return self.get_label().flatMap(|l| Optional::of(&l.get_identifier()));
	}
}