use crate::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use crate::com::github::javaparser::resolution::method_usage::MethodUsage;
use crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
use crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::Bound;
use crate::com::github::javaparser::resolution::model::typesystem::lazy_type::LazyType;
use crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameter_value_provider::ResolvedTypeParameterValueProvider;
use crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap;
use crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parametrized::ResolvedTypeParametrized;
use crate::com::github::javaparser::utils::pair::Pair;
use java::util;
use java::util::function::Function;
use java::util::stream::Collectors;

/// A ReferenceType like a class, an interface or an enum. Note that this type can contain also the values
/// specified for the type parameters.
/// @author Federico Tomassetti
pub struct ResolvedReferenceType {
	type_declaration: crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration,
	type_parameters_map: crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap,
}

impl ResolvedReferenceType {
	pub fn new(type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) /* thrown(java.lang.IllegalArgumentException | java.lang.RuntimeException) */ -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		let mut self_ = ResolvedReferenceType::new(type_declaration, &crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType::derive_params(type_declaration)?);
		self_
	}

	pub fn new(type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, type_arguments: &java::util::List) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		let mut self_ = ResolvedReferenceType {
			type_declaration: null,
			type_parameters_map: null,
		};

		if type_declaration == null {
			return Err(IllegalArgumentException::new("TypeDeclaration is not expected to be null"));
		}
		if type_declaration.is_type_parameter() {
			return Err(IllegalArgumentException::new("You should use only Classes, Interfaces and enums"));
		}
		if type_arguments.size() > 0 && type_arguments.size() != type_declaration.get_type_parameters().size() {
			return Err(IllegalArgumentException::new(&String::format("expected either zero type arguments or has many as defined in the declaration (%d). Found %d", &type_declaration.get_type_parameters().size(), &type_arguments.size())));
		}
		let type_parameters_map_builder: Builder = Builder::new();
		for i in 0..type_arguments.size() {
			type_parameters_map_builder.set_value(&type_declaration.get_type_parameters().get(i), &type_arguments.get(i));
		}
		self_.typeParametersMap = type_parameters_map_builder.build();
		self_.typeDeclaration = type_declaration;
		self_
	}

	//
	// Fields
	//
	// Constructors
	//
	// Public Object methods
	//
	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null {
			return false;
		}
		if java::lang::instance_of::<LazyType>(o) {
			/* final */ let lazy_type: LazyType = o as LazyType;
			if !lazy_type.is_reference_type() {
				return false;
			}
			return self.equals(&lazy_type.as_reference_type()?)?;
		}
		if self.getClass() != o.getClass() {
			return false;
		}
		let that: ResolvedReferenceType = o as ResolvedReferenceType;
		if !self.type_declaration.equals(that.typeDeclaration) {
			return false;
		}
		if !self.type_parameters_map.equals(that.typeParametersMap) {
			return false;
		}
		return true;
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = self.type_declaration.hashCode();
		result = 31 * result + self.type_parameters_map.hash_code();
		return result;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "ReferenceType{" + self.get_qualified_name() + ", typeParametersMap=" + self.type_parameters_map + '}';
	}

	// /
	// / Relation with other types
	// /
	pub fn is_reference_type(&self) -> bool {
		return true;
	}

	// /
	// / Downcasting
	// /
	pub fn as_reference_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		return self;
	}

	// /
	// / Naming
	// /
	pub fn describe(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		if self.has_name() {
			sb.append(&self.type_declaration.get_qualified_name());
		} else {
			sb.append("<anonymous class>");
		}
		if !self.type_parameters_map().is_empty() {
			sb.append("<");
			sb.append(&String::join(", ", &self.type_declaration.get_type_parameters().stream().map(|tp| self.type_parameters_map().get_value(tp).describe()).collect(&Collectors::toList())));
			sb.append(">");
		}
		return sb.toString();
	}

	// /
	// / TypeParameters
	// /
	/// Execute a transformation on all the type parameters of this element.
	pub fn transform_type_parameters(&self, transformer: &crate::com::github::javaparser::resolution::types::resolved_type_transformer::ResolvedTypeTransformer) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {}

	pub fn replace_type_variables(&self, tp_to_replace: &crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, replaced: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType, inferred_types: &java::util::Map) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if replaced == null {
			return Err(IllegalArgumentException::new());
		}
		let mut result: ResolvedReferenceType = self;
		let mut i: i32 = 0;
		for tp in self.type_parameters_values() {
			let transformed_tp: ResolvedType = tp.replace_type_variables(tp_to_replace, replaced, inferred_types);
			// Identity comparison on purpose
			if tp.is_type_variable() && tp.as_type_variable()?.describe().equals(&tp_to_replace.get_name()) {
				inferred_types.put(&tp.as_type_parameter()?, replaced);
			}
			// FIXME
			if true {
				let type_parameters_corrected: List = result.as_reference_type().type_parameters_values();
				type_parameters_corrected.set(i, transformed_tp);
				result = self.create(self.type_declaration, type_parameters_corrected);
			}
			i += 1;
		}
		let values: List = result.type_parameters_values();
		// FIXME
		if values.contains(tp_to_replace) {
			let index: i32 = values.indexOf(tp_to_replace);
			values.set(index, replaced);
			if result.get_type_declaration().isPresent() {
				return self.create(&result.get_type_declaration().get(), values);
			}
		}
		return result;
	}

	// /
	// / Assignability
	// /
	/// This method checks if ThisType t = new OtherType() would compile.
	pub fn is_assignable_by(&self, other: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {}

	// /
	// / Ancestors
	// /
	/// Return all ancestors, that means all superclasses and interfaces.
	/// This list should always include Object (unless this is a reference to Object).
	/// The type typeParametersValues should be expressed in terms of this type typeParametersValues.
	/// The default order of presenting ancestors corresponds to a search in depth.
	/// <p>
	/// For example, given:
	/// <p>
	/// class Foo&lt;A, B&gt; {}
	/// class Bar&lt;C&gt; extends Foo&lt;C, String&gt; {}
	/// <p>
	/// a call to getAllAncestors on a reference to Bar having type parameter Boolean should include
	/// Foo&lt;Boolean, String&gt;.
	pub fn get_all_ancestors(&self) -> java::util::List {}

	/// Return all ancestors, that means all superclasses and interfaces.
	/// This list should always include Object (unless this is a reference to Object).
	/// The type typeParametersValues should be expressed in terms of this type typeParametersValues.
	pub fn get_all_ancestors(&self, traverser: &java::util::function::Function) -> java::util::List {}

	/// Return direct ancestors, that means the superclasses and interfaces implemented directly.
	/// This list should include Object if the class has no other superclass or the interface is not extending another interface.
	/// There is an exception for Object itself.
	pub fn get_direct_ancestors(&self) -> java::util::List {}

	pub fn get_all_interfaces_ancestors(&self) -> java::util::List {
		return self.get_all_ancestors().stream().filter(|it| it.get_type_declaration().isPresent()).filter(|it| it.get_type_declaration().get().is_interface()).collect(&Collectors::toList());
	}

	pub fn get_all_classes_ancestors(&self) -> java::util::List {
		return self.get_all_ancestors().stream().filter(|it| it.get_type_declaration().isPresent()).filter(|it| it.get_type_declaration().get().is_class()).collect(&Collectors::toList());
	}

	// /
	// / Type parameters
	// /
	/// Get the type associated with the type parameter with the given name.
	/// It returns Optional.empty unless the type declaration declares a type parameter with the given name.
	pub fn get_generic_parameter_by_name(&self, name: &java::lang::String) -> java::util::Optional {
		for tp in self.type_declaration.get_type_parameters() {
			if tp.get_name().equals(name) {
				return Optional::of(&self.type_parameters_map().get_value(tp));
			}
		}
		return Optional::empty();
	}

	/// Get the values for all type parameters declared on this type.
	/// The list can be empty for raw types.
	pub fn type_parameters_values(&self) -> java::util::List {
		return if self.typeParametersMap.is_empty() { Collections::emptyList() } else { self.type_declaration.get_type_parameters().stream().map(|tp| self.type_parameters_map.get_value(tp)).collect(&Collectors::toList()) };
	}

	/// Get the values for all type parameters declared on this type.
	/// In case of raw types the values correspond to TypeVariables.
	pub fn get_type_parameters_map(&self) -> java::util::List {
		let type_parameters_map: List = ArrayList::new();
		if !self.is_raw_type() {
			for i in 0..self.type_declaration.get_type_parameters().size() {
				type_parameters_map.add(Pair::new(&self.type_declaration.get_type_parameters().get(i), &self.type_parameters_values().get(i)));
			}
		}
		return type_parameters_map;
	}

	pub fn type_parameters_map(&self) -> crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap {
		return self.type_parameters_map;
	}

	// /
	// / Other methods introduced by ReferenceType
	// /
	/// Corresponding TypeDeclaration
	pub fn get_type_declaration(&self) -> java::util::Optional {
		return Optional::of(self.type_declaration);
	}

	/// The type of the field could be different from the one in the corresponding FieldDeclaration because
	/// type variables would be solved.
	pub fn get_field_type(&self, name: &java::lang::String) -> java::util::Optional {
		if !self.type_declaration.has_field(name) {
			return Optional::empty();
		}
		let mut r#type: ResolvedType = self.type_declaration.get_field(name)?.get_type();
		r#type = self.use_this_type_parameters_on_the_given_type(r#type)?;
		return Optional::of(r#type);
	}

	/// Has the TypeDeclaration a name? Anonymous classes do not have one.
	pub fn has_name(&self) -> bool {
		return self.type_declaration.has_name();
	}

	/// Qualified name of the declaration.
	pub fn get_qualified_name(&self) -> java::lang::String {
		return self.type_declaration.get_qualified_name();
	}

	/// Id of the declaration. It corresponds to the qualified name, unless for local classes.
	pub fn get_id(&self) -> java::lang::String {
		return self.type_declaration.get_id();
	}

	/// Methods declared on this type.
	pub fn get_declared_methods(&self) -> java::util::Set {}

	/// Fields declared on this type.
	pub fn get_declared_fields(&self) -> java::util::Set {}

	/*
	     * A class or interface whose declaration has one or more type parameters is a
	     * generic class or interface [JLS, 8.1.2, 9.1.2]. For example, the List
	     * interface has a single type parameter, E, representing its element type.
	     * A raw type, is the name of the generic type used without any accompanying type
	     * parameters [JLS, 4.8]. For example, the raw type corresponding to List<E> is
	     * List.
	     */
	pub fn is_raw_type(&self) -> bool {
		if !self.type_declaration.get_type_parameters().isEmpty() {
			if self.type_parameters_map().is_empty() {
				return true;
			}
		}
		return false;
	}

	pub fn type_param_value(&self, type_parameter_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) -> java::util::Optional {
		if type_parameter_declaration.declared_on_method() {
			return Err(IllegalArgumentException::new());
		}
		if !self.get_type_declaration().isPresent() {
			// TODO: Consider IllegalStateException or similar
			return Optional::empty();
		}
		let type_id: String = self.get_type_declaration().get().get_id();
		if type_id.equals(&type_parameter_declaration.get_container_id()) {
			return Optional::of(&self.type_parameters_map().get_value(type_parameter_declaration));
		}
		for ancestor in self.get_all_ancestors() {
			if ancestor.get_id().equals(&type_parameter_declaration.get_container_id()) {
				return Optional::of(&ancestor.type_parameters_map().get_value(type_parameter_declaration));
			}
		}
		return Optional::empty();
	}

	/// @return A copy of the current reference type, without type parameters.
	pub fn to_raw_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {}

	/// Get a list of all the methods available on this type. This list includes methods declared in this type and
	/// methods inherited. This list includes methods of all sort of visibility. However it does not include methods
	/// that have been overwritten.
	pub fn get_all_methods(&self) -> java::util::List {
		if !self.get_type_declaration().isPresent() {
			// empty list -- consider IllegalStateException or similar
			return ArrayList::new();
		}
		// Get the methods declared directly on this.
		let all_methods: List = LinkedList::new(&self.get_type_declaration().get().get_declared_methods());
		// Also get methods inherited from ancestors.
		self.get_direct_ancestors().forEach(|a| all_methods.addAll(&a.get_all_methods()));
		return all_methods;
	}

	/// Fields which are visible to inheritors. They include all inherited fields which are visible to this
	/// type plus all declared fields which are not private.
	pub fn get_all_fields_visible_to_inheritors(&self) -> java::util::List {
		let res: List = LinkedList::new(&self.get_declared_fields().stream().filter(|f| f.access_specifier() != crate::com::github::javaparser::ast::access_specifier::AccessSpecifier::Private).collect(&Collectors::toList()));
		self.get_direct_ancestors().forEach(|a| res.addAll(&a.get_all_fields_visible_to_inheritors()));
		return res;
	}

	pub fn get_all_methods_visible_to_inheritors(&self) -> java::util::List {
		return self.get_all_methods().stream().filter(|m| m.access_specifier() != crate::com::github::javaparser::ast::access_specifier::AccessSpecifier::Private).collect(&Collectors::toList());
	}

	//
	// Protected methods
	//
	fn create(&self, type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, type_parameters: &java::util::List) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {}

	fn create(&self, type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, type_parameters_map: &crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		return self.create(type_declaration, &type_declaration.get_type_parameters().stream().map(typeParametersMap::getValue).collect(&Collectors::toList()));
	}

	fn create(&self, type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {}

	/*
	     * Verify if the resolved type is a boxing type of a primitive
	     */
	fn is_corresponding_boxing_type(&self, type_name: &java::lang::String) -> bool {
		let resolved_primitive_type: ResolvedPrimitiveType = ResolvedPrimitiveType::by_name(type_name)? as ResolvedPrimitiveType;
		return self.get_qualified_name().equals(&resolved_primitive_type.get_box_type_q_name());
	}

	fn compare_considering_type_parameters(&self, other: &crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType) -> bool {
		if other.equals(self)? {
			return true;
		}
		if self.get_qualified_name().equals(&other.get_qualified_name()) {
			if self.is_raw_type() || other.is_raw_type() {
				return true;
			}
			let type_parameters_values: List = self.type_parameters_values();
			if type_parameters_values.size() != other.type_parameters_values().size() {
				return Err(IllegalStateException::new());
			}
			for i in 0..type_parameters_values.size() {
				let this_param: ResolvedType = type_parameters_values.get(i);
				let other_param: ResolvedType = other.type_parameters_values().get(i);
				if !this_param.equals(other_param) {
					if java::lang::instance_of::<ResolvedWildcard>(this_param) {
						let this_param_as_wildcard: ResolvedWildcard = this_param as ResolvedWildcard;
						if this_param_as_wildcard.is_super() && other_param.is_assignable_by(&this_param_as_wildcard.get_bounded_type()?) {// ok
						} else if this_param_as_wildcard.is_extends() && this_param_as_wildcard.get_bounded_type()?.is_assignable_by(other_param) {// ok
						} else if !this_param_as_wildcard.is_bounded() {// ok
						} else {
							return false;
						}
					} else {
						if java::lang::instance_of::<ResolvedTypeVariable>(this_param) && java::lang::instance_of::<ResolvedTypeVariable>(other_param) {
							// Here we want to compare something like @{code C extends Comparable<C>} with @{code K
							// extends Comparable<K>}
							// we have to compare the type of the erased bound (in this example the type @{code
							// Comparable}).
							let this_bounds: List = this_param.as_type_variable()?.as_type_parameter().get_bounds().stream().map(Bound::getType).map(|r#type| r#type.erasure()).collect(&Collectors::toList());
							let other_bounds: List = other_param.as_type_variable()?.as_type_parameter().get_bounds().stream().map(Bound::getType).map(|r#type| r#type.erasure()).collect(&Collectors::toList());
							return this_bounds.size() == other_bounds.size() && other_bounds.containsAll(this_bounds);
						}
						if !(java::lang::instance_of::<ResolvedTypeVariable>(this_param)) && java::lang::instance_of::<ResolvedTypeVariable>(other_param) {
							return self.compare_considering_variable_type_parameters(this_param, other_param as ResolvedTypeVariable);
						}
						if java::lang::instance_of::<ResolvedTypeVariable>(this_param) && !(java::lang::instance_of::<ResolvedTypeVariable>(other_param)) {
							return self.compare_considering_variable_type_parameters(other_param, this_param as ResolvedTypeVariable);
						}
						return false;
					}
				}
			}
			return true;
		}
		return false;
	}

	//
	// Private methods
	//
	fn compare_considering_variable_type_parameters(&self, reference_type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType, type_variable: &crate::com::github::javaparser::resolution::types::resolved_type_variable::ResolvedTypeVariable) -> bool {
		// verify if the ResolvedTypeVariable has only one type variable and the bound is
		// not a reference type with a bound parameter
		// for example EnumSet<E> noneOf(Class<E> elementType)
		let bounds: List = type_variable.as_type_variable().as_type_parameter().get_bounds();
		if bounds.size() == 1 {
			let bound_type: ResolvedType = bounds.get(0).get_type();
			let has_type_parameter: bool = bound_type.is_reference_type() && !bound_type.as_reference_type()?.typeParametersMap.is_empty();
			return if has_type_parameter { self.compare_considering_type_parameters(&bound_type.as_reference_type()?)? } else { bound_type.is_assignable_by(reference_type) };
		}
		return false;
	}

	fn derive_params(type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> java::util::List {
		if type_declaration == null {
			return Err(IllegalArgumentException::new("TypeDeclaration is not expected to be null"));
		}
		let type_parameters: List = type_declaration.get_type_parameters();
		if type_parameters == null {
			return Err(RuntimeException::new("Type parameters are not expected to be null"));
		}
		return type_parameters.stream().map(ResolvedTypeVariable::new).collect(&Collectors::toList());
	}

	pub fn derive_type_parameters(&self, type_parameters_map: &crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {}

	/// We don't make this _ex_plicit in the data representation because that would affect codegen
	/// and make everything generate like {@code <T extends Object>} instead of {@code <T>}
	/// @return true, if this represents {@code java.lang.Object}
	/// @see ResolvedReferenceTypeDeclaration#isJavaLangObject()
	/// @see <a href="https://github.com/javaparser/javaparser/issues/2044">https://github.com/javaparser/javaparser/issues/2044</a>
	pub fn is_java_lang_object(&self) -> bool {
		return // Consider anonymous classes
		self.is_reference_type() && self.has_name() && self.get_qualified_name().equals(crate::com::github::javaparser::resolution::types::resolved_reference_type::JAVA_LANG_OBJECT);
	}

	/// @return true, if this represents {@code java.lang.Enum}
	/// @see ResolvedReferenceTypeDeclaration#isJavaLangEnum()
	pub fn is_java_lang_enum(&self) -> bool {
		return // Consider anonymous classes
		self.is_reference_type() && self.has_name() && self.get_qualified_name().equals(crate::com::github::javaparser::resolution::types::resolved_reference_type::JAVA_LANG_ENUM);
	}

	/// @return true, if this represents {@code java.lang.Record}
	/// @see ResolvedReferenceTypeDeclaration#isJavaLangRecord()
	pub fn is_java_lang_record(&self) -> bool {
		return // Consider anonymous classes
		self.is_reference_type() && self.has_name() && self.get_qualified_name().equals(crate::com::github::javaparser::resolution::types::resolved_reference_type::JAVA_LANG_RECORD);
	}

	// /
	// / boxing/unboxing capability
	// /
	/*
	     * Returns true if the reference type can be unboxed to the primitive type
	     * For example : Integer to int
	     */
	pub fn is_unboxable(&self) -> bool {
		return Arrays::stream(&ResolvedPrimitiveType::values()).anyMatch(|pt| self.get_qualified_name().equals(&pt.get_box_type_q_name()));
	}

	/*
	     * Returns true if the reference type can be unboxed to the specified primitive type
	     * For example : Integer to int
	     */
	pub fn is_unboxable_to(&self, primitive_type: &crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType) -> bool {
		return primitive_type.get_box_type_q_name().equals(&self.as_reference_type().describe());
	}

	/*
	     * Returns the optional corresponding primitive type
	     */
	pub fn to_unboxed_type(&self) -> java::util::Optional {
		return Arrays::stream(&ResolvedPrimitiveType::values()).filter(|pt| self.as_reference_type().get_qualified_name().equals(&pt.get_box_type_q_name())).findFirst();
	}

	// /
	// / Erasure
	// /
	// The erasure of a parameterized type (§4.5) G<T1,...,Tn> is |G|.
	pub fn erasure(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if !self.type_declaration.is_generic() {
			return self;
		}
		return self.create(self.type_declaration, &self.erasure_of_paramaters(self.type_parameters_map));
	}

	fn erasure_of_paramaters(&self, type_parameters_map: &crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap) -> java::util::List {
		return ArrayList::new();
	}

	fn is_java_object(&self, rt: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return rt != null && rt.is_reference_type() && rt.as_reference_type()?.is_java_lang_object();
	}

	pub fn to_descriptor(&self) -> java::lang::String {
		return String::format("L%s;", &self.get_qualified_name().replace(".", "/"));
	}
}

impl crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType for ResolvedReferenceType {}

impl crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parametrized::ResolvedTypeParametrized for ResolvedReferenceType {}

impl crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameter_value_provider::ResolvedTypeParameterValueProvider for ResolvedReferenceType {}

static JAVA_LANG_ENUM: java::lang::String = java::lang::class_of::<Enum>().getCanonicalName();

static JAVA_LANG_OBJECT: java::lang::String = java::lang::class_of::<Object>().getCanonicalName();

static JAVA_LANG_RECORD: java::lang::String = "java.lang.Record";