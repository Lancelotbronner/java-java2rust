use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::isRecordType;
use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types;
use java::lang::reflect::GenericArrayType;
use java::lang::reflect::Modifier;
use java::lang::reflect::ParameterizedType;
use java::lang::reflect::WildcardType;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::List;

/// @author Federico Tomassetti
pub struct ReflectionFactory;

impl ReflectionFactory {
	pub fn type_declaration_for(clazz: &java::lang::Class, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		if clazz.isArray() {
			return Err(IllegalArgumentException::new("No type declaration available for an Array"));
		}
		if clazz.isPrimitive() {
			return Err(IllegalArgumentException::new());
		}
		if clazz.isAnnotation() {
			return ReflectionAnnotationDeclaration::new(clazz, type_solver);
		}
		if clazz.isInterface() {
			return ReflectionInterfaceDeclaration::new(clazz, type_solver);
		}
		if clazz.isEnum() {
			return ReflectionEnumDeclaration::new(clazz, type_solver);
		}
		if crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::is_record_type(clazz) {
			return ReflectionRecordDeclaration::new(clazz, type_solver);
		}
		return ReflectionClassDeclaration::new(clazz, type_solver);
	}

	pub fn type_usage_for(r#type: &java::lang::reflect::Type, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<TypeVariable>(r#type) {
			let tv: TypeVariable = r#type as TypeVariable;
			let declared_on_class: bool = java::lang::instance_of::<Type>(tv.getGenericDeclaration());
			let type_parameter: ResolvedTypeParameterDeclaration = ReflectionTypeParameter::new(tv, declared_on_class, type_solver);
			return ResolvedTypeVariable::new(type_parameter);
		}
		if java::lang::instance_of::<ParameterizedType>(r#type) {
			let pt: ParameterizedType = r#type as ParameterizedType;
			let mut raw_type: ResolvedReferenceType = crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_factory::ReflectionFactory::type_usage_for(&pt.getRawType(), type_solver)?.as_reference_type()?;
			let actual_types: List = ArrayList::new();
			actual_types.addAll(&Arrays::asList(&pt.getActualTypeArguments()));
			// we consume the actual types
			raw_type = raw_type.transform_type_parameters(|tp| crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_factory::ReflectionFactory::type_usage_for(&actual_types.remove(0), type_solver)?).as_reference_type()?;
			return raw_type;
		}
		if java::lang::instance_of::<Class>(r#type) {
			let c: Class = r#type as Class;
			if c.isPrimitive() {
				if c.getName().equals(&Void::TYPE.getName()) {
					return javaparser_core::com::github::javaparser::resolution::types::resolved_void_type::INSTANCE;
				}
				return ResolvedPrimitiveType::by_name(&c.getName())?;
			}
			if c.isArray() {
				return ResolvedArrayType::new(&crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_factory::ReflectionFactory::type_usage_for(&c.getComponentType(), type_solver)?);
			}
			return ReferenceTypeImpl::new(&crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_factory::ReflectionFactory::type_declaration_for(c, type_solver)?);
		}
		if java::lang::instance_of::<GenericArrayType>(r#type) {
			let generic_array_type: GenericArrayType = r#type as GenericArrayType;
			return ResolvedArrayType::new(&crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_factory::ReflectionFactory::type_usage_for(&generic_array_type.getGenericComponentType(), type_solver)?);
		}
		if java::lang::instance_of::<WildcardType>(r#type) {
			let wildcard_type: WildcardType = r#type as WildcardType;
			if wildcard_type.getLowerBounds().length > 0 && wildcard_type.getUpperBounds().length > 0 {
				if wildcard_type.getUpperBounds().length == 1 && wildcard_type.getUpperBounds()[0].getTypeName().equals(crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_factory::JAVA_LANG_OBJECT) {// ok, it does not matter
				}
			}
			if wildcard_type.getLowerBounds().length > 0 {
				if wildcard_type.getLowerBounds().length > 1 {
					return Err(UnsupportedOperationException::new());
				}
				return ResolvedWildcard::super_bound(&crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_factory::ReflectionFactory::type_usage_for(wildcard_type.getLowerBounds()[0], type_solver)?);
			}
			if wildcard_type.getUpperBounds().length > 0 {
				if wildcard_type.getUpperBounds().length > 1 {
					return Err(UnsupportedOperationException::new());
				}
				if wildcard_type.getUpperBounds().length == 1 && wildcard_type.getUpperBounds()[0].getTypeName().equals(crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_factory::JAVA_LANG_OBJECT) {
					return javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::UNBOUNDED;
				}
				return ResolvedWildcard::extends_bound(&crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_factory::ReflectionFactory::type_usage_for(wildcard_type.getUpperBounds()[0], type_solver)?);
			}
			return javaparser_core::com::github::javaparser::resolution::types::resolved_wildcard::UNBOUNDED;
		}
		return Err(UnsupportedOperationException::new(r#type.getClass().getCanonicalName() + " " + r#type));
	}

	fn modifiers_to_access_level(modifiers: i32) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		if Modifier::isPublic(modifiers) {
			return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Public;
		}
		if Modifier::isProtected(modifiers) {
			return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Protected;
		}
		if Modifier::isPrivate(modifiers) {
			return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Private;
		}
		return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::None;
	}
}

static JAVA_LANG_OBJECT: java::lang::String = java::lang::class_of::<Object>().getCanonicalName();