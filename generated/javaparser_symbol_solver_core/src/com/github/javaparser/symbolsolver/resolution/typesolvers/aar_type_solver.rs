use crate::com::github::javaparser::symbolsolver::resolution::typesolvers::*;
use java::lang::*;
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
	delegate: JarTypeSolver,
}

impl AarTypeSolver {
	pub fn new(aar_file: &String) /* thrown(java.io.IOException) */ -> AarTypeSolver {
		AarTypeSolver::new(File::new(aar_file))
	}

	pub fn new(aar_file: &Path) /* thrown(java.io.IOException) */ -> AarTypeSolver {
		AarTypeSolver::new(&aar_file.toFile())
	}

	pub fn new(aar_file: &File) /* thrown(java.io.IOException | java.lang.IllegalArgumentException) */ -> AarTypeSolver {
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

	pub fn get_parent(&self) -> TypeSolver {
		return self.delegate.get_parent();
	}

	pub fn set_parent(&mut self, parent: &TypeSolver) /* thrown(java.lang.IllegalStateException) */ {
		if parent == self {
			return Err(IllegalStateException::new("The parent of this TypeSolver cannot be itself."));
		}
		self.delegate.set_parent(parent)?;
	}

	pub fn try_to_solve_type(&self, name: &String) -> SymbolReference {
		return self.delegate.try_to_solve_type(name)?;
	}

	pub fn try_to_solve_type_in_module(&self, qualified_module_name: &String, simple_type_name: &String) -> SymbolReference {
		return self.delegate.try_to_solve_type_in_module(qualified_module_name, simple_type_name);
	}
}

impl TypeSolver for AarTypeSolver {}