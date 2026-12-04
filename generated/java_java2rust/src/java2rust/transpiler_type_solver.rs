use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use java::util::HashMap;

pub struct TranspilerTypeSolver {
	transpiler: crate::java2rust::java_transpiler::JavaTranspiler,
	types: java::util::HashMap = HashMap::new(),
	parent: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl TranspilerTypeSolver {
	pub fn new(transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> crate::java2rust::transpiler_type_solver::TranspilerTypeSolver {
		let mut self_ = TranspilerTypeSolver {
			transpiler: null,
			parent: null,
			..
		};

		self_.transpiler = transpiler;
		self_
	}

	pub fn get_parent(&self) -> javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver {
		return self.parent;
	}

	pub fn set_parent(&mut self, parent: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) {
		self.parent = parent;
	}

	pub fn try_to_solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let result: SymbolReference<ResolvedReferenceTypeDeclaration> = self.types.get(name);
		if result == null {
			return crate::java2rust::transpiler_type_solver::UNSOLVED;
		}
		return result;
	}

	pub fn try_to_solve_type_in_module(&self, qualified_module_name: &java::lang::String, simple_type_name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let id: String = "%s.%s".formatted(qualified_module_name, simple_type_name);
		return self.try_to_solve_type(id);
	}

	pub fn reload(&self) {
		self.types.clear();
		for r#crate in self.transpiler.crates {
			for unit in r#crate.units {
				if unit.java.get_result().isEmpty() {
					continue;
				}
				let compiled: CompilationUnit = unit.java.get_result().get();
				self.visit(compiled);
			}
		}
	}

	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) {
		if java::lang::instance_of::<TypeDeclaration<?>>(node) {
			let resolved: ResolvedReferenceTypeDeclaration = td.resolve();
			self.types.put(&resolved.get_id(), &SymbolReference::solved(resolved));
		}
		node.get_child_nodes().forEach(self::visit);
	}
}

impl crate::com::github::javaparser::resolution::type_solver::TypeSolver for TranspilerTypeSolver {}

static UNSOLVED: javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference = SymbolReference::unsolved();