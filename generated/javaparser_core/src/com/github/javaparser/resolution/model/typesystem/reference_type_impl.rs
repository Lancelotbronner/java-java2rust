use crate::com::github::javaparser::resolution::MethodUsage;
use crate::com::github::javaparser::resolution::declarations::ResolvedFieldDeclaration;
use crate::com::github::javaparser::resolution::declarations::ResolvedMethodDeclaration;
use crate::com::github::javaparser::resolution::declarations::ResolvedReferenceTypeDeclaration;
use crate::com::github::javaparser::resolution::declarations::ResolvedTypeParameterDeclaration;
use crate::com::github::javaparser::resolution::logic::FunctionalInterfaceLogic;
use crate::com::github::javaparser::resolution::model::LambdaArgumentTypePlaceholder;
use crate::com::github::javaparser::resolution::types::ResolvedReferenceType;
use crate::com::github::javaparser::resolution::types::ResolvedType;
use crate::com::github::javaparser::resolution::types::ResolvedTypeTransformer;
use crate::com::github::javaparser::resolution::types::ResolvedTypeVariable;
use crate::com::github::javaparser::resolution::types::parametrization::ResolvedTypeParametersMap;
use java::util;
use java::util::function::Function;
use java::util::stream::Collectors;
use java::util::stream::Stream;

/// @author Federico Tomassetti
pub trait ReferenceTypeImpl: com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
	fn as_type_parameter(&self) -> com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
	fn is_assignable_by_reference_type(&self, qname: String) -> bool;
	fn mention(&self, type_parameters: Vec<com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration>) -> bool;
}

pub struct ReferenceTypeImpl;

impl com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType for ReferenceTypeImpl {
	//
	// Fields
	//
	// Constructors
	//
	// Public Object methods
	//
	fn equals(&self, o: null)nullnull
	fn hash_code(&self)nullnull
	fn to_string(&self)nullnull
	// /
	// / Relation with other types
	// /
	fn is_reference_type(&self)nullnull
	// /
	// / Downcasting
	// /
	fn as_reference_type(&self)nullnull
	// /
	// / Naming
	// /
	fn describe(&self)nullnull
	/// Execute a transformation on all the type parameters of this element.
	fn transform_type_parameters(&self, transformer: &com::github::javaparser::resolution::types::resolved_type_transformer::ResolvedTypeTransformer) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let mut result: ResolvedType = self;
		let mut i: i32 = 0;
		for tp in self.type_parameters_values() {
			let transformed_tp: ResolvedType = transformer.transform(tp);
			// Identity comparison on purpose
			if transformed_tp != tp {
				let type_parameters_corrected: Vec<ResolvedType> = result.as_reference_type()?.type_parameters_values();
				type_parameters_corrected.set(i, transformed_tp);
				result = self.create(type_declaration, type_parameters_corrected);
			}
			i += 1;
		}
		return result;
	}
	fn replace_type_variables(&self, tp_to_replace: null, replaced: null, inferred_types: null)nullnull
	/// This method checks if ThisType t = new OtherType() would compile.
	fn is_assignable_by(&self, other: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if other instanceof NullType {
			return !self.is_primitive();
		}
		// everything is assignable to Object except void
		if !other.is_void() && self.is_java_lang_object() {
			return true;
		}
		// consider boxing
		if other.is_primitive() {
			if self.is_java_lang_object() {
				return true;
			}
			// Check if 'other' can be boxed to match this type
			if self.is_corresponding_boxing_type(&other.describe()) {
				return true;
			}
			// All numeric types extend Number
			return other.is_numeric_type() && self.is_reference_type() && self.as_reference_type().get_qualified_name().equals(&Number.class.getCanonicalName());
		}
		if other instanceof LambdaArgumentTypePlaceholder {
			return FunctionalInterfaceLogic::is_functional_interface_type(self)?;
		}
		if other.is_reference_type() {
			let other_ref: ResolvedReferenceType = other.as_reference_type()?;
			if self.compare_considering_type_parameters(other_ref)? {
				return true;
			}
			for other_ancestor in other_ref.get_all_ancestors() {
				if self.compare_considering_type_parameters(other_ancestor)? {
					return true;
				}
			}
			return false;
		}
		if other.is_type_variable() {
			for bound in other.as_type_variable()?.as_type_parameter().get_bounds() {
				if bound.is_extends() {
					if self.is_assignable_by(&bound.get_type())? {
						return true;
					}
				}
			}
			return false;
		}
		if other.is_constraint() {
			return self.is_assignable_by(&other.as_constraint_type()?.get_bound())?;
		}
		if other.is_wildcard() {
			if self.is_java_lang_object() {
				return true;
			}
			if other.as_wildcard()?.is_extends() {
				return self.is_assignable_by(&other.as_wildcard()?.get_bounded_type()?)?;
			}
			return false;
		}
		if other.is_union_type() {
			let common: Optional<ResolvedReferenceType> = other.as_union_type()?.get_common_ancestor();
			return common.map(|ancestor| self.is_assignable_by(ancestor)?).orElse(false);
		}
		// or to a variable of type Object, Cloneable or java.io.Serializable.
		if other.is_array() {
			return self.is_assignable_by_reference_type(&self.get_qualified_name());
		}
		return false;
	}
	/*
	     * Get all ancestors with the default traverser (depth first)
	     */
	fn get_all_ancestors(&self) -> Vec<com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType> { self.get_all_ancestors(ResolvedReferenceTypeDeclaration.depthFirstFunc) }
	/*
	     * Get all ancestors with the default traverser (depth first)
	     */
	fn get_all_ancestors(&self) -> Vec<com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType> { self.get_all_ancestors(ResolvedReferenceTypeDeclaration.depthFirstFunc) }
	fn get_direct_ancestors(&self) -> Vec<com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType> {
		// We need to go through the inheritance line and propagate the type parameters
		let mut ancestors: Vec<ResolvedReferenceType> = type_declaration.get_ancestors();
		ancestors = ancestors.stream().map(|a| self.type_parameters_map().replace_all(a).as_reference_type()?).collect(&Collectors::toList());
		// Conditionally re-insert java.lang.Object as an ancestor.
		if self.get_type_declaration().isPresent() {
			let this_type_declaration: ResolvedReferenceTypeDeclaration = self.get_type_declaration().get();
			// The superclass of interfaces is always null
			if this_type_declaration.is_class() {
				let optional_super_class: Optional<ResolvedReferenceType> = this_type_declaration.as_class()?.get_super_class();
				let super_class_is_java_lang_object: bool = optional_super_class.isPresent() && optional_super_class.get().is_java_lang_object();
				let this_is_java_lang_object: bool = this_type_declaration.as_class()?.is_java_lang_object();
				if super_class_is_java_lang_object && !this_is_java_lang_object {
					ancestors.add(&optional_super_class.get());
				}
			}
		}
		return ancestors;
	}
	fn get_all_interfaces_ancestors(&self)nullnull
	fn get_all_classes_ancestors(&self)nullnull
	// /
	// / Type parameters
	// /
	/// Get the type associated with the type parameter with the given name.
	/// It returns Optional.empty unless the type declaration declares a type parameter with the given name.
	fn get_generic_parameter_by_name(&self, name: null)nullnull
	/// Get the values for all type parameters declared on this type.
	/// The list can be empty for raw types.
	fn type_parameters_values(&self)nullnull
	/// Get the values for all type parameters declared on this type.
	/// In case of raw types the values correspond to TypeVariables.
	fn get_type_parameters_map(&self)nullnull
	fn type_parameters_map(&self)nullnull
	// /
	// / Other methods introduced by ReferenceType
	// /
	/// Corresponding TypeDeclaration
	fn get_type_declaration(&self)nullnull
	/// The type of the field could be different from the one in the corresponding FieldDeclaration because
	/// type variables would be solved.
	fn get_field_type(&self, name: null)nullnull
	/// Has the TypeDeclaration a name? Anonymous classes do not have one.
	fn has_name(&self)nullnull
	/// Qualified name of the declaration.
	fn get_qualified_name(&self)nullnull
	/// Id of the declaration. It corresponds to the qualified name, unless for local classes.
	fn get_id(&self)nullnull
	fn get_declared_methods(&self) -> HashSet<com::github::javaparser::resolution::method_usage::MethodUsage> {
		// TODO replace variables
		let methods: HashSet<MethodUsage> = HashSet::new();
		self.get_type_declaration().ifPresent(|reference_type_declaration| {
			for method_declaration in reference_type_declaration.get_declared_methods() {
				let method_usage: MethodUsage = MethodUsage::new(method_declaration);
				methods.add(method_usage);
			}
		});
		return methods;
	}
	fn get_declared_fields(&self) -> HashSet<com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration> {
		let all_fields: HashSet<ResolvedFieldDeclaration> = LinkedHashSet::new();
		if self.get_type_declaration().isPresent() {
			all_fields.addAll(&self.get_type_declaration().get().get_declared_fields());
		}
		return all_fields;
	}
	/*
	     * A class or interface whose declaration has one or more type parameters is a
	     * generic class or interface [JLS, 8.1.2, 9.1.2]. For example, the List
	     * interface has a single type parameter, E, representing its element type.
	     * A raw type, is the name of the generic type used without any accompanying type
	     * parameters [JLS, 4.8]. For example, the raw type corresponding to List<E> is
	     * List.
	     */
	fn is_raw_type(&self)nullnull
	fn type_param_value(&self, type_parameter_declaration: null)nullnull
	fn to_raw_type(&self) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if self.is_raw_type() {
			return self;
		}
		return ReferenceTypeImpl::new(type_declaration, &Collections::emptyList());
	}
	/// Get a list of all the methods available on this type. This list includes methods declared in this type and
	/// methods inherited. This list includes methods of all sort of visibility. However it does not include methods
	/// that have been overwritten.
	fn get_all_methods(&self)nullnull
	/// Fields which are visible to inheritors. They include all inherited fields which are visible to this
	/// type plus all declared fields which are not private.
	fn get_all_fields_visible_to_inheritors(&self)nullnull
	fn get_all_methods_visible_to_inheritors(&self)nullnull
	fn create(&self, type_declaration: &com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, type_parameters_corrected: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>) -> com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { ReferenceTypeImpl::new(type_declaration, type_parameters_corrected) }
	fn create(&self, type_declaration: &com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, type_parameters_corrected: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>) -> com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { ReferenceTypeImpl::new(type_declaration, type_parameters_corrected) }
	fn create(&self, type_declaration: &com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, type_parameters_corrected: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>) -> com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { ReferenceTypeImpl::new(type_declaration, type_parameters_corrected) }
	/*
	     * Verify if the resolved type is a boxing type of a primitive
	     */
	fn is_corresponding_boxing_type(&self, type_name: null)nullnull
	fn compare_considering_type_parameters(&self, other: null)nullnull
	//
	// Private methods
	//
	fn compare_considering_variable_type_parameters(&self, reference_type: null, type_variable: null)nullnull
	fn derive_type_parameters(&self, type_parameters_map: &com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap) -> com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { self.create(type_declaration, type_parameters_map) }
	/// We don't make this _ex_plicit in the data representation because that would affect codegen
	/// and make everything generate like {@code <T extends Object>} instead of {@code <T>}
	/// @return true, if this represents {@code java.lang.Object}
	/// @see ResolvedReferenceTypeDeclaration#isJavaLangObject()
	/// @see <a href="https://github.com/javaparser/javaparser/issues/2044">https://github.com/javaparser/javaparser/issues/2044</a>
	fn is_java_lang_object(&self)nullnull
	/// @return true, if this represents {@code java.lang.Enum}
	/// @see ResolvedReferenceTypeDeclaration#isJavaLangEnum()
	fn is_java_lang_enum(&self)nullnull
	/// @return true, if this represents {@code java.lang.Record}
	/// @see ResolvedReferenceTypeDeclaration#isJavaLangRecord()
	fn is_java_lang_record(&self)nullnull
	// /
	// / boxing/unboxing capability
	// /
	/*
	     * Returns true if the reference type can be unboxed to the primitive type
	     * For example : Integer to int
	     */
	fn is_unboxable(&self)nullnull
	/*
	     * Returns true if the reference type can be unboxed to the specified primitive type
	     * For example : Integer to int
	     */
	fn is_unboxable_to(&self, primitive_type: null)nullnull
	/*
	     * Returns the optional corresponding primitive type
	     */
	fn to_unboxed_type(&self)nullnull
	// /
	// / Erasure
	// /
	// The erasure of a parameterized type (§4.5) G<T1,...,Tn> is |G|.
	fn erasure(&self)nullnull
	fn erasure_of_paramaters(&self, type_parameters_map: null)nullnull
	fn is_java_object(&self, rt: null)nullnull
	fn to_descriptor(&self)nullnull
}

impl com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl for ReferenceTypeImpl {
	fn as_type_parameter(&self) -> com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration { self.typeDeclaration.as_type_parameter()? }
	fn is_assignable_by_reference_type(&self, qname: String) -> bool { Stream::of(self.ASSIGNABLE_REFERENCE_TYPE).anyMatch(|ref_| ref_.equals(qname)) }
	fn mention(&self, type_parameters: Vec<com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration>) -> bool { self.type_parameters_values().stream().anyMatch(|tp| tp.mention(type_parameters)?) }
}

impl ReferenceTypeImpl {
	static ASSIGNABLE_REFERENCE_TYPE: &[String] = ["java.lang.Object", "java.lang.Cloneable", "java.io.Serializable"];

	pub fn undetermined_parameters(type_declaration: &com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		return ReferenceTypeImpl::new(type_declaration, &type_declaration.get_type_parameters().stream().map(ResolvedTypeVariable::new).collect(&Collectors::toList()));
	}

	pub fn new(type_declaration: &com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl {
		super(type_declaration);
	}

	pub fn new(type_declaration: &com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, type_arguments: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>) -> com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl {
		super(type_declaration, type_arguments);
	}
}

impl com::github::javaparser::resolution::types::resolved_type::ResolvedType for ReferenceTypeImpl {}

impl com::github::javaparser::resolution::types::parametrization::resolved_type_parametrized::ResolvedTypeParametrized for ReferenceTypeImpl {}

impl com::github::javaparser::resolution::types::parametrization::resolved_type_parameter_value_provider::ResolvedTypeParameterValueProvider for ReferenceTypeImpl {}