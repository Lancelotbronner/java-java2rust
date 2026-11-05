use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::cache::cache::Cache;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_symbol_solver_core::com::github::javaparser::symbolsolver::cache::guava_cache::GuavaCache;
use javaparser_symbol_solver_core::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use javaparser_core::com::github::javaparser::utils::source_zip::SourceZip;
// use com::google::common::cache::CacheBuilder;  // no such package in this run
use commons_lang3::org::apache::commons::lang3::string_utils::StringUtils;
use java::io::IOException;
use java::nio::file::Path;
use java::util;

/// @author Christophe Bronner
pub struct SourceZipTypeSolver {
	sources: javaparser_core::com::github::javaparser::utils::source_zip::SourceZip,
	paths: java::util::List,
	types: java::util::HashMap,
	common_prefix: java::lang::String,
	parent: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl SourceZipTypeSolver {
	const CACHE_SIZE_UNSET: i32 = -1;

	pub fn new(sources: &javaparser_core::com::github::javaparser::utils::source_zip::SourceZip) -> crate::javaparser::source_zip_type_solver::SourceZipTypeSolver {
		let mut self_ = SourceZipTypeSolver::new(sources, crate::javaparser::source_zip_type_solver::SourceZipTypeSolver::CACHE_SIZE_UNSET);
		self_
	}

	pub fn new(sources: &javaparser_core::com::github::javaparser::utils::source_zip::SourceZip, cache_size_limit: i32) /* thrown(java.lang.RuntimeException) */ -> crate::javaparser::source_zip_type_solver::SourceZipTypeSolver {
		let mut self_ = SourceZipTypeSolver {
			sources: null,
			paths: null,
			types: null,
			common_prefix: "",
			parent: null,
		};

		self_.sources = sources;
		self_.parse_if_necessary()?;
		self_
	}

	pub fn to_string(&self) -> java::lang::String {
		return "SourceZipTypeSolver{" + "zipPath=" + self.sources.get_zip_path() + ", parent=" + self.parent + '}';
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
		if !name.startsWith(self.common_prefix) {
			return SymbolReference::unsolved();
		}
		let td: TypeDeclaration<?> = self.types.get(name);
		if td == null {
			return SymbolReference::unsolved();
		}
		return SymbolReference::solved(&JavaParserFacade::get(self).get_type_declaration(td));
	}

	pub fn try_to_solve_type_in_module(&self, qualified_module_name: &java::lang::String, simple_type_name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.try_to_solve_type(qualified_module_name + "." + simple_type_name);
	}

	pub fn parse_if_necessary(&mut self) /* thrown(java.io.IOException | java.lang.AssertionError | java.lang.RuntimeException) */ {
		if !self.types.isEmpty() {
			return;
		}
		let r0 = 'try0: {
			match self.sources.parse(|path, result| {
				self.paths.add(path);
				if result.get_result().isEmpty() {
					return;
				}
				for td in result.get_result().get().get_types() {
					self.accept(td);
				}
			}) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			self.common_prefix = StringUtils::get_common_prefix(&self.types.keySet().toArray(&[None; 0]));
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				break 'try0 Err(RuntimeException::new("Issue while parsing while type solving: " + self.sources.get_zip_path().toAbsolutePath(), e));
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	fn accept(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) {
		if java::lang::instance_of::<TypeDeclaration<?>>(node) {
			self.types.put(&td.get_fully_qualified_name().orElse(&td.get_name_as_string()), td);
		}
		node.get_child_nodes().forEach(self::accept);
	}
}

impl crate::com::github::javaparser::resolution::type_solver::TypeSolver for SourceZipTypeSolver {}