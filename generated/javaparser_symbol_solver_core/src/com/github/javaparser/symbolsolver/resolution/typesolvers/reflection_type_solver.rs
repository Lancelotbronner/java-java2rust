use crate::com::github::javaparser::symbolsolver::utils::module_layer_helper::ModuleLayerHelper;
use java::util::ArrayList;
use java::util::Optional;
use java::util::function::Predicate;
use java::util::stream::Stream;

/// Uses reflection to resolve types.
/// Classes on the classpath used to run your application will be found.
/// No source code is available for the resolved types.
/// @author Federico Tomassetti
pub trait ReflectionTypeSolver: crate::com::github::javaparser::symbolsolver::resolution::typesolvers::class_loader_type_solver::ClassLoaderTypeSolver {}

pub struct ReflectionTypeSolver {
	base: crate::com::github::javaparser::symbolsolver::resolution::typesolvers::class_loader_type_solver::ClassLoaderTypeSolver,
	class_filter: java::util::function::Predicate,
}

impl crate::com::github::javaparser::symbolsolver::resolution::typesolvers::class_loader_type_solver::ClassLoaderTypeSolver for ReflectionTypeSolver {
	fn set_module_packages_from_layers(&mut self, module_layers: &java::lang::Iterable) /* thrown(java.lang.IllegalArgumentException) */ { self.base.module_packages = ModuleLayerHelper::get_module_packages_from_layers(module_layers)? }
	fn get_parent(&self) -> javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver { self.base.parent }
	fn set_parent(&mut self, parent: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalStateException) */ {
		Objects::requireNonNull(parent);
		if self.base.parent != null {
			return Err(IllegalStateException::new("This TypeSolver already has a parent."));
		}
		if parent == self {
			return Err(IllegalStateException::new("The parent of this TypeSolver cannot be itself."));
		}
		self.base.parent = parent;
	}
	fn filter_name(&self, name: &java::lang::String) -> bool { self.class_filter.test(name) }
	fn try_to_solve_type_in_module(&self, qualified_module_name: &java::lang::String, simple_type_name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if self.filter_name(qualified_module_name) {
			if self.base.class_loader == null {
				return Err(RuntimeException::new("The ClassLoaderTypeSolver has been probably loaded through the bootstrap class loader. This usage is not supported by the JavaSymbolSolver"));
			}
			if self.base.module_packages.containsKey(qualified_module_name) {
				let packages: Set = self.base.module_packages.get(qualified_module_name);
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
	fn try_to_solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if self.filter_name(name) {
			let r0 = 'try0: {
				// see https://docs.oracle.com/javase/8/docs/api/java/lang/Class.html#getClassLoader--
				if self.base.class_loader == null {
					break 'try0 Err(RuntimeException::new("The ClassLoaderTypeSolver has been probably loaded through the bootstrap class loader. This usage is not supported by the JavaSymbolSolver"));
				}
				let clazz: Class = self.base.class_loader.loadClass(name);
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

impl crate::com::github::javaparser::symbolsolver::resolution::typesolvers::reflection_type_solver::ReflectionTypeSolver for ReflectionTypeSolver {

}

impl ReflectionTypeSolver {
	pub fn new(class_filter: &java::util::function::Predicate) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::reflection_type_solver::ReflectionTypeSolver {
		let mut self_ = ReflectionTypeSolver {
			base: ClassLoaderTypeSolver::new(&java::lang::class_of::<ReflectionTypeSolver>().getClassLoader()),
			class_filter: null,
		};

		self_.classFilter = class_filter;
		let boot_module_layer: Optional = ModuleLayerHelper::get_boot_module_layer();
		if boot_module_layer.isPresent() {
			let module_layers: ArrayList = ArrayList::new(1);
			module_layers.add(&boot_module_layer.get());
			self_.set_module_packages_from_layers(module_layers)?;
		}
		self_
	}

	pub fn new(jre_only: bool) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::reflection_type_solver::ReflectionTypeSolver {
		let mut self_ = ReflectionTypeSolver::new(if jre_only { crate::com::github::javaparser::symbolsolver::resolution::typesolvers::reflection_type_solver::JRE_ONLY } else { crate::com::github::javaparser::symbolsolver::resolution::typesolvers::reflection_type_solver::ALL_CLASSES });
		self_
	}

	pub fn new() -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::reflection_type_solver::ReflectionTypeSolver {
		let mut self_ = ReflectionTypeSolver::new(true);
		self_
	}
}

impl crate::com::github::javaparser::resolution::type_solver::TypeSolver for ReflectionTypeSolver {}

pub static ALL_CLASSES: java::util::function::Predicate = |name| true;

pub static JRE_ONLY: java::util::function::Predicate = |name| name.startsWith("java.") || name.startsWith("javax.");

pub static JCL_ONLY: java::util::function::Predicate = |name| Stream::of("java.", "javax.", "org.ietf.jgss.", "org.omg.COBRA.", "org.omg.COBRA_2_3.", "org.omg.CosNaming.", "org.omg.Dynamic.", "org.omg.DynamicAny.", "org.omg.IOP.", "org.omg.Messaging.", "org.omg.PortableInterceptor.", "org.omg.PortableServer.", "org.omg.stub.java.rmi.", "org.w3c.dom.", "org.xml.sax.").anyMatch(name::startsWith);