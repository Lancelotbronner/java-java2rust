use crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

/// An element able to find TypeDeclaration from their name.
/// TypeSolvers are organized in hierarchies.
/// @author Federico Tomassetti
pub trait TypeSolver {
	/// Get the root of the hierarchy of type solver.
	fn get_root(&self) -> crate::com::github::javaparser::resolution::type_solver::TypeSolver {
		if self.get_parent() == null {
			return self;
		}
		return self.get_parent().get_root();
	}

	/// Parent of the this TypeSolver. This can return null.
	fn get_parent(&self) -> crate::com::github::javaparser::resolution::type_solver::TypeSolver;

	/// Set the parent of this TypeSolver.
	fn set_parent(&self, parent: &crate::com::github::javaparser::resolution::type_solver::TypeSolver);

	/// Try to solve the type with the given name. It always return a SymbolReference which can be solved
	/// or unsolved.
	fn try_to_solve_type(&self, name: &java::lang::String) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	/// Solve the given type. Either the type is found and returned or an UnsolvedSymbolException is thrown.
	fn solve_type(&self, name: &java::lang::String) -> crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		let r#ref: SymbolReference<ResolvedReferenceTypeDeclaration> = self.try_to_solve_type(name);
		if r#ref.is_solved() {
			return r#ref.get_corresponding_declaration();
		}
		return Err(UnsolvedSymbolException::new(name, &self.toString()));
	}

	fn try_to_solve_type_in_module(&self, qualified_module_name: &java::lang::String, simple_type_name: &java::lang::String) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	fn solve_type_in_module(&self, qualified_module_name: &java::lang::String, simple_type_name: &java::lang::String) -> crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		let r#ref: SymbolReference<ResolvedReferenceTypeDeclaration> = self.try_to_solve_type_in_module(qualified_module_name, simple_type_name);
		if r#ref.is_solved() {
			return r#ref.get_corresponding_declaration();
		}
		return Err(UnsolvedSymbolException::new(simple_type_name, "module=" + qualified_module_name + " in " + self));
	}

	/// @return A resolved reference to {@code java.lang.Object}
	fn get_solved_java_lang_object(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		return self.solve_type(self.JAVA_LANG_OBJECT)?;
	}

	/// @return A resolved reference to {@code java.lang.Record}
	fn get_solved_java_lang_record(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		return self.solve_type(self.JAVA_LANG_RECORD)?;
	}

	fn has_type(&self, name: &java::lang::String) -> bool {
		return self.try_to_solve_type(name).is_solved();
	}
}