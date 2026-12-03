use crate::com::github::javaparser::symbolsolver::utils::javassist_module_helper::JavassistModuleHelper::MODULE_INFO_CLASS_NAME;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_factory::JavassistFactory;
use crate::com::github::javaparser::symbolsolver::utils::javassist_module_helper::JavassistModuleHelper;
use javaparser_core::com::github::javaparser::utils::pair::Pair;
use java::io;
use java::nio::file::Files;
use java::nio::file::Path;
use java::nio::file::Paths;
use java::util;
use java::util::jar::JarEntry;
use java::util::jar::JarFile;
use java::util::stream::Stream;
// use javassist::ClassPool;  // no such package in this run
// use javassist::CtClass;  // no such package in this run
// use javassist::NotFoundException;  // no such package in this run

/// Will let the symbol solver look inside a jar file while solving types.
/// @author Federico Tomassetti
pub struct JarTypeSolver {
	class_pool: /* Java */ ClassPool,
	known_classes: java::util::Map,
	module_to_exported_packages: java::util::Optional,
	parent: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl JarTypeSolver {
	const CLASS_EXTENSION: java::lang::String = ".class";

	/// @deprecated Use of this static method (previously following singleton pattern) is strongly discouraged
	/// and will be removed in a future version. For now, it has been modified to return a new instance to
	/// prevent the IllegalStateException being thrown (as reported in #2547), allowing it to be called multiple times.
	pub fn get_jar_type_solver(path_to_jar: &java::lang::String) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver {
		return JarTypeSolver::new(path_to_jar);
	}

	/// Convert the entry path into a qualified name.
	/// The entries in Jar files follows the format {@code com/github/javaparser/ASTParser$JJCalls.class}
	/// while in the type solver we need to work with {@code com.github.javaparser.ASTParser.JJCalls}.
	/// @param entryPath The entryPath to be converted.
	/// @return The qualified name for the entryPath.
	fn convert_entry_path_to_class_name(entry_path: &java::lang::String) -> java::lang::String {
		if !entry_path.endsWith(crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::CLASS_EXTENSION) {
			return Err(IllegalArgumentException::new(&String::format("The entry path should end with %s", crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::CLASS_EXTENSION)));
		}
		let mut class_name: String = entry_path.substring(0, entry_path.length() - crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::CLASS_EXTENSION.length());
		class_name = class_name.replace('/', '.');
		class_name = class_name.replace('$', '.');
		return class_name;
	}

	/// Convert the entry path into a qualified name to be used in {@link ClassPool}.
	/// The entries in Jar files follows the format {@code com/github/javaparser/ASTParser$JJCalls.class}
	/// while in the class pool we need to work with {@code com.github.javaparser.ASTParser$JJCalls}.
	/// @param entryPath The entryPath to be converted.
	/// @return The qualified name to be used in the class pool.
	fn convert_entry_path_to_class_pool_name(entry_path: &java::lang::String) -> java::lang::String {
		if !entry_path.endsWith(crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::CLASS_EXTENSION) {
			return Err(IllegalArgumentException::new(&String::format("The entry path should end with %s", crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::CLASS_EXTENSION)));
		}
		let class_name: String = entry_path.substring(0, entry_path.length() - crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::CLASS_EXTENSION.length());
		return class_name.replace('/', '.');
	}

	pub fn new(path_to_jar_or_class_file_hierarchy: &java::nio::file::Path) /* thrown(java.io.IOException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver {
		let mut self_ = JarTypeSolver::new(&path_to_jar_or_class_file_hierarchy.toFile());
		self_
	}

	pub fn new(path_to_jar_or_class_file_hierarchy: &java::io::File) /* thrown(java.io.IOException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver {
		let mut self_ = JarTypeSolver::new(&path_to_jar_or_class_file_hierarchy.getAbsolutePath());
		self_
	}

	pub fn new(path_to_jar_or_class_file_hierarchy: &java::lang::String) /* thrown(java.io.FileNotFoundException | java.io.IOException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver {
		let mut self_ = JarTypeSolver {
			class_pool: null,
			known_classes: null,
			module_to_exported_packages: null,
			parent: null,
		};

		self_.add_path_to_jar(path_to_jar_or_class_file_hierarchy)?;
		self_
	}

	pub fn new(jar_input_stream: &java::io::InputStream) /* thrown(java.io.FileNotFoundException | java.io.IOException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver {
		let mut self_ = JarTypeSolver {
			class_pool: null,
			known_classes: null,
			module_to_exported_packages: null,
			parent: null,
		};

		self_.add_path_to_jar(&self_.dump_to_temp_file(jar_input_stream).getAbsolutePath())?;
		self_
	}

	/// Utility function to dump the input stream into a temporary file.
	/// This file will be deleted when the virtual machine terminates.
	/// @param inputStream The input to be dumped.
	/// @return The created file with the dumped information.
	/// @throws IOException If an I/O exception occurs while creating the temporary file.
	fn dump_to_temp_file(&self, input_stream: &java::io::InputStream) -> java::io::File {
		let temp_file: File = File::createTempFile("jar_file_from_input_stream", ".jar");
		temp_file.deleteOnExit();
		let buffer: [i8; 8 * 1024] = [0; 8 * 1024];
		let r0 = 'try0: {
			{ let output: OutputStream = FileOutputStream::new(temp_file); let mut bytes_read: i32;
			while (bytes_read = input_stream.read(buffer)) != -1 {
				output.write(buffer, 0, bytes_read);
			} }
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => (),
		}
		input_stream.close();

		return temp_file;
	}

	/// Utility method to register a new class path.
	/// @param pathToJarOrClassFileHierarchy The path pointing to the jar file or class file hierarchy.
	/// @throws IOException If an I/O error occurs while reading the JarFile or class file hierarchy.
	fn add_path_to_jar(&mut self, path_to_jar_or_class_file_hierarchy: &java::lang::String) /* thrown(java.io.FileNotFoundException | java.io.IOException) */ {
		let r0 = 'try0: {
			self.class_pool.append_class_path(path_to_jar_or_class_file_hierarchy);
			self.register_known_classes_for(path_to_jar_or_class_file_hierarchy);
			self.register_module_info();
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<NotFoundException>(e) => {
				// If JavaAssist throws a NotFoundException we should notify the user
				// with a FileNotFoundException.
				let jar_not_found: FileNotFoundException = FileNotFoundException::new(&e.get_message());
				jar_not_found.init_cause(e);
				break 'try0 Err(jar_not_found);
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	fn register_module_info(&mut self) {
		if self.known_classes.containsKey(crate::com::github::javaparser::symbolsolver::utils::javassist_module_helper::JavassistModuleHelper::MODULE_INFO_CLASS_NAME) {
			let module_info: CtClass = self.get_class_from_pool(crate::com::github::javaparser::symbolsolver::utils::javassist_module_helper::JavassistModuleHelper::MODULE_INFO_CLASS_NAME)?;
			self.module_to_exported_packages = JavassistModuleHelper::get_module_with_exported_packages(module_info);
		}
	}

	/// Register the list of known classes.
	/// When we create a new {@link JarTypeSolver} we should store the list of
	/// solvable types.
	/// @param pathToJarOrClassFileHierarchy The path to the jar file or .class file hierarchy.
	/// @throws IOException If an I/O error occurs while reading the JarFile or .class file hierarchy.
	fn register_known_classes_for(&self, path_to_jar_or_class_file_hierarchy: &java::lang::String) /* thrown(java.io.IOException | java.lang.IllegalArgumentException) */ {
		let jar_or_class_file_hierarchy: Path = Paths::get(path_to_jar_or_class_file_hierarchy);
		if Files::isDirectory(jar_or_class_file_hierarchy) {
			let r0 = 'try0: {
				{ let classFiles: Stream = Files::walk(jar_or_class_file_hierarchy); class_files.filter(|path| Files::isRegularFile(path) && path.getFileName().toString().endsWith(crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::CLASS_EXTENSION)).forEach(|path_to_class_file| {
					// We can't just use path.toString here, since path seperators are OS-dependent.
					let package_prefix: String = crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::convert_path_to_package_prefix(jar_or_class_file_hierarchy, path_to_class_file);
					let class_file_name: String = path_to_class_file.getFileName().toString();
					let class_name_with_dollars: String = class_file_name.substring(0, class_file_name.length() - crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::CLASS_EXTENSION.length());
					let class_pool_name: String = package_prefix + class_name_with_dollars;
					let qualified_name: String = package_prefix + class_name_with_dollars.replace('$', '.');
					// different String instances. Let's reuse the same.
					if qualified_name.equals(class_pool_name) {
						self.known_classes.put(qualified_name, qualified_name);
					} else {
						self.known_classes.put(qualified_name, class_pool_name);
					}
				}); }
				break 'try0 Ok(());
			};
			match r0 {
				Err(_) => (),
				Ok(_) => (),
			}
		} else if Files::isRegularFile(jar_or_class_file_hierarchy) {
			let r1 = 'try1: {
				{ let jarFile: JarFile = JarFile::new(path_to_jar_or_class_file_hierarchy); let jar_entries: Enumeration = jar_file.entries();
				while jar_entries.hasMoreElements() {
					let entry: JarEntry = jar_entries.nextElement();
					// Check if the entry is a .class file
					if !entry.isDirectory() && entry.getName().endsWith(crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::CLASS_EXTENSION) {
						let qualified_name: String = match crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::convert_entry_path_to_class_name(&entry.getName()) {
							Err(e) => break 'try1 Err(e),
							Ok(s) => s,
						};
						let class_pool_name: String = match crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver::convert_entry_path_to_class_pool_name(&entry.getName()) {
							Err(e) => break 'try1 Err(e),
							Ok(s) => s,
						};
						// different String instances. Let's reuse the same.
						if qualified_name.equals(class_pool_name) {
							self.known_classes.put(qualified_name, qualified_name);
						} else {
							self.known_classes.put(qualified_name, class_pool_name);
						}
					}
				} }
				break 'try1 Ok(());
			};
			match r1 {
				Err(_) => (),
				Ok(_) => (),
			}
		}
	}

	/// Given a path to a class file inside a class file hierarchy, extract the package name from the path.
	/// @param pathToClassFileHierarchy the root of the class file hierarchy
	/// @param pathToClassFile the path to the class file, inside the hierarchy
	/// @return the package name of the class file
	fn convert_path_to_package_prefix(path_to_class_file_hierarchy: &java::nio::file::Path, path_to_class_file: &java::nio::file::Path) -> java::lang::String {
		let package_path: Path = path_to_class_file_hierarchy.relativize(path_to_class_file).getParent();
		let package_prefix_builder: StringBuilder = StringBuilder::new();
		if package_path != null {
			for component in package_path {
				package_prefix_builder.append(&component.toString()).append('.');
			}
		}
		return package_prefix_builder.toString();
	}

	/// Get the set of classes that can be resolved in the current type solver.
	/// @return The set of known classes.
	pub fn get_known_classes(&self) -> java::util::Set {
		return self.known_classes.keySet();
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

	pub fn try_to_solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let stored_key: String = self.known_classes.get(name);
		// If the name is not registered in the list we can safely say is not solvable here
		if stored_key == null {
			return SymbolReference::unsolved();
		}
		let r0 = 'try0: {
			return SymbolReference::solved(&JavassistFactory::to_type_declaration(&self.class_pool.get(stored_key), &self.get_root()));
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<NotFoundException>(e) => {
				// But if for some reason this happen, the user is notified.
				break 'try0 Err(IllegalStateException::new(&String::format("Unable to get class with name %s from class pool." + "This was not suppose to happen, please report at https://github.com/javaparser/javaparser/issues", stored_key)));
			},
			Err(_) => (),
			Ok(_) => {
				return SymbolReference::solved(&JavassistFactory::to_type_declaration(&self.class_pool.get(stored_key), &self.get_root()));
			}
		}
	}

	pub fn solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		let r#ref: SymbolReference<ResolvedReferenceTypeDeclaration> = self.try_to_solve_type(name)?;
		if r#ref.is_solved() {
			return r#ref.get_corresponding_declaration();
		}
		return Err(UnsolvedSymbolException::new(name));
	}

	fn get_class_from_pool(&self, class_name: &java::lang::String) -> /* Java */ CtClass {
		let r0 = 'try0: {
			return self.class_pool.get(class_name);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<NotFoundException>(e) => {
				// But if for some reason this happen, the user is notified.
				break 'try0 Err(IllegalStateException::new(&String::format("Unable to get class with name %s from class pool." + "This was not suppose to happen, please report at https://github.com/javaparser/javaparser/issues", "module-info")));
			},
			Err(_) => (),
			Ok(_) => {
				return self.class_pool.get(class_name);
			}
		}
	}

	/// https://docs.oracle.com/javase/specs/jvms/se25/html/jvms-4.html#jvms-4.7.25
	/// @param qualifiedModuleName
	/// @param simpleTypeName
	/// @return
	pub fn try_to_solve_type_in_module(&self, qualified_module_name: &java::lang::String, simple_type_name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if self.module_to_exported_packages.isPresent() {
			let module_name: String = self.module_to_exported_packages.get().a;
			let exported_packages: List = self.module_to_exported_packages.get().b;
			if module_name.equals(qualified_module_name) {
				for package_name in exported_packages {
					let maybe_solved: SymbolReference<ResolvedReferenceTypeDeclaration> = self.try_to_solve_type(package_name + "." + simple_type_name)?;
					if maybe_solved.is_solved() {
						return maybe_solved;
					}
				}
			}
		}
		return SymbolReference::unsolved();
	}
}

impl crate::com::github::javaparser::resolution::type_solver::TypeSolver for JarTypeSolver {}