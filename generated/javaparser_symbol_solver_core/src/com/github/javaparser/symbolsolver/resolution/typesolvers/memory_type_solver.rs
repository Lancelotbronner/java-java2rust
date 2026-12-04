use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use java::util::HashMap;
use java::util::Map;
use java::util::Objects;

/// A TypeSolver which only consider the TypeDeclarations provided to it.
/// @author Federico Tomassetti
pub struct MemoryTypeSolver {
	parent: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	declaration_map: java::util::Map = HashMap::new(),
}

impl MemoryTypeSolver {
	pub fn to_string(&self) -> java::lang::String {
		return "MemoryTypeSolver{" + "parent=" + self.parent + ", declarationMap=" + self.declaration_map + '}';
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if !(java::lang::instance_of::<MemoryTypeSolver>(o)) {
			return false;
		}
		let that: MemoryTypeSolver = o as MemoryTypeSolver;
		if if self.parent != null { !self.parent.equals(that.parent) } else { that.parent != null } {
			return false;
		}
		return !(if self.declaration_map != null { !self.declaration_map.equals(that.declarationMap) } else { that.declarationMap != null });
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = if self.parent != null { self.parent.hashCode() } else { 0 };
		result = 31 * result + (if self.declaration_map != null { self.declaration_map.hashCode() } else { 0 });
		return result;
	}

	pub fn get_parent(&self) -> javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver {
		return self.parent;
	}

	pub fn set_parent(&mut self, parent: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalStateException) */ {
		Objects::requireNonNull(parent);
		if self.parent != null {
			return Err(IllegalStateException::new("This TypeSolver already has a parent."));
		}
		if parent == self {
			return Err(IllegalStateException::new("The parent of this TypeSolver cannot be itself."));
		}
		self.parent = parent;
	}

	pub fn add_declaration(&self, name: &java::lang::String, type_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) {
		self.declarationMap.put(name, type_declaration);
	}

	pub fn try_to_solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if self.declaration_map.containsKey(name) {
			return SymbolReference::solved(&self.declaration_map.get(name));
		}
		return SymbolReference::unsolved();
	}

	pub fn try_to_solve_type_in_module(&self, qualified_module_name: &java::lang::String, simple_type_name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return Err(UnsupportedOperationException::new("Resolving types in modules not yet supported by MemoryTypeSolver"));
	}
}

impl crate::com::github::javaparser::resolution::type_solver::TypeSolver for MemoryTypeSolver {}