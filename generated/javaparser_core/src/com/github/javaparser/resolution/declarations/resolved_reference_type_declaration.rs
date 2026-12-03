use crate::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use crate::com::github::javaparser::resolution::method_usage::MethodUsage;
use crate::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::io::Serializable;
use java::util;
use java::util::function::Function;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait ResolvedReferenceTypeDeclaration: crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration, crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable {
	fn as_reference_type(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		return self;
	}

	fn is_reference_type(&self) -> bool {
		return true;
	}

	// /
	// / Ancestors
	// /
	/// Resolves the types of all direct ancestors (i.e., the directly extended class and the directly implemented
	/// interfaces) and returns the list of ancestors as a list of resolved reference types.
	/// <p>
	/// In case any ancestor cannot be resolved, an {@code UnsolvedSymbolException} is thrown. In order to obtain a list
	/// of only the resolvable direct ancestors, use {@link #getAncestors(boolean)} and pass the value {@code true}.
	/// <p>
	/// Note that an ancestor can be parametrized types with values specified. For example:
	/// <p>
	/// class A implements Comparable&lt;String&gt; {}
	/// <p>
	/// In this case the ancestor is Comparable&lt;String&gt;
	/// @return The list of resolved ancestors.
	/// @throws UnsolvedSymbolException if some ancestor could not be resolved.
	fn get_ancestors(&self) -> java::util::List {
		return self.get_ancestors(false);
	}

	/// Resolves the types of all direct ancestors (i.e., the directly extended class and the directly implemented
	/// interfaces) and returns the list of ancestors as a list of resolved reference types.
	/// <p>
	/// If {@code acceptIncompleteList} is {@code false}, then an {@code UnsolvedSymbolException} is thrown if any
	/// ancestor cannot be resolved. Otherwise, a list of only the resolvable direct ancestors is returned.
	/// @param acceptIncompleteList When set to {@code false}, this method throws an {@link UnsolvedSymbolException} if
	/// one or more ancestor could not be resolved. When set to {@code true}, this method
	/// does not throw an {@link UnsolvedSymbolException}, but the list of returned ancestors
	/// may be incomplete in case one or more ancestor could not be resolved.
	/// @return The list of resolved ancestors.
	/// @throws UnsolvedSymbolException if some ancestor could not be resolved and {@code acceptIncompleteList} is set to
	/// {@code false}.
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List;

	/// The list of all the ancestors of the current declaration, direct and indirect.
	/// This list does not contains duplicates with the exact same type parameters.
	/// For example
	/// if A inherits from B, and B inherits from C and implements D, and C inherits from E
	/// By default the traversal is depth first
	fn get_all_ancestors(&self) -> java::util::List {
		return self.get_all_ancestors(self.depth_first_func);
	}

	/// The list of all the ancestors of the current declaration, direct and indirect.
	/// This list does not contains duplicates with the exact same type parameters.
	/// For example
	/// if A inherits from B, and B inherits from C and implements D, and C inherits from E
	/// Apply the specified traversal
	fn get_all_ancestors(&self, traverser: &java::util::function::Function) -> java::util::List {
		return traverser.apply(self);
	}

	// /
	// / Fields
	// /
	/// Note that the type of the field should be expressed using the type variables of this particular type.
	/// Consider for example:
	/// <p>
	/// class Foo<E> { E field; }
	/// <p>
	/// class Bar extends Foo<String> { }
	/// <p>
	/// When calling getField("field") on Foo I should get a FieldDeclaration with type E, while calling it on
	/// Bar I should get a FieldDeclaration with type String.
	fn get_field(&self, name: &java::lang::String) -> crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration {
		let field: Optional = self.get_all_fields().stream().filter(|f| f.get_name().equals(name)).findFirst();
		if field.isPresent() {
			return field.get();
		}
		return Err(UnsolvedSymbolException::new("Field not found: " + name));
	}

	/// Consider only field or inherited field which is not private.
	fn get_visible_field(&self, name: &java::lang::String) -> crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration {
		let field: Optional = self.get_visible_fields().stream().filter(|f| f.get_name().equals(name)).findFirst();
		if field.isPresent() {
			return field.get();
		}
		return Err(IllegalArgumentException::new());
	}

	/// Has this type a field with the given name?
	fn has_field(&self, name: &java::lang::String) -> bool {
		return self.get_all_fields().stream().anyMatch(|f| f.get_name().equals(name));
	}

	/// Either a declared field or inherited field which is not private.
	fn has_visible_field(&self, name: &java::lang::String) -> bool {
		return self.get_visible_fields().stream().anyMatch(|f| f.get_name().equals(name));
	}

	/// Return a list of all fields, either declared in this declaration or inherited.
	fn get_all_fields(&self) -> java::util::List;

	/// Return a list of all fields declared and the inherited ones which are not private.
	fn get_visible_fields(&self) -> java::util::List {
		return self.get_all_fields().stream().filter(|f| f.declaring_type().equals(self) || f.access_specifier() != crate::com::github::javaparser::ast::access_specifier::AccessSpecifier::Private).collect(&Collectors::toList());
	}

	/// Return a list of all the non static fields, either declared or inherited.
	fn get_all_non_static_fields(&self) -> java::util::List {
		return self.get_all_fields().stream().filter(|it| !it.is_static()).collect(&Collectors::toList());
	}

	/// Return a list of all the static fields, either declared or inherited.
	fn get_all_static_fields(&self) -> java::util::List {
		return self.get_all_fields().stream().filter(|it| it.is_static()).collect(&Collectors::toList());
	}

	/// Return a list of all the fields declared in this type.
	fn get_declared_fields(&self) -> java::util::List {
		return self.get_all_fields().stream().filter(|it| it.declaring_type().get_qualified_name().equals(&self.get_qualified_name())).collect(&Collectors::toList());
	}

	// /
	// / Methods
	// /
	/// Return a list of all the methods declared in this type declaration.
	fn get_declared_methods(&self) -> java::util::Set;

	/// Return a list of all the methods declared of this type declaration, either declared or inherited.
	/// Note that it should not include overridden methods.
	fn get_all_methods(&self) -> java::util::Set;

	// /
	// / Assignability
	// /
	/// Can we assign instances of the given type to variables having the type defined
	/// by this declaration?
	fn is_assignable_by(&self, r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;

	/// Can we assign instances of the type defined by this declaration to variables having the type defined
	/// by the given type?
	fn can_be_assigned_to(&self, other: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool {
		return other.is_assignable_by(self);
	}

	/// Can we assign instances of the given type to variables having the type defined
	/// by this declaration?
	fn is_assignable_by(&self, other: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;

	// /
	// / Annotations
	// /
	/// Has the type at least one annotation declared having the specified qualified name?
	fn has_directly_annotation(&self, qualified_name: &java::lang::String) -> bool;

	/// Has the type at least one annotation declared or inherited having the specified qualified name?
	/// By default, the subclasses do not inherit the annotation declared on the parent class.
	/// However, there is a way to propagate particular annotations throughout the class hierarchy using the @Inherited annotation.
	fn has_annotation(&self, qualified_name: &java::lang::String) -> bool {
		if self.has_directly_annotation(qualified_name) {
			return true;
		}
		return self.is_class() && self.get_all_ancestors().stream().filter(|it| it.as_reference_type().get_type_declaration().isPresent()).filter(|it| it.as_reference_type().get_type_declaration().get().is_class()).map(|it| it.as_reference_type().get_type_declaration().get()).anyMatch(|rrtd| rrtd.has_directly_annotation(qualified_name) && rrtd.is_inherited_annotation(qualified_name));
	}

	/// Returns true if the specified annotation is inheritable.
	fn is_inherited_annotation(&self, name: &java::lang::String) -> bool {
		let declaration: Optional = self.get_declared_annotation(name);
		return declaration.isPresent() && declaration.get().is_inheritable();
	}

	/// Returns the resolved annotation corresponding to the specified name and declared in this type declaration.
	fn get_declared_annotation(&self, name: &java::lang::String) -> java::util::Optional {
		return self.get_declared_annotations()?.stream().filter(|annotation| annotation.get_qualified_name().endsWith(name)).findFirst();
	}

	/// Return a collection of all annotations declared in this type declaration.
	fn get_declared_annotations(&self) -> java::util::Set {
		return Err(UnsupportedOperationException::new("Getting declared annotation is not supproted on this type " + self.get_name()));
	}

	/// This means that the type has a functional method. Conceptually, a functional interface has exactly one abstract method.
	/// Typically these classes has the FunctionInterface annotation but this is not mandatory.
	fn is_functional_interface(&self) -> bool;

	// /
	// / Type parameters
	// /
	fn find_type_parameter(&self, name: &java::lang::String) -> java::util::Optional {
		for tp in self.get_type_parameters() {
			if tp.get_name().equals(name) {
				return Optional::of(tp);
			}
		}
		if self.container_type().isPresent() {
			return self.container_type().get().find_type_parameter(name);
		}
		return Optional::empty();
	}

	fn get_constructors(&self) -> java::util::List;

	/// We don't make this _ex_plicit in the data representation because that would affect codegen
	/// and make everything generate like {@code <T extends Object>} instead of {@code <T>}
	/// @return true, if this represents {@code java.lang.Object}
	/// @see ResolvedReferenceType#isJavaLangObject()
	/// @see <a href="https://github.com/javaparser/javaparser/issues/2044">https://github.com/javaparser/javaparser/issues/2044</a>
	fn is_java_lang_object(&self) -> bool {
		return // Consider anonymous classes
		self.is_class() && !self.is_anonymous_class() && self.has_name() && self.JAVA_LANG_OBJECT.equals(&self.get_qualified_name());
	}

	/// @return true, if this represents {@code java.lang.Enum}
	/// @see ResolvedReferenceType#isJavaLangEnum()
	fn is_java_lang_enum(&self) -> bool {
		return self.is_enum() && self.JAVA_LANG_ENUM.equals(&self.get_qualified_name());
	}

	/// @return true if this represents {@code java.lang.Record}
	/// @see ResolvedReferenceType#isJavaLangRecord()
	fn is_java_lang_record(&self) -> bool {
		return self.is_record() && self.JAVA_LANG_RECORD.equals(&self.get_qualified_name());
	}
}