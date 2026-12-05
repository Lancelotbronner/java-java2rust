use crate::com::github::javaparser::resolution::declarations::*;
use crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use java::util::ArrayList;
use java::util::List;

/// An interface declaration.
/// @author Federico Tomassetti
pub trait ResolvedInterfaceDeclaration: ResolvedReferenceTypeDeclaration, ResolvedTypeParametrizable, HasAccessSpecifier {
	fn is_interface(&self) -> bool {
		return true;
	}

	/// Return the list of interfaces extended directly by this one.
	fn get_interfaces_extended(&self) -> List;

	/// Return the list of interfaces extended directly or indirectly by this one.
	fn get_all_interfaces_extended(&self) -> List {
		let interfaces: List = ArrayList::new();
		for interface_declaration in self.get_interfaces_extended() {
			interfaces.add(interface_declaration);
			interfaces.addAll(&interface_declaration.get_all_interfaces_ancestors());
		}
		return interfaces;
	}
}