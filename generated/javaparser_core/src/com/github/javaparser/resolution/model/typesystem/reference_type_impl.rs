use crate::com::github::javaparser::resolution::method_usage::MethodUsage;
use crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
use crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use crate::com::github::javaparser::resolution::logic::functional_interface_logic::FunctionalInterfaceLogic;
use crate::com::github::javaparser::resolution::model::lambda_argument_type_placeholder::LambdaArgumentTypePlaceholder;
use crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::resolution::types::resolved_type_transformer::ResolvedTypeTransformer;
use crate::com::github::javaparser::resolution::types::resolved_type_variable::ResolvedTypeVariable;
use crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap;
use java::util;
use java::util::function::Function;
use java::util::stream::Collectors;
use java::util::stream::Stream;

/// @author Federico Tomassetti
pub trait ReferenceTypeImpl: crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
	fn as_type_parameter(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
	fn is_assignable_by_reference_type(&self, qname: &java::lang::String) -> bool;
	fn mention(&self, type_parameters: &java::util::List) -> bool;
}

pub struct ReferenceTypeImpl {
	base: crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType,
}

impl crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType for ReferenceTypeImpl {
	//
	// Fields
	//
	// Constructors
	//
	// Public Object methods
	//
	fn equals(&self, o: &java::lang::Object) -> bool {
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
		if !self.base.type_declaration.equals(that.typeDeclaration) {
			return false;
		}
		if !self.base.type_parameters_map.equals(that.typeParametersMap) {
			return false;
		}
		return true;
	}
	fn hash_code(&self) -> i32 {
		let mut result: i32 = self.base.type_declaration.hashCode();
		result = 31 * result + self.base.type_parameters_map.hash_code();
		return result;
	}
	fn to_string(&self) -> java::lang::String { "ReferenceType{" + self.get_qualified_name() + ", typeParametersMap=" + self.base.type_parameters_map + '}' }
	// /
	// / Relation with other types
	// /
	fn is_reference_type(&self) -> bool { true }
	// /
	// / Downcasting
	// /
	fn as_reference_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { self }
	// /
	// / Naming
	// /
	fn describe(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		if self.has_name() {
			sb.append(&self.base.type_declaration.get_qualified_name());
		} else {
			sb.append("<anonymous class>");
		}
		if !self.type_parameters_map().is_empty() {
			sb.append("<");
			sb.append(&String::join(", ", &self.base.type_declaration.get_type_parameters().stream().map(|tp| self.type_parameters_map().get_value(tp).describe()).collect(&Collectors::toList())));
			sb.append(">");
		}
		return sb.toString();
	}
	/// Execute a transformation on all the type parameters of this element.
	fn transform_type_parameters(&self, transformer: &crate::com::github::javaparser::resolution::types::resolved_type_transformer::ResolvedTypeTransformer) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let mut result: ResolvedType = self;
		let mut i: i32 = 0;
		for tp in self.type_parameters_values() {
			let transformed_tp: ResolvedType = transformer.transform(tp);
			// Identity comparison on purpose
			if transformed_tp != tp {
				let type_parameters_corrected: List = result.as_reference_type()?.type_parameters_values();
				type_parameters_corrected.set(i, transformed_tp);
				result = self.create(self.base.type_declaration, type_parameters_corrected);
			}
			i += 1;
		}
		return result;
	}
	fn replace_type_variables(&self, tp_to_replace: &crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, replaced: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType, inferred_types: &java::util::Map) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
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
				result = self.create(self.base.type_declaration, type_parameters_corrected);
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
	/// This method checks if ThisType t = new OtherType() would compile.
	fn is_assignable_by(&self, other: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if java::lang::instance_of::<NullType>(other) {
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
			return other.is_numeric_type() && self.is_reference_type() && self.as_reference_type().get_qualified_name().equals(&java::lang::class_of::<Number>().getCanonicalName());
		}
		if java::lang::instance_of::<LambdaArgumentTypePlaceholder>(other) {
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
					if self.is_assignable_by(&bound.get_type()) {
						return true;
					}
				}
			}
			return false;
		}
		if other.is_constraint() {
			return self.is_assignable_by(&other.as_constraint_type()?.get_bound());
		}
		if other.is_wildcard() {
			if self.is_java_lang_object() {
				return true;
			}
			if other.as_wildcard()?.is_extends() {
				return self.is_assignable_by(&other.as_wildcard()?.get_bounded_type()?);
			}
			return false;
		}
		if other.is_union_type() {
			let common: Optional = other.as_union_type()?.get_common_ancestor();
			return common.map(|ancestor| self.is_assignable_by(ancestor)).orElse(false);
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
	fn get_all_ancestors(&self) -> java::util::List { self.get_all_ancestors(ResolvedReferenceTypeDeclaration.depthFirstFunc) }
	/*
	     * Get all ancestors with the default traverser (depth first)
	     */
	fn get_all_ancestors(&self) -> java::util::List { self.get_all_ancestors(ResolvedReferenceTypeDeclaration.depthFirstFunc) }
	fn get_direct_ancestors(&self) -> java::util::List {
		// We need to go through the inheritance line and propagate the type parameters
		let mut ancestors: List = self.base.type_declaration.get_ancestors();
		ancestors = ancestors.stream().map(|a| self.type_parameters_map().replace_all(a).as_reference_type()?).collect(&Collectors::toList());
		// Conditionally re-insert java.lang.Object as an ancestor.
		if self.get_type_declaration().isPresent() {
			let this_type_declaration: ResolvedReferenceTypeDeclaration = self.get_type_declaration().get();
			// The superclass of interfaces is always null
			if this_type_declaration.is_class() {
				let optional_super_class: Optional = this_type_declaration.as_class()?.get_super_class();
				let super_class_is_java_lang_object: bool = optional_super_class.isPresent() && optional_super_class.get().is_java_lang_object();
				let this_is_java_lang_object: bool = this_type_declaration.as_class()?.is_java_lang_object();
				if super_class_is_java_lang_object && !this_is_java_lang_object {
					ancestors.add(&optional_super_class.get());
				}
			}
		}
		return ancestors;
	}
	fn get_all_interfaces_ancestors(&self) -> java::util::List { self.get_all_ancestors().stream().filter(|it| it.get_type_declaration().isPresent()).filter(|it| it.get_type_declaration().get().is_interface()).collect(&Collectors::toList()) }
	fn get_all_classes_ancestors(&self) -> java::util::List { self.get_all_ancestors().stream().filter(|it| it.get_type_declaration().isPresent()).filter(|it| it.get_type_declaration().get().is_class()).collect(&Collectors::toList()) }
	// /
	// / Type parameters
	// /
	/// Get the type associated with the type parameter with the given name.
	/// It returns Optional.empty unless the type declaration declares a type parameter with the given name.
	fn get_generic_parameter_by_name(&self, name: &java::lang::String) -> java::util::Optional {
		for tp in self.base.type_declaration.get_type_parameters() {
			if tp.get_name().equals(name) {
				return Optional::of(&self.type_parameters_map().get_value(tp));
			}
		}
		return Optional::empty();
	}
	/// Get the values for all type parameters declared on this type.
	/// The list can be empty for raw types.
	fn type_parameters_values(&self) -> java::util::List { if self.base.typeParametersMap.is_empty() { Collections::emptyList() } else { self.base.type_declaration.get_type_parameters().stream().map(|tp| self.base.type_parameters_map.get_value(tp)).collect(&Collectors::toList()) } }
	/// Get the values for all type parameters declared on this type.
	/// In case of raw types the values correspond to TypeVariables.
	fn get_type_parameters_map(&self) -> java::util::List {
		let type_parameters_map: List = ArrayList::new();
		if !self.is_raw_type() {
			for i in 0..self.base.type_declaration.get_type_parameters().size() {
				type_parameters_map.add(Pair::new(&self.base.type_declaration.get_type_parameters().get(i), &self.type_parameters_values().get(i)));
			}
		}
		return type_parameters_map;
	}
	fn type_parameters_map(&self) -> crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap { self.base.type_parameters_map }
	// /
	// / Other methods introduced by ReferenceType
	// /
	/// Corresponding TypeDeclaration
	fn get_type_declaration(&self) -> java::util::Optional { Optional::of(self.base.type_declaration) }
	/// The type of the field could be different from the one in the corresponding FieldDeclaration because
	/// type variables would be solved.
	fn get_field_type(&self, name: &java::lang::String) -> java::util::Optional {
		if !self.base.type_declaration.has_field(name) {
			return Optional::empty();
		}
		let mut r#type: ResolvedType = self.base.type_declaration.get_field(name)?.get_type();
		r#type = self.use_this_type_parameters_on_the_given_type(r#type)?;
		return Optional::of(r#type);
	}
	/// Has the TypeDeclaration a name? Anonymous classes do not have one.
	fn has_name(&self) -> bool { self.base.type_declaration.has_name() }
	/// Qualified name of the declaration.
	fn get_qualified_name(&self) -> java::lang::String { self.base.type_declaration.get_qualified_name() }
	/// Id of the declaration. It corresponds to the qualified name, unless for local classes.
	fn get_id(&self) -> java::lang::String { self.base.type_declaration.get_id() }
	fn get_declared_methods(&self) -> java::util::Set {
		// TODO replace variables
		let methods: Set = HashSet::new();
		self.get_type_declaration().ifPresent(|reference_type_declaration| {
			for method_declaration in reference_type_declaration.get_declared_methods() {
				let method_usage: MethodUsage = MethodUsage::new(method_declaration);
				methods.add(method_usage);
			}
		});
		return methods;
	}
	fn get_declared_fields(&self) -> java::util::Set {
		let all_fields: Set = LinkedHashSet::new();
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
	fn is_raw_type(&self) -> bool {
		if !self.base.type_declaration.get_type_parameters().isEmpty() {
			if self.type_parameters_map().is_empty() {
				return true;
			}
		}
		return false;
	}
	fn type_param_value(&self, type_parameter_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) -> java::util::Optional {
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
	fn to_raw_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if self.is_raw_type() {
			return self;
		}
		return ReferenceTypeImpl::new(self.base.type_declaration, &Collections::emptyList());
	}
	/// Get a list of all the methods available on this type. This list includes methods declared in this type and
	/// methods inherited. This list includes methods of all sort of visibility. However it does not include methods
	/// that have been overwritten.
	fn get_all_methods(&self) -> java::util::List {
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
	fn get_all_fields_visible_to_inheritors(&self) -> java::util::List {
		let res: List = LinkedList::new(&self.get_declared_fields().stream().filter(|f| f.access_specifier() != crate::com::github::javaparser::ast::access_specifier::AccessSpecifier::Private).collect(&Collectors::toList()));
		self.get_direct_ancestors().forEach(|a| res.addAll(&a.get_all_fields_visible_to_inheritors()));
		return res;
	}
	fn get_all_methods_visible_to_inheritors(&self) -> java::util::List { self.get_all_methods().stream().filter(|m| m.access_specifier() != crate::com::github::javaparser::ast::access_specifier::AccessSpecifier::Private).collect(&Collectors::toList()) }
	fn create(&self, type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, type_parameters_corrected: &java::util::List) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { ReferenceTypeImpl::new(type_declaration, type_parameters_corrected) }
	fn create(&self, type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, type_parameters_corrected: &java::util::List) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { ReferenceTypeImpl::new(type_declaration, type_parameters_corrected) }
	fn create(&self, type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, type_parameters_corrected: &java::util::List) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { ReferenceTypeImpl::new(type_declaration, type_parameters_corrected) }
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
							return self.compare_considering_variable_type_parameters(this_param, other_param as ResolvedTypeVariable)?;
						}
						if java::lang::instance_of::<ResolvedTypeVariable>(this_param) && !(java::lang::instance_of::<ResolvedTypeVariable>(other_param)) {
							return self.compare_considering_variable_type_parameters(other_param, this_param as ResolvedTypeVariable)?;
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
	fn derive_type_parameters(&self, type_parameters_map: &crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { self.create(self.base.type_declaration, type_parameters_map) }
	/// We don't make this _ex_plicit in the data representation because that would affect codegen
	/// and make everything generate like {@code <T extends Object>} instead of {@code <T>}
	/// @return true, if this represents {@code java.lang.Object}
	/// @see ResolvedReferenceTypeDeclaration#isJavaLangObject()
	/// @see <a href="https://github.com/javaparser/javaparser/issues/2044">https://github.com/javaparser/javaparser/issues/2044</a>
	fn is_java_lang_object(&self) -> bool { // Consider anonymous classes
	self.is_reference_type() && self.has_name() && self.get_qualified_name().equals(crate::com::github::javaparser::resolution::types::resolved_reference_type::JAVA_LANG_OBJECT) }
	/// @return true, if this represents {@code java.lang.Enum}
	/// @see ResolvedReferenceTypeDeclaration#isJavaLangEnum()
	fn is_java_lang_enum(&self) -> bool { // Consider anonymous classes
	self.is_reference_type() && self.has_name() && self.get_qualified_name().equals(crate::com::github::javaparser::resolution::types::resolved_reference_type::JAVA_LANG_ENUM) }
	/// @return true, if this represents {@code java.lang.Record}
	/// @see ResolvedReferenceTypeDeclaration#isJavaLangRecord()
	fn is_java_lang_record(&self) -> bool { // Consider anonymous classes
	self.is_reference_type() && self.has_name() && self.get_qualified_name().equals(crate::com::github::javaparser::resolution::types::resolved_reference_type::JAVA_LANG_RECORD) }
	// /
	// / boxing/unboxing capability
	// /
	/*
	     * Returns true if the reference type can be unboxed to the primitive type
	     * For example : Integer to int
	     */
	fn is_unboxable(&self) -> bool { Arrays::stream(&ResolvedPrimitiveType::values()).anyMatch(|pt| self.get_qualified_name().equals(&pt.get_box_type_q_name())) }
	/*
	     * Returns true if the reference type can be unboxed to the specified primitive type
	     * For example : Integer to int
	     */
	fn is_unboxable_to(&self, primitive_type: &crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType) -> bool { primitive_type.get_box_type_q_name().equals(&self.as_reference_type().describe()) }
	/*
	     * Returns the optional corresponding primitive type
	     */
	fn to_unboxed_type(&self) -> java::util::Optional { Arrays::stream(&ResolvedPrimitiveType::values()).filter(|pt| self.as_reference_type().get_qualified_name().equals(&pt.get_box_type_q_name())).findFirst() }
	// /
	// / Erasure
	// /
	// The erasure of a parameterized type (§4.5) G<T1,...,Tn> is |G|.
	fn erasure(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if !self.base.type_declaration.is_generic() {
			return self;
		}
		return self.create(self.base.type_declaration, &self.erasure_of_paramaters(self.base.type_parameters_map));
	}
	fn erasure_of_paramaters(&self, type_parameters_map: &crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap) -> java::util::List { ArrayList::new() }
	fn is_java_object(&self, rt: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool { rt != null && rt.is_reference_type() && rt.as_reference_type()?.is_java_lang_object() }
	fn to_descriptor(&self) -> java::lang::String { String::format("L%s;", &self.get_qualified_name().replace(".", "/")) }
}

impl crate::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl for ReferenceTypeImpl {
	fn as_type_parameter(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration { self.base.typeDeclaration.as_type_parameter()? }
	fn is_assignable_by_reference_type(&self, qname: &java::lang::String) -> bool { Stream::of(crate::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ASSIGNABLE_REFERENCE_TYPE).anyMatch(|r#ref| r#ref.equals(qname)) }
	fn mention(&self, type_parameters: &java::util::List) -> bool { self.type_parameters_values().stream().anyMatch(|tp| tp.mention(type_parameters)?) }
}

impl ReferenceTypeImpl {
	pub fn undetermined_parameters(type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		return ReferenceTypeImpl::new(type_declaration, &type_declaration.get_type_parameters().stream().map(ResolvedTypeVariable::new).collect(&Collectors::toList()));
	}

	pub fn new(type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> crate::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl {
		let mut self_ = ReferenceTypeImpl {
			base: ResolvedReferenceType::new(type_declaration),
		};
		self_
	}

	pub fn new(type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, type_arguments: &java::util::List) -> crate::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl {
		let mut self_ = ReferenceTypeImpl {
			base: ResolvedReferenceType::new(type_declaration, type_arguments),
		};
		self_
	}
}

impl crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType for ReferenceTypeImpl {}

impl crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parametrized::ResolvedTypeParametrized for ReferenceTypeImpl {}

impl crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameter_value_provider::ResolvedTypeParameterValueProvider for ReferenceTypeImpl {}

static ASSIGNABLE_REFERENCE_TYPE: &[java::lang::String] = &["java.lang.Object", "java.lang.Cloneable", "java.io.Serializable"];