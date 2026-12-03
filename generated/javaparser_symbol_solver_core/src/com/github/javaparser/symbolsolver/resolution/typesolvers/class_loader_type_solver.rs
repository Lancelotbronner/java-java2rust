use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_factory::ReflectionFactory;
use crate::com::github::javaparser::symbolsolver::utils::module_layer_helper::ModuleLayerHelper;
use java::util;

/// This TypeSolver wraps a ClassLoader. It can solve all types that the given ClassLoader can load.
/// This is intended to be used with custom classloaders. To support typical cases based on reflection
/// just use the ReflectionTypeSolver
/// @author Federico Tomassetti
pub struct ClassLoaderTypeSolver {
	parent: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	class_loader: java::lang::ClassLoader,
	module_packages: java::util::HashMap,
}

impl ClassLoaderTypeSolver {
	pub fn new(class_loader: &java::lang::ClassLoader) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::class_loader_type_solver::ClassLoaderTypeSolver {
		let mut self_ = ClassLoaderTypeSolver {
			parent: null,
			class_loader: null,
			module_packages: null,
		};

		self_.classLoader = class_loader;
		self_.modulePackages = HashMap::new();
		self_
	}

	pub fn new(class_loader: &java::lang::ClassLoader, module_layers: &java::lang::Iterable) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::class_loader_type_solver::ClassLoaderTypeSolver {
		let mut self_ = ClassLoaderTypeSolver::new(class_loader);

		self_.set_module_packages_from_layers(module_layers);
		self_
	}

	fn set_module_packages_from_layers(&mut self, module_layers: &java::lang::Iterable) /* thrown(java.lang.IllegalArgumentException) */ {
		self.module_packages = ModuleLayerHelper::get_module_packages_from_layers(module_layers)?;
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

	fn filter_name(&self, name: &java::lang::String) -> bool {
		return true;
	}

	pub fn try_to_solve_type_in_module(&self, qualified_module_name: &java::lang::String, simple_type_name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if self.filter_name(qualified_module_name) {
			if self.class_loader == null {
				return Err(RuntimeException::new("The ClassLoaderTypeSolver has been probably loaded through the bootstrap class loader. This usage is not supported by the JavaSymbolSolver"));
			}
			if self.module_packages.containsKey(qualified_module_name) {
				let packages: Set = self.module_packages.get(qualified_module_name);
				for package_name in packages {
					let class_name: String = package_name + "." + simple_type_name;
					let maybe_solved: SymbolReference<ResolvedReferenceTypeDeclaration> = self.try_to_solve_type(class_name)?;
					if maybe_solved.is_solved() {
						return maybe_solved;
					}
				}
			}
			return SymbolReference::unsolved();
		}
		return SymbolReference::unsolved();
	}

	pub fn try_to_solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if self.filter_name(name) {
			let r0 = 'try0: {
				// see https://docs.oracle.com/javase/8/docs/api/java/lang/Class.html#getClassLoader--
				if self.class_loader == null {
					break 'try0 Err(RuntimeException::new("The ClassLoaderTypeSolver has been probably loaded through the bootstrap class loader. This usage is not supported by the JavaSymbolSolver"));
				}
				let clazz: Class = self.class_loader.loadClass(name);
				return SymbolReference::solved(&ReflectionFactory::type_declaration_for(clazz, &self.get_root())?);
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<NoClassDefFoundError>(e) => {
					// note that this exception seems to be thrown only on certain platform (mac yes, linux no)
					return SymbolReference::unsolved();
				},
				Err(e) if java::lang::instance_of::<ClassNotFoundException>(e) => {
					// it could be an inner class
					let last_dot: i32 = name.lastIndexOf('.');
					if last_dot == -1 {
						return SymbolReference::unsolved();
					}
					let parent_name: String = name.substring(0, last_dot);
					let child_name: String = name.substring(last_dot + 1);
					let parent: SymbolReference<ResolvedReferenceTypeDeclaration> = self.try_to_solve_type(parent_name)?;
					if parent.is_solved() {
						let inner_class: Optional = parent.get_corresponding_declaration().internal_types()?.stream().filter(|it| it.get_name().equals(child_name)).findFirst();
						return inner_class.map(SymbolReference::solved).orElseGet(|| SymbolReference::unsolved());
					}
					return SymbolReference::unsolved();
				},
				Err(_) => {
					return SymbolReference::unsolved();
				},
				Ok(_) => {
					return SymbolReference::solved(&ReflectionFactory::type_declaration_for(clazz, &self.get_root())?);
				}
			}
		} else {
			return SymbolReference::unsolved();
		}
	}
}

impl crate::com::github::javaparser::resolution::type_solver::TypeSolver for ClassLoaderTypeSolver {}