use javaparser_core::com::github::javaparser::ast::node_list::NodeList;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_annotation_member_declaration::ResolvedAnnotationMemberDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::lang::annotation::Annotation;
use java::lang::reflect::Method;
use java::util::Arrays;
use java::util::HashMap;
use java::util::Map;
use java::util::function::Function;

/// @author Malte Skoruppa
pub struct ReflectionAnnotationMemberDeclaration {
	annotation_member: java::lang::reflect::Method,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl ReflectionAnnotationMemberDeclaration {
	// init {  // Rust has no static initializer
	// 	crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_annotation_member_declaration::valueAsExpressionConverters.put(java::lang::class_of::<Boolean>(), |value| BooleanLiteralExpr::new(value as Boolean));
	// 	crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_annotation_member_declaration::valueAsExpressionConverters.put(java::lang::class_of::<Character>(), |value| CharLiteralExpr::new(value as Character));
	// 	crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_annotation_member_declaration::valueAsExpressionConverters.put(java::lang::class_of::<Double>(), |value| DoubleLiteralExpr::new(value as Double));
	// 	crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_annotation_member_declaration::valueAsExpressionConverters.put(java::lang::class_of::<Integer>(), |value| IntegerLiteralExpr::new(value as Integer));
	// 	crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_annotation_member_declaration::valueAsExpressionConverters.put(java::lang::class_of::<Long>(), |value| LongLiteralExpr::new(value as Long));
	// 	crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_annotation_member_declaration::valueAsExpressionConverters.put(java::lang::class_of::<String>(), |value| StringLiteralExpr::new(value as String));
	// 	crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_annotation_member_declaration::valueAsExpressionConverters.put(java::lang::class_of::<Class>(), |value| {
	// 		/* final */ let r#type: ClassOrInterfaceType = ClassOrInterfaceType::new(null, &(value as Class).getSimpleName());
	// 		return ClassExpr::new(r#type);
	// 	});
	// }

	pub fn new(annotation_member: &java::lang::reflect::Method, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_annotation_member_declaration::ReflectionAnnotationMemberDeclaration {
		let mut self_ = ReflectionAnnotationMemberDeclaration {
			annotation_member: null,
			type_solver: null,
		};

		self_.annotationMember = annotation_member;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn get_default_value(&self) -> javaparser_core::com::github::javaparser::ast::expr::expression::Expression {
		let value: Object = self.annotation_member.getDefaultValue();
		if value == null {
			unimplemented!();
		}
		if value.getClass().isArray() {
			let values: [Object; _] = value as [Object; _];
			/* final */ let expressions: NodeList<Expression> = Arrays::stream(values).map(self::transformDefaultValue).collect(&NodeList::to_node_list());
			return ArrayInitializerExpr::new(expressions);
		}
		return self.transform_default_value(value)?;
	}

	fn transform_default_value(&self, value: &java::lang::Object) -> javaparser_core::com::github::javaparser::ast::expr::expression::Expression {
		if java::lang::instance_of::<Enum>(value) {
			/* final */ let declaring_class: Class = (value as Enum).getDeclaringClass();
			/* final */ let name: String = (value as Enum).name();
			return FieldAccessExpr::new(NameExpr::new(&declaring_class.getSimpleName()), name);
		} else if java::lang::instance_of::<Annotation>(value) {
			/* final */ let annotation_type: Class = (value as Annotation).annotationType();
			/* final */ let declared_methods: [Method; _] = annotation_type.getDeclaredMethods();
			/* final */ let pairs: NodeList<MemberValuePair> = Arrays::stream(declared_methods).map(|m| {
				/* final */ let nested_member_declaration: ReflectionAnnotationMemberDeclaration = ReflectionAnnotationMemberDeclaration::new(m, self.type_solver);
				return MemberValuePair::new(&m.getName(), &nested_member_declaration.get_default_value()?);
			}).collect(&NodeList::to_node_list());
			return NormalAnnotationExpr::new(Name::new(&annotation_type.getSimpleName()), pairs);
		}
		let r#fn: Function = crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_annotation_member_declaration::valueAsExpressionConverters.get(&value.getClass());
		if r#fn == null {
			return Err(UnsupportedOperationException::new(&String::format("Obtaining the default value of the annotation member %s (of type %s) is not supported yet.", &self.annotation_member.getName(), &value.getClass().getSimpleName())));
		}
		return r#fn.apply(value);
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let return_type: Class = self.annotation_member.getReturnType();
		if return_type.isPrimitive() {
			return ResolvedPrimitiveType::by_name(&return_type.getName())?;
		}
		let rrtd: SymbolReference<ResolvedReferenceTypeDeclaration> = self.type_solver.try_to_solve_type(&return_type.getName());
		if rrtd.is_solved() {
			return ReferenceTypeImpl::new(&rrtd.get_corresponding_declaration());
		}
		return Err(UnsupportedOperationException::new(&String::format("Obtaining the type of the annotation member %s is not supported yet.", &self.annotation_member.getName())));
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.annotation_member.getName();
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_annotation_member_declaration::ResolvedAnnotationMemberDeclaration for ReflectionAnnotationMemberDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for ReflectionAnnotationMemberDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionAnnotationMemberDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionAnnotationMemberDeclaration {}

static valueAsExpressionConverters: java::util::Map = HashMap::new();