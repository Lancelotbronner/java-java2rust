use javaparser_core::com::github::javaparser::ParserConfiguration;
use javaparser_core::com::github::javaparser::StaticJavaParser;
use javaparser_core::com::github::javaparser::ast::Node;
use javaparser_core::com::github::javaparser::ast::body::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::Expression;
use javaparser_core::com::github::javaparser::ast::expr::Name;
use javaparser_core::com::github::javaparser::ast::stmt::Statement;
use javaparser_core::com::github::javaparser::ast::type::Type;
use javaparser_core::com::github::javaparser::quality::NotNull;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedInterfaceDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedWildcard;
use javaparser_core::com::github::javaparser::symbolsolver::JavaSymbolSolver;
use javaparser_core::com::github::javaparser::symbolsolver::resolution::typesolvers::CombinedTypeSolver;
use javaparser_core::com::github::javaparser::symbolsolver::resolution::typesolvers::JarTypeSolver;
use javaparser_core::com::github::javaparser::symbolsolver::resolution::typesolvers::ReflectionTypeSolver;
use javaparser_core::com::github::javaparser::utils::SourceZip;
use crate::javaparser::SourceZipTypeSolver;
use commons_lang3::org::apache::commons::io::FilenameUtils;
use commons_lang3::org::jspecify::annotations::NonNull;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::io::File;
use java::io::IOException;
use java::nio::file::Files;
use java::nio::file::Path;
use java::nio::file::Paths;
use java::util;
use java::util::function::Supplier;
use java::util::function::UnaryOperator;

pub struct JavaTranspiler {
	crates: Vec<java2rust::rust_jar::RustJar>,
	solver: /* Unsolved symbol : JavaSymbolSolver */ JavaSymbolSolver,
	external_type_solver: java2rust::transpiler_type_solver::TranspilerTypeSolver,
	solvers: /* Unsolved symbol : CombinedTypeSolver */ CombinedTypeSolver,
	directories: HashSet</* Java */ java::io::File /**/>,
	names: /* Java */ java::util::HashMap /**/,
	items: HashMap<String, java2rust::rust_item::RustItem>,
	errors: HashSet<String>,
	methods: HashMap<String, java2rust::rust_method::RustMethod>,
	anon_classes: HashMap<com::github::javaparser::ast::node::Node, String>,
}

impl JavaTranspiler {
	static JDK_TYPES: HashMap<String, String> = Map::ofEntries(&Map::entry("java.lang.String", "String"), &Map::entry("java.lang.Integer", "i32"), &Map::entry("java.lang.Long", "i64"), &Map::entry("java.lang.Double", "f64"), &Map::entry("java.lang.Float", "f32"), &Map::entry("java.lang.Boolean", "bool"), &Map::entry("java.lang.Byte", "i8"), &Map::entry("java.lang.Short", "i16"), &Map::entry("java.lang.Character", "u16"), &Map::entry("java.lang.Object", "()"), &Map::entry("java.util.List", "Vec"), &Map::entry("java.util.Map", "HashMap"), &Map::entry("java.util.Set", "HashSet"));

	pub fn new() -> java2rust::java_transpiler::JavaTranspiler {
		self::solver = JavaSymbolSolver::new(self.solvers);
		self.solvers.set_exception_handler(CombinedTypeSolver.ExceptionHandlers.IGNORE_ALL);
		self.solvers.add(ReflectionTypeSolver::new());
		self.external_type_solver = TranspilerTypeSolver::new(self);
		self.solvers.add(self.external_type_solver);
	}

	pub fn locate(&self, name: &mut com::github::javaparser::ast::expr::name::Name) -> java2rust::rust_package::RustPackage {
		while true {
			for crate_ in self.crates {
				let path: String = name.as_string();
				let pkg: RustPackage = crate_.lib.locate(path);
				if pkg != null {
					return pkg;
				}
			}
			let qualifier: Optional<Name> = name.get_qualifier();
			if qualifier.isEmpty() {
				unimplemented!();
			}
			name = qualifier.get();
		}
	}

	pub fn add_maven_dependency(&self, maven: String) /* thrown(java.lang.Exception) */ {
		let components: [String; _] = maven.split(":", 4);
		if components.length != 3 {
			return Err(Exception::new(format!("Invalid maven dependency string '{maven}'")));
		}
		let path: [String; _] = components[0].split("\\.");
		let resolved: Path = Paths::get(&System::getProperty("user.home"), ".m2").resolve("repository", path).resolve(components[1], components[2]);
		let sources: Path = resolved.resolve(format!("{a0 = components[1]}-{a1 = components[2]}-sources.jar")).toRealPath();
		if Files::exists(sources) {
			self.add_source_zip(maven, components[1], sources);
			return;
		}
		System::out.println("\tCould not locate sources jar");
		let jar: Path = resolved.resolve(format!("{a0 = components[1]}-{a1 = components[2]}.jar")).toRealPath();
		if !Files::exists(jar) {
			return Err(Exception::new(&"Could not locate '%s' at '%s'".formatted(maven, jar)));
		}
		System::out.println("\tRegistered jar");
		self.solvers.add(JarTypeSolver::new(jar));
	}

	pub fn add_source_zip(&self, id: String, name: String, path: &/* Java */ java::nio::file::Path /**/) /* thrown(java.io.IOException) */ {
		let zip: SourceZip = SourceZip::new(path, &StaticJavaParser::get_parser_configuration());
		let solver: SourceZipTypeSolver = SourceZipTypeSolver::new(zip);
		self.solvers.add(solver);
		System::out.println("\tParsing sources jar...");
		solver.parse_if_necessary()?;
		for file in solver.paths {
			System::out.printf("\t%s\n", file);
		}
		System::out.printf("\tParsed %s source files%n", &solver.paths.size());
		System::out.printf("\tRegistered %s types%n", &solver.types.size());
		let jar: RustJar = RustJar::sources(id, name, zip);
		self.add_jar(jar);
	}

	pub fn add_jar(&self, jar: &java2rust::rust_jar::RustJar) {
		//TODO: ensure preliminary visits are made?
		self.crates.add(jar);
	}

	pub fn add_source_directory(&self, input: &/* Java */ java::io::File /**/) {
		let src: File = input.toPath().resolve("src").toFile();
		let jar: RustJar = RustJar::new(&input.getAbsolutePath(), &FilenameUtils.remove_extension(&input.getName()), &src.toPath());
		self.add_jar(jar);
		if self.directories.contains(src) {
			return;
		}
		if !self.add_item(src, src, jar, jar.lib) {
			return;
		}
		System::out.printf("\tParsed %s source files%n", &jar.units.size());
	}

	pub fn add_source_code(&self, filename: String, code: String) {
		if self.crates.isEmpty() {
			self.crates.add(RustJar::new("test", "test", &Path::of("test")));
		}
		let jar: RustJar = self.crates.getFirst();
		jar.add_source_code(&Path::of(filename), jar.lib, code);
	}

	pub fn add_script(&self, filename: String, code: String) {
		if self.crates.isEmpty() {
			self.crates.add(RustJar::new("test", "test", &Path::of("test")));
		}
		let jar: RustJar = self.crates.getFirst();
		jar.add_source_code(&Path::of(filename), jar.lib, code);
	}

	pub fn register(&self, method: &java2rust::rust_method::RustMethod) {
		self.methods.put(&method.resolved.get_qualified_signature(), method);
	}

	pub fn method(&self, qualified_signature: String) -> java2rust::rust_method::RustMethod {
		let m: RustMethod = self.methods.get(qualified_signature);
		if m == null && self.errors.add(qualified_signature) {
			System::err.printf(&"Unknown method (not registered) '%s'\n".formatted(qualified_signature));
		}
		return m;
	}

	pub fn method(&self, resolved: &com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> java2rust::rust_method::RustMethod {
		return self.methods.get(&resolved.get_qualified_signature());
	}

	pub fn method(&self, decl: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> java2rust::rust_method::RustMethod {
		let resolved: ResolvedMethodDeclaration = decl.resolve();
		let signature: String = resolved.get_qualified_signature();
		let mut method: RustMethod = self.methods.get(signature);
		if method == null {
			method = RustMethod::new(null, decl, resolved);
			self.methods.put(signature, method);
		}
		return method;
	}

	pub fn number_of_tasks_to_analyze(&self) -> i64 {
		return self.crates.size();
	}

	pub fn preanalyze(&self) {
		self.external_type_solver.reload();
		//TODO: Also build id-to-module cache? for import resolution
		for jar in self.crates {
			jar.preanalyze(self);
		}
	}

	pub fn analyze(&self) {
		for jar in self.crates {
			jar.analyze(self);
		}
	//TODO: infer dependencies between crates?
	}

	pub fn generate(&self, output: &/* Java */ java::nio::file::Path /**/) /* thrown(java.io.IOException) */ {
		for jar in self.crates {
			jar.generate(output);
		}
	}

	/// /// Runs the full pipeline (preanalyze + analyze) on a single Java source
	/// /// string and returns the generated Rust. Shared by the JUnit test harness
	/// /// and the `tests` CLI subcommand so there is one implementation of the
	/// /// "transpile one snippet" path.
	pub fn transpile(java: String, language_level: &LanguageLevel) -> String {
		let transpiler: JavaTranspiler = JavaTranspiler::new();
		let config: ParserConfiguration = ParserConfiguration::new();
		config.set_language_level(language_level);
		config.set_symbol_resolver(transpiler::solver);
		StaticJavaParser::set_configuration(config)?;
		transpiler.add_source_code("test.java", java);
		transpiler.preanalyze();
		transpiler.analyze();
		let sb: StringBuilder = StringBuilder::new();
		let crate_: RustJar = transpiler.crates.getFirst();
		for unit in crate_.units {
			if crate_.units.size() > 1 {
				sb.append("// ");
				sb.append(unit.path);
			}
			sb.append("\n");
			sb.append(unit);
			sb.append("\n");
		}
		return sb.toString().trim();
	}

	pub fn register(&self, item: &java2rust::rust_item::RustItem) {
		self.names.put(&item.id(), &item.path());
		self.items.put(&item.id(), item);
	}

	/// /// The registered IR item for a resolved type id, if any.
	pub fn item(&self, id: String) -> java2rust::rust_item::RustItem {
		return self.items.get(id);
	}

	pub fn register_name(&self, id: String, name: String) {
		self.names.put(id, name);
	}

	pub fn name_of(&self, id: String) -> String {
		return self.names.get(id);
	}

	pub fn describe(&self, type_: &com::github::javaparser::ast::type::type::Type) -> String {
		if type_.is_void_type() {
			return "()";
		}
		let r0 = 'try0: {
			let ty: ResolvedType = type_.resolve();
			if ty != null {
				return match self.describe(ty) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ Throwable) => {
				System::err.printf("Couldn't describe type: %s\n", &e.getLocalizedMessage());
				return "/* %s */ %s".formatted(&e.getMessage(), type_);
			},
			Err(_) => {
				return "/* %s */ %s".formatted(&e.getMessage(), type_);
			},
			Ok(_) => (),
		}
		return "/* Java */ %s".formatted(type_);
	}

	pub fn describe(&self, ty: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> String {
		if ty.is_primitive() {
			match ty.as_primitive()? {
				ResolvedPrimitiveType::Byte => "i8",
				ResolvedPrimitiveType::Short => "i16",
				ResolvedPrimitiveType::Char => "u16",
				ResolvedPrimitiveType::Int => "i32",
				ResolvedPrimitiveType::Long => "i64",
				ResolvedPrimitiveType::Boolean => "bool",
				ResolvedPrimitiveType::Float => "f32",
				ResolvedPrimitiveType::Double => "f64",
			}
		}
		if ty.is_array() {
			return "&[%s]".formatted(&self.describe(&ty.as_array_type()?.get_component_type())?);
		}
		if ty.is_reference_type() {
			let ref_: ResolvedReferenceType = ty.as_reference_type()?;
			let id: String = ref_.get_id();
			if self.names.get(id) instanceof String {
				return name;
			}
			// (java.util.List<String> → Vec<String>).
			if self.JDK_TYPES.get(id) instanceof String {
				return self.with_type_args(mapped, ref_);
			}
			return self.describe_via_id(id, &ref_.describe());
		}
		if ty.is_type_variable() {
			return ty.as_type_variable()?.describe();
		}
		return Err(UnsupportedOperationException::new(format!("Unknown ResolvedType {ty}")));
	}

	/// /// D1: the Rust name for a resolvable reference type — its JDK alias
	/// /// (`java.util.List` → `Vec`, `java.lang.Integer` → `i32`, …) or its
	/// /// bare simple name (`java.util.Optional` → `Optional`). Type arguments
	/// /// are added by the caller.
	pub fn type_name(&self, ref_: &com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType) -> String {
		if self.JDK_TYPES.get(&ref_.get_id()) instanceof String {
			return mapped;
		}
		let qualified: String = ref_.get_qualified_name();
		return qualified.substring(qualified.lastIndexOf('.') + 1);
	}

	/// /// D-T12-2: true when the target type of an anonymous class is an
	/// /// interface with exactly one abstract (non-static) method — the
	/// /// expression prints as a Rust closure.
	pub fn is_sam(type_: &com::github::javaparser::ast::type::type::Type) -> bool {
		if type_ == null {
			return false;
		}
		let r0 = 'try0: {
			let ty: ResolvedType = type_.resolve();
			if ty.is_reference_type() {
				let decl: ResolvedReferenceTypeDeclaration = match ty.as_reference_type() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}.get_type_declaration().orElse(null);
				if decl instanceof ResolvedInterfaceDeclaration {
					// Abstract = declared, not static, not default.
					let abstracts: i64 = iface.get_declared_methods().stream().filter(|m| !m.is_static() && !m.is_default_method()).count();
					return abstracts == 1;
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ Throwable) => {
				System::err.printf("In isSam: %s\n", &t.getLocalizedMessage());
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return false;
	}

	fn with_type_args(&self, name: String, ref_: &com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType) -> String {
		let args: Vec<ResolvedType> = ref_.type_parameters_values();
		if args.isEmpty() {
			return name;
		}
		let sb: StringBuilder = StringBuilder::new(name).append('<');
		for i in 0..args.size() {
			if i > 0 {
				sb.append(", ");
			}
			sb.append(&self.describe_type_arg(&args.get(i)));
		}
		return sb.append('>').toString();
	}

	fn describe_type_arg(&self, arg: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> String {
		if arg.is_wildcard() {
			// D1: wildcards drop to their bound (`? extends T`, `? super T` → `T`)
			let w: ResolvedWildcard = arg.as_wildcard()?;
			if w.is_bounded() {
				return self.describe(&w.get_bounded_type()?)?;
			}
			return "?";
		}
		let r0 = 'try0: {
			return match self.describe(arg) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ Throwable) => {
				return "/* Java */";
			},
			Err(_) => {
				return "/* Java */";
			},
			Ok(_) => {
				return match self.describe(arg) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			}
		}
	}

	pub fn describe(&self, ty: &com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> String {
		return self.describe_via_id(&ty.get_id(), &ty.get_name());
	}

	fn describe_via_id(&self, id: String, insert: String) -> String {
		return self.describe_via_id(id, || insert);
	}

	fn describe_via_id(&self, id: String, insert: &/* Java */ java::util::function::Supplier /**/) -> String {
		if self.names.get(id) instanceof String {
			return name;
		}
		if self.JDK_TYPES.get(id) instanceof String {
			return mapped;
		}
		if self.errors.add(id) {
			System::err.printf("Unknown identifier (not related to type solving) '%s'%n", id);
		}
		//		return names.put(id, name);
		return "/* Java */ %s /**/".formatted(&id.replace(".", "::"));
	}

	fn describe_via_id(&self, id: String, insert: String, convert: &/* Java */ java::util::function::UnaryOperator /**/) -> String {
		return self.describe_via_id(id, || convert.apply(insert));
	}

	pub fn name_of(&self, id: String, default_value: String) -> String {
		let name: String = self.names.get(id);
		return if name == null { default_value } else { name };
	}

	/// /// Returns true if a reference type should be printed with a leading `&`
	/// /// in a method parameter. JDK-mapped types (String, i32, Vec, …) are
	/// /// passed by value, so they do not need a reference; custom class
	/// /// reference types do.
	pub fn needs_ref(&self, ty: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if !ty.is_reference_type() {
			return false;
		}
		let id: String = ty.as_reference_type()?.get_id();
		return !self.JDK_TYPES.containsKey(id);
	}

	pub fn describe(&self, expr: &com::github::javaparser::ast::expr::expression::Expression) -> String {
		if expr == null {
			return "";
		}
		let visitor: RustVisitor = RustVisitor::new(self);
		expr.accept(visitor, null);
		return visitor.to_string();
	}

	pub fn describe(&self, stmt: &com::github::javaparser::ast::stmt::statement::Statement, method: &java2rust::i_rust_function::IRustFunction) -> String {
		if stmt == null {
			return "";
		}
		let visitor: RustVisitor = RustVisitor::new(self);
		visitor.method = method;
		if method != null {
			visitor.item = method.item();
		}
		stmt.accept(visitor, null);
		return visitor.to_string();
	}

	fn add_sub_item(&self, input: &/* Java */ java::io::File /**/, root: &/* Java */ java::io::File /**/, jar: &java2rust::rust_jar::RustJar, parent_module: &java2rust::rust_package::RustPackage) -> bool {
		let module_name: String = FilenameUtils.remove_extension(&input.getName());
		let module: RustPackage = parent_module.submodule(module_name, RustVisibility::java2rust::rust_visibility::RustVisibility::PUB);
		let added: bool = self.add_item(input, root, jar, module);
		if !added {
			module.delete();
		}
		return added;
	}

	fn add_item(&self, input: &/* Java */ java::io::File /**/, root: &/* Java */ java::io::File /**/, jar: &java2rust::rust_jar::RustJar, module: &java2rust::rust_package::RustPackage) -> bool {
		let children: [File; _] = input.listFiles();
		if children == null {
			if input.getPath().endsWith(".java") {
				let r0 = 'try0: {
					jar.add(&input.toPath(), module);
					break 'try0 Ok(());
				};
				match r0 {
					Err(e @ IOException) => {
						System::err.printf("Couldn't add unit to jar: %s\n", e);
					},
					Err(_) => (),
					Ok(_) => (),
				}
				return true;
			}
			return false;
		}
		let mut contains_source: bool = false;
		for file in children {
			if self.add_sub_item(file, root, jar, module) {
				contains_source = true;
			}
		}
		if contains_source {
			self.directories.add(input);
		}
		return true;
	}
}