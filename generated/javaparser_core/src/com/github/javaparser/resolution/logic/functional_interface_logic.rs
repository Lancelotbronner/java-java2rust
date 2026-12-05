use crate::com::github::javaparser::resolution::logic::*;
use java::lang::*;
use crate::com::github::javaparser::resolution::method_usage::MethodUsage;
use crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::lang::reflect::Method;
use java::lang::reflect::Modifier;
use java::lang::reflect::Parameter;
use java::util::*;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub struct FunctionalInterfaceLogic;

impl FunctionalInterfaceLogic {
	fn new() -> FunctionalInterfaceLogic {
	// prevent instantiation
		FunctionalInterfaceLogic
	}

	/// Get the functional method defined by the type, if any.
	/// <p>Per JLS §9.8, a functional interface is always an <em>interface</em>, which is a reference
	/// type. Primitive types, array types, and void can therefore never be functional interfaces.
	/// Passing such a type returns {@link Optional#empty()} immediately without throwing an exception.
	/// <p>Note: bounded type variables ({@code <T extends Runnable>}) and intersection types
	/// ({@code Runnable & Serializable}) are not handled here and also return {@link Optional#empty()}.
	/// Supporting those cases is a separate, more complex enhancement (see JLS §15.27.3).
	/// @param type the resolved type to inspect — may be any {@link ResolvedType} subclass
	/// @return the single abstract method of the functional interface, or empty if the type is not
	/// a functional interface or is not a reference type at all
	/// @see <a href="https://github.com/javaparser/javaparser/issues/3625">Issue #3625</a>
	pub fn get_functional_method(r#type: &ResolvedType) -> Optional {
		// and semantically correct.
		if !r#type.is_reference_type() {
			return Optional::empty();
		}
		let optional_type_declaration: Optional = r#type.as_reference_type()?.get_type_declaration();
		if !optional_type_declaration.isPresent() {
			return Optional::empty();
		}
		let type_declaration: ResolvedReferenceTypeDeclaration = optional_type_declaration.get();
		if type_declaration.is_interface() {
			return FunctionalInterfaceLogic::get_functional_method(type_declaration);
		}
		return Optional::empty();
	}

	/// Get the functional method defined by the type, if any.
	pub fn get_functional_method(type_declaration: &ResolvedReferenceTypeDeclaration) -> Optional {
		// We need to find all abstract methods
		// Remove methods inherited by Object:
		// Consider the case of Comparator which define equals. It would be considered a functional method.
		let methods: Set = type_declaration.get_all_methods().stream().filter(|m| m.get_declaration().is_abstract()).filter(|m| !FunctionalInterfaceLogic::is_public_member_of_object(m)).collect(&Collectors::toSet());
		// see https://docs.oracle.com/javase/specs/jls/se8/html/jls-9.html#jls-9.8
		if methods.size() == 0 {
			return Optional::empty();
		}
		let iterator: Iterator = methods.iterator();
		let mut method_usage: MethodUsage = iterator.next();
		while iterator.hasNext() {
			let other_method_usage: MethodUsage = iterator.next();
			if !(method_usage.is_same_signature(other_method_usage) || method_usage.is_sub_signature(other_method_usage) || other_method_usage.is_sub_signature(method_usage)) {
				method_usage = null;
				break;
			}
			if !(method_usage.is_return_type_substituable(other_method_usage)) {
				method_usage = null;
				break;
			}
		}
		return Optional::ofNullable(method_usage);
	}

	pub fn is_functional_interface_type(r#type: &ResolvedType) -> bool {
		if r#type.is_reference_type() {
			let optional_type_declaration: Optional = r#type.as_reference_type()?.get_type_declaration();
			if optional_type_declaration.isPresent() && optional_type_declaration.get().has_annotation(crate::com::github::javaparser::resolution::logic::functional_interface_logic::JAVA_LANG_FUNCTIONAL_INTERFACE) {
				return true;
			}
		}
		return FunctionalInterfaceLogic::get_functional_method(r#type).isPresent();
	}

	fn get_signature(m: &Method) -> String {
		return String::format("%s(%s)", &m.getName(), &String::join(", ", &Arrays::stream(&m.getParameters()).map(|p| FunctionalInterfaceLogic::to_signature(p)).collect(&Collectors::toList())));
	}

	fn to_signature(p: &Parameter) -> String {
		return p.getType().getCanonicalName();
	}

	fn is_public_member_of_object(m: &MethodUsage) -> bool {
		return crate::com::github::javaparser::resolution::logic::functional_interface_logic::OBJECT_PUBLIC_METHODS_SIGNATURES.contains(&m.get_declaration().get_signature());
	}
}

static JAVA_LANG_FUNCTIONAL_INTERFACE: String = java::lang::class_of::<FunctionalInterface>().getCanonicalName();

static OBJECT_PUBLIC_METHODS_SIGNATURES: List = Arrays::stream(&java::lang::class_of::<Object>().getDeclaredMethods()).filter(|m| Modifier::isPublic(&m.getModifiers())).map(|method| FunctionalInterfaceLogic::get_signature(method)).collect(&Collectors::toList());