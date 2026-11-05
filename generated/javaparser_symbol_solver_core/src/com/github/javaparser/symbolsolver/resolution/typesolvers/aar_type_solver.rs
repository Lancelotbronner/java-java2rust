use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use java::io::File;
use java::io::IOException;
use java::nio::file::Path;
use java::util::jar::JarFile;
use java::util::zip::ZipEntry;

/// Will let the symbol solver look inside an Android aar file while solving types.
/// (It will look inside the contained classes.jar)
/// @author Federico Tomassetti
pub struct AarTypeSolver {
	delegate: crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver,
}

impl AarTypeSolver {
	pub fn new(aar_file: &java::lang::String) /* thrown(java.io.IOException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::aar_type_solver::AarTypeSolver {
		let mut self_ = AarTypeSolver::new(File::new(aar_file));
		self_
	}

	pub fn new(aar_file: &java::nio::file::Path) /* thrown(java.io.IOException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::aar_type_solver::AarTypeSolver {
		let mut self_ = AarTypeSolver::new(&aar_file.toFile());
		self_
	}

	pub fn new(aar_file: &java::io::File) /* thrown(java.lang.IllegalArgumentException | java.io.IOException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::aar_type_solver::AarTypeSolver {
		let mut self_ = AarTypeSolver {
			delegate: null,
		};

		let jar_file: JarFile = JarFile::new(aar_file);
		let classes_jar_entry: ZipEntry = jar_file.getEntry("classes.jar");
		if classes_jar_entry == null {
			return Err(IllegalArgumentException::new(&String::format("The given file (%s) is malformed: entry classes.jar was not found", &aar_file.getAbsolutePath())));
		}
		self_.delegate = JarTypeSolver::new(&jar_file.getInputStream(classes_jar_entry));
		self_
	}

	pub fn get_parent(&self) -> javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver {
		return self.delegate.get_parent();
	}

	pub fn set_parent(&mut self, parent: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalStateException) */ {
		if parent == self {
			return Err(IllegalStateException::new("The parent of this TypeSolver cannot be itself."));
		}
		self.delegate.set_parent(parent)?;
	}

	pub fn try_to_solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.delegate.try_to_solve_type(name)?;
	}

	pub fn try_to_solve_type_in_module(&self, qualified_module_name: &java::lang::String, simple_type_name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.delegate.try_to_solve_type_in_module(qualified_module_name, simple_type_name);
	}
}

impl crate::com::github::javaparser::resolution::type_solver::TypeSolver for AarTypeSolver {}