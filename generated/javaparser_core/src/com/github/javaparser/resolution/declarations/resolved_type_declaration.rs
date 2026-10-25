use crate::com::github::javaparser::resolution::UnsolvedSymbolException;
use java::util::Optional;
use java::util::Set;

/// A declaration of a type. It could be a primitive type, an enum, a class, an interface
/// or a type variable.
/// It cannot be an annotation or an array.
/// @author Federico Tomassetti
pub trait ResolvedTypeDeclaration: com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration {
	// /
	// / Containment
	// /
	/// Get the list of types defined inside the current type.
	fn internal_types(&self) -> HashSet<com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> {
		return Err(UnsupportedOperationException::new(format!("InternalTypes not available for {a0 = self.getClass().getCanonicalName()}")));
	}

	/// Returns a type declaration for the internal type based on name.
	/// (Does not include internal types inside internal types).
	fn get_internal_type(&self, name: String) -> com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		let type_: Optional<ResolvedReferenceTypeDeclaration> = self.internal_types()?.stream().filter(|f| f.get_name().equals(name)).findFirst();
		return type_.orElseThrow(|| UnsolvedSymbolException::new(format!("Internal type not found: {name}")));
	}

	/// Does this type contain an internal type with the given name?
	/// (Does not include internal types inside internal types).
	fn has_internal_type(&self, name: String) -> bool {
		return self.internal_types()?.stream().anyMatch(|f| f.get_name().equals(name));
	}

	/// Get the ReferenceTypeDeclaration enclosing this declaration.
	fn container_type(&self) -> /* Java */ java::util::Optional /**/;

	// /
	// / Misc
	// /
	/// Is this the declaration of a class?
	/// Note that an Enum is not considered a Class in this case.
	fn is_class(&self) -> bool {
		return false;
	}

	/// Is this the declaration of an interface?
	fn is_interface(&self) -> bool {
		return false;
	}

	/// Is this the declaration of an enum?
	fn is_enum(&self) -> bool {
		return false;
	}

	/// Is this the declaration of a record class?
	fn is_record(&self) -> bool {
		return false;
	}

	/// Is this the declaration of an annotation?
	fn is_annotation(&self) -> bool {
		return false;
	}

	/// Is this the declaration of a reference type?
	fn is_reference_type(&self) -> bool {
		return false;
	}

	/// Is this the declaration of a type parameter?
	fn is_type_parameter(&self) -> bool {
		return false;
	}

	fn is_type(&self) -> bool {
		return true;
	}

	/// Is this type declaration corresponding to an anonymous class?
	/// This is an example of anonymous class:
	/// <pre>
	/// HelloWorld frenchGreeting = new HelloWorld() {
	/// String name = "tout le monde";
	/// public void greet() {
	/// greetSomeone("tout le monde");
	/// }
	/// public void greetSomeone(String someone) {
	/// name = someone;
	/// System.out.println("Salut " + name);
	/// }
	/// };
	/// </pre>
	fn is_anonymous_class(&self) -> bool {
		return false;
	}

	fn as_type(&self) -> com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration {
		return self;
	}

	/// Return this as a ClassDeclaration or throw UnsupportedOperationException.
	fn as_class(&self) -> com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a class", self)));
	}

	/// Return this as a InterfaceDeclaration or throw UnsupportedOperationException.
	fn as_interface(&self) -> com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not an interface", self)));
	}

	/// Return this as a EnumDeclaration or throw UnsupportedOperationException.
	fn as_enum(&self) -> com::github::javaparser::resolution::declarations::resolved_enum_declaration::ResolvedEnumDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not an enum", self)));
	}

	/// Return this as a RecordDeclaration or throw UnsupportedOperationException.
	fn as_record(&self) -> com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a record", self)));
	}

	/// Return this as a AnnotationDeclaration or throw UnsupportedOperationException.
	fn as_annotation(&self) -> com::github::javaparser::resolution::declarations::resolved_annotation_declaration::ResolvedAnnotationDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not an annotation", self)));
	}

	/// Return this as a TypeParameterDeclaration or throw UnsupportedOperationException.
	fn as_type_parameter(&self) -> com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a type parameter", self)));
	}

	fn as_reference_type(&self) -> com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a reference type", self)));
	}

	/// The package name of the type.
	fn get_package_name(&self) -> String;

	/// The class(es) wrapping this type.
	fn get_class_name(&self) -> String;

	/// The fully qualified name of the type declared.
	fn get_qualified_name(&self) -> String;

	/// The ID corresponds most of the type to the qualified name. It differs only for local
	/// classes which do not have a qualified name but have an ID.
	fn get_id(&self) -> String {
		let qname: String = self.get_qualified_name();
		if qname == null {
			return String::format("<localClass>:%s", &self.get_name());
		}
		return qname;
	}
}