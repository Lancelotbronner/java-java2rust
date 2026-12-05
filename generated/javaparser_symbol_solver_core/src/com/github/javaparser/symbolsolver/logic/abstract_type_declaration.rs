use crate::com::github::javaparser::symbolsolver::logic::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::logic::functional_interface_logic::FunctionalInterfaceLogic;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use javaparser_core::com::github::javaparser::utils::log::Log;
use javaparser_core::com::github::javaparser::utils::pair::Pair;
use java::lang::reflect::InvocationTargetException;
use java::lang::reflect::Method;
use java::util::HashSet;
use java::util::List;
use java::util::Set;

/// Common ancestor for most types.
/// @author Federico Tomassetti
pub struct AbstractTypeDeclaration;

impl AbstractTypeDeclaration {
	/*
	     * Returns all methods which have distinct "enhanced" signature declared in this type and all members.
	     * An "enhanced" signature include the return type which is used sometimes to identify functional interfaces.
	     * This is a different implementation from the previous one which returned all methods which have a distinct
	     * signature (based on method name and qualified parameter types)
	     */
	pub fn get_all_methods(&self) -> Set {
		let methods: Set = HashSet::new();
		let methods_signatures: Set = HashSet::new();
		for method_declaration in self.get_declared_methods() {
			let method_usage: MethodUsage = MethodUsage::new(method_declaration);
			methods.add(method_usage);
			let signature: String = method_usage.get_signature()?;
			let return_type: String = method_usage.get_declaration().get_return_type().describe();
			let enhanced_signature: String = String::format("%s %s", return_type, signature);
			methods_signatures.add(enhanced_signature);
		}
		for ancestor in self.get_all_ancestors() {
			let type_parameters_map: List = ancestor.get_type_parameters_map();
			for mu in ancestor.get_declared_methods() {
				// replace type parameters to be able to filter away overridden generified methods
				let mut method_usage: MethodUsage = mu;
				for p in type_parameters_map {
					method_usage = method_usage.replace_type_parameter(p.a, p.b)?;
				}
				let signature: String = method_usage.get_signature()?;
				let return_type: String = method_usage.get_declaration().get_return_type().describe();
				let enhanced_signature: String = String::format("%s %s", return_type, signature);
				if !methods_signatures.contains(enhanced_signature) {
					methods_signatures.add(enhanced_signature);
					methods.add(mu);
				}
			}
		}
		return methods;
	}

	pub fn is_functional_interface(&self) -> bool {
		return FunctionalInterfaceLogic::get_functional_method(self).isPresent();
	}

	/// With the introduction of records in Java 14 (Preview), the {@code Class.isRecord} method
	/// was added to check whether a class is a record or not (similar to {@code isEnum} etc.).
	/// This method cannot be used directly in JavaParser, however, since it will not compile
	/// on Java versions 8-13 (or 15 if preview features aren't enabled) which are supported
	/// by the project.
	/// This workaround calls the {@code isRecord} method via reflection which compiles while still
	/// giving the expected answer. There are 2 cases to consider when this method is called:
	/// 1) JavaParser is invoked using a Java runtime which supports records
	/// In this case, the {@code isRecord} method exists, so invoking it will give the
	/// answer as usual.
	/// 2) JavaParser is invoked using an older Java runtime without record support
	/// In this case, the {@code isRecord} method does not exist, so attempting to invoke
	/// it will throw a {@code NoSuchMethodException}. This is not a problem since the
	/// classloader cannot load classes compiled by Java versions greater than that used
	/// to invoke JavaParser. This means that if JavaParser is invoked with a Java 8 runtime,
	/// for example, then no classes compiled with Java versions greater than 8 are supported,
	/// so no class loaded by the classloader could possibly be a record class since it could
	/// not be compiled in the first place. There may be an edge case here for classes compiled
	/// with Java 14/15 preview, but most likely these won't load either.
	/// In the case of an {@code NoSuchMethodException}, simply return false as the type could
	/// not be a record for the reason explained above.
	pub fn is_record_type(clazz: &Class) -> bool {
		let r0 = 'try0: {
			let is_record: Method = java::lang::class_of::<Class>().getMethod("isRecord");
			return is_record.invoke(clazz) as Boolean;
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<NoSuchMethodException>(e) => {
				return false;
			},
			Err(e) if java::lang::instance_of::<InvocationTargetException>(e) || java::lang::instance_of::<IllegalAccessException>(e) => {
				// These exceptions should never be thrown since a known standard library function is
				// being invoked, so if this happens something went wrong.
				Log::error("Could not invoke isRecord on " + clazz.getName() + " due to " + e.getMessage());
				return false;
			},
			Err(_) => {
				return false;
			},
			Ok(_) => {
				return is_record.invoke(clazz) as Boolean;
			}
		}
	}
}

impl ResolvedReferenceTypeDeclaration for AbstractTypeDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for AbstractTypeDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for AbstractTypeDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for AbstractTypeDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for AbstractTypeDeclaration {}