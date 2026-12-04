// use com::google::common::base::Preconditions::checkNotNull;  // no such package in this run
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use java::io::File;
use java::io::IOException;
use java::nio::file::Path;
use java::util::ArrayList;
use java::util::List;
// use org::checkerframework::checker::nullness::qual::NonNull;  // no such package in this run

/// TypeSolverBuilder was created with the objective of simplifying
/// the process of creating new type solved. Instead of invoking the
/// constructor directly, the user can build it using the builder pattern.
/// <p/>
/// <b>Example 1:</b>
/// Solve JRE types:
/// <br>
/// <pre>
/// new TypeSolverBuilder()
/// .withCurrentJRE()
/// .build()
/// </pre>
/// <p/>
/// <b>Example 2:</b>
/// Solve JRE and types defined in foo.jar:
/// <br>
/// <pre>
/// new TypeSolverBuilder()
/// .withCurrentJRE()
/// .withJAR("foo.jar")
/// .build()
/// </pre>
/// @author 4everTheOne
pub struct TypeSolverBuilder {
	type_solvers: java::util::List = ArrayList::new(),
}

impl TypeSolverBuilder {
	/// Append a costum type solver to the build.
	/// @param typeSolver The type solver to be added.
	/// @return the current builder.
	pub fn with(&self, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		self.check_not_null(type_solver, "The typeSolver can't be null!");
		self.type_solvers.add(type_solver);
		return self;
	}

	// Builders for Reflection
	/// Allow the type solver to resolve types that are
	/// defined in the current Java Runtime Environment (JRE).
	/// <p/>
	/// Some examples of those types are:
	/// <ul>
	/// <li>java.lang.Object</li>
	/// <li>java.lang.String</li>
	/// <li>java.lang.Math</li>
	/// <li>...</li>
	/// </ul>
	/// @return the current builder.
	/// @see ReflectionTypeSolver
	pub fn with_current_j_r_e(&self) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let java_runtime: TypeSolver = ReflectionTypeSolver::new();
		return self.with(java_runtime);
	}

	/// Allow the type solver to resolve types that are
	/// defined in the current {@link ClassLoader}.
	/// <p/>
	/// Some examples of those types are:
	/// <ul>
	/// <li>java.lang.Object</li>
	/// <li>java.lang.String</li>
	/// <li>java.lang.Math</li>
	/// <li>com.github.javaparser.ast.Node</li>
	/// <li>com.github.javaparser.symbolsolver.resolution.typesolvers.TypeSolverBuilder</li>
	/// <li>...</li>
	/// </ul>
	/// @return the current builder.
	/// @see ReflectionTypeSolver
	pub fn with_current_classloader(&self) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let class_loader_type_solver: TypeSolver = ReflectionTypeSolver::new(false);
		return self.with(class_loader_type_solver);
	}

	// Builders for JARS
	/// Allow the type solver to resolve types that are
	/// defined in a JAR file.
	/// @param pathToJar The path to the jar file.
	/// @return the current builder.
	/// @throws IOException If an I/O exception occurs while reading the Jar.
	/// @see JarTypeSolver
	pub fn with_j_a_r(&self, path_to_jar: &java::nio::file::Path) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let jar_type_solver: TypeSolver = JarTypeSolver::new(path_to_jar);
		return self.with(jar_type_solver);
	}

	/// Allow the type solver to resolve types that are
	/// defined in a JAR file.
	/// @param pathToJar The jar file.
	/// @return the current builder.
	/// @throws IOException If an I/O exception occurs while reading the Jar.
	/// @see JarTypeSolver
	pub fn with_j_a_r(&self, path_to_jar: &java::io::File) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let jar_type_solver: TypeSolver = JarTypeSolver::new(path_to_jar);
		return self.with(jar_type_solver);
	}

	/// Allow the type solver to resolve types that are
	/// defined in a JAR file.
	/// @param pathToJar The path to the jar file.
	/// @return the current builder.
	/// @throws IOException If an I/O exception occurs while reading the Jar.
	/// @see JarTypeSolver
	pub fn with_j_a_r(&self, path_to_jar: &java::lang::String) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let jar_type_solver: TypeSolver = JarTypeSolver::new(path_to_jar);
		return self.with(jar_type_solver);
	}

	// Builders for AarTypeSolver
	/// Allow the type solver to resolve types that are
	/// defined in a AAR file.
	/// @param pathToAar The path to the AAR file.
	/// @return the current builder.
	/// @throws IOException If an I/O exception occurs while reading the AAR.
	/// @see AarTypeSolver
	pub fn with_a_a_r(&self, path_to_aar: &java::nio::file::Path) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let aar_type_solver: TypeSolver = AarTypeSolver::new(path_to_aar);
		return self.with(aar_type_solver);
	}

	/// Allow the type solver to resolve types that are
	/// defined in a AAR file.
	/// @param pathToAar The AAR file.
	/// @return the current builder.
	/// @throws IOException If an I/O exception occurs while reading the AAR.
	/// @see AarTypeSolver
	pub fn with_a_a_r(&self, path_to_aar: &java::io::File) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let aar_type_solver: TypeSolver = AarTypeSolver::new(path_to_aar);
		return self.with(aar_type_solver);
	}

	/// Allow the type solver to resolve types that are
	/// defined in a AAR file.
	/// @param pathToAar The path to the AAR file.
	/// @return the current builder.
	/// @throws IOException If an I/O exception occurs while reading the AAR.
	/// @see AarTypeSolver
	pub fn with_a_a_r(&self, path_to_aar: &java::lang::String) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let aar_type_solver: TypeSolver = AarTypeSolver::new(path_to_aar);
		return self.with(aar_type_solver);
	}

	// Builders for JavaParserTypeSolver
	/// Allow the type solver to resolve types using
	/// external source code.
	/// @param pathToSourceCode The path to the source code.
	/// @return the current builder.
	/// @see JavaParserTypeSolver
	pub fn with_source_code(&self, path_to_source_code: &java::nio::file::Path) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let aar_type_solver: TypeSolver = JavaParserTypeSolver::new(path_to_source_code);
		return self.with(aar_type_solver);
	}

	/// Allow the type solver to resolve types using
	/// external source code.
	/// @param pathToSourceCode The source code file.
	/// @return the current builder.
	/// @see JavaParserTypeSolver
	pub fn with_source_code(&self, path_to_source_code: &java::io::File) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let aar_type_solver: TypeSolver = JavaParserTypeSolver::new(path_to_source_code);
		return self.with(aar_type_solver);
	}

	/// Allow the type solver to resolve types using
	/// external source code.
	/// @param pathToSourceCode The path to the source code.
	/// @return the current builder.
	/// @see JavaParserTypeSolver
	pub fn with_source_code(&self, path_to_source_code: &java::lang::String) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let aar_type_solver: TypeSolver = JavaParserTypeSolver::new(path_to_source_code);
		return self.with(aar_type_solver);
	}

	// Builders for ClassLoaderTypeSolver
	/// Allow the type solver to resolve types using
	/// the provided {@link ClassLoader}.
	/// @param classLoader The class loader to be registered.
	/// @return the current builder.
	/// @see ClassLoaderTypeSolver
	pub fn with_class_loader(&self, class_loader: &java::lang::ClassLoader) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::type_solver_builder::TypeSolverBuilder {
		let class_loader_type_solver: TypeSolver = ClassLoaderTypeSolver::new(class_loader);
		return self.with(class_loader_type_solver);
	}

	// build
	/// Convert the current build into a valid {@link TypeSolver}.
	/// @return The type solver with the requested configuration.
	/// @throws IllegalStateException if no build configuration is provided.
	pub fn build(&self) -> javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver {
		let type_solvers_count: i32 = self.type_solvers.size();
		// Check if at least one solver is present
		if type_solvers_count == 0 {
			return Err(IllegalStateException::new("At least a type solver is expected."));
		}
		// Check if only one exists
		if type_solvers_count == 1 {
			return self.type_solvers.get(0);
		}
		// Combine all type solver
		return CombinedTypeSolver::new(self.type_solvers);
	}
}