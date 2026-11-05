use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_annotation_member_declaration::ResolvedAnnotationMemberDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::HashMap;
use java::util::Map;
use java::util::function::Function;
// use javassist::CtMethod;  // no such package in this run
// use javassist::bytecode::AnnotationDefaultAttribute;  // no such package in this run
// use javassist::bytecode::BadBytecode;  // no such package in this run
// use javassist::bytecode::SignatureAttribute;  // no such package in this run
// use javassist::bytecode::annotation;  // no such package in this run

/// @author Malte Skoruppa
pub struct JavassistAnnotationMemberDeclaration {
	annotation_member: /* Java */ CtMethod,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl JavassistAnnotationMemberDeclaration {
	// init {  // Rust has no static initializer
	// 	crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_annotation_member_declaration::memberValueAsExressionConverter.put(java::lang::class_of::<BooleanMemberValue>(), |member_value| BooleanLiteralExpr::new(&java::lang::class_of::<BooleanMemberValue>().cast(member_value).get_value()));
	// 	crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_annotation_member_declaration::memberValueAsExressionConverter.put(java::lang::class_of::<CharMemberValue>(), |member_value| CharLiteralExpr::new(&java::lang::class_of::<CharMemberValue>().cast(member_value).get_value()));
	// 	crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_annotation_member_declaration::memberValueAsExressionConverter.put(java::lang::class_of::<DoubleMemberValue>(), |member_value| DoubleLiteralExpr::new(&java::lang::class_of::<DoubleMemberValue>().cast(member_value).get_value()));
	// 	crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_annotation_member_declaration::memberValueAsExressionConverter.put(java::lang::class_of::<IntegerMemberValue>(), |member_value| IntegerLiteralExpr::new(&java::lang::class_of::<IntegerMemberValue>().cast(member_value).get_value()));
	// 	crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_annotation_member_declaration::memberValueAsExressionConverter.put(java::lang::class_of::<LongMemberValue>(), |member_value| LongLiteralExpr::new(&java::lang::class_of::<LongMemberValue>().cast(member_value).get_value()));
	// 	crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_annotation_member_declaration::memberValueAsExressionConverter.put(java::lang::class_of::<StringMemberValue>(), |member_value| StringLiteralExpr::new(&java::lang::class_of::<StringMemberValue>().cast(member_value).get_value()));
	// }

	pub fn get_default_value(&self) -> javaparser_core::com::github::javaparser::ast::expr::expression::Expression {
		let default_attribute: AnnotationDefaultAttribute = self.annotation_member.get_method_info().get_attribute(AnnotationDefaultAttribute.tag) as AnnotationDefaultAttribute;
		if default_attribute == null {
			unimplemented!();
		}
		let member_value: MemberValue = default_attribute.get_default_value();
		let r#fn: Function<MemberValue, ? extends Expression> = crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_annotation_member_declaration::memberValueAsExressionConverter.get(&member_value.get_class());
		if r#fn == null {
			return Err(UnsupportedOperationException::new(&String::format("Obtaining the type of the annotation member %s is not supported yet.", &self.annotation_member.get_name())));
		}
		return r#fn.apply(member_value);
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let r0 = 'try0: {
			let descriptor: String = self.annotation_member.get_method_info().get_descriptor();
			let signature: SignatureAttribute.MethodSignature = SignatureAttribute.to_method_signature(descriptor);
			let return_type: SymbolReference<ResolvedReferenceTypeDeclaration> = self.type_solver.try_to_solve_type(&signature.get_return_type().jvm_type_name());
			if return_type.is_solved() {
				return ReferenceTypeImpl::new(&return_type.get_corresponding_declaration());
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<BadBytecode>(e) => {
				// We don't expect this to happen, but we handle it anyway.
				break 'try0 Err(IllegalStateException::new("An invalid descriptor was received from JavaAssist.", e));
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return Err(UnsupportedOperationException::new(&String::format("Obtaining the type of the annotation member %s is not supported yet.", &self.annotation_member.get_long_name())));
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.annotation_member.get_name();
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_annotation_member_declaration::ResolvedAnnotationMemberDeclaration for JavassistAnnotationMemberDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for JavassistAnnotationMemberDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavassistAnnotationMemberDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavassistAnnotationMemberDeclaration {}

static memberValueAsExressionConverter: /* Java */ Map<Class<? extends MemberValue>, Function<MemberValue, ? extends Expression>> = HashMap::new();