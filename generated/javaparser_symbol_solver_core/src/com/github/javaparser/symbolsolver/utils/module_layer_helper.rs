use crate::com::github::javaparser::symbolsolver::utils::*;
use java::lang::*;
use java::lang::reflect::InvocationTargetException;
use java::util::HashMap;
use java::util::Optional;
use java::util::Set;

pub struct ModuleLayerHelper;

impl ModuleLayerHelper {
	/// The JDK doesn't expose a simple mechanism for listing modules containing classes loaded by a classloader,
	/// so users who would like to solve types in modules need to provide a list of module layers containing the
	/// modules that should be discoverable by the type solver.
	/// <br>
	/// To maintain compatibility with Java 8, the ModuleLayer and Module classes introduced in Java 9 cannot
	/// be used, so reflection and the Object type are used instead.
	/// <br>
	/// Note: JavaParser currently does not support the exports...to... feature since necessary state information
	/// to handle this correctly is not tracked. If such support is added in the future, the signature of this
	/// method may change to include the extra information.
	/// @param moduleLayers a list of java.lang.ModuleLayer instances that should be used for type solving
	/// @return a map of ModuleName->ExportedPackages
	pub fn get_module_packages_from_layers(module_layers: &Iterable) -> HashMap {
		let module_packages: HashMap = HashMap::new();
		for module_layer in module_layers {
			if !module_layer.getClass().getCanonicalName().equals("java.lang.ModuleLayer") {
				return Err(IllegalArgumentException::new("getModuleExportedPackagesFromLayer must be called with a ModuleLayer argument but was called with " + module_layer.getClass().getCanonicalName()));
			}
			let r0 = 'try0: {
				/*  This code is equivalent to the snippet below, but is done with reflection to maintain compatibility
	                 * with Java 8
	                 *
	                 * Set<Module> modulesSet = moduleLayer.modules();
	                 *
	                 * for (Module module : modulesSet) {
	                 *   String name = module.getName();
	                 *   Set<String> packages = module.getPackages();
	                 *
	                 *   ...
	                 * }
	                 */
				let modules_set: Set = module_layer.getClass().getMethod("modules").invoke(module_layer) as Set;
				for module in modules_set {
					let name: String = module.getClass().getMethod("getName").invoke(module).toString();
					let packages: Set = module.getClass().getMethod("getPackages").invoke(module) as Set;
					if module_packages.containsKey(name) {
						module_packages.get(name).addAll(packages);
					} else {
						module_packages.put(name, packages);
					}
				}
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<IllegalAccessException>(e) || java::lang::instance_of::<InvocationTargetException>(e) || java::lang::instance_of::<NoSuchMethodException>(e) => {// Expected for Java 8, so do nothing
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		return module_packages;
	}

	/// A ModuleLayer needs to be provided for the ReflectionTypeSolver and the boot layer (the module layer
	/// containing the module `java.base`) is chosen as a default. There may be advanced cases where this assumption
	/// is incorrect. In these cases, the ClassLoaderTypeSolver should be used instead.
	/// @return the boot module layer, if it exists (i.e. on Java > 9)
	pub fn get_boot_module_layer() -> Optional {
		let r0 = 'try0: {
			/*  This code is equivalent to the snippet below, but is done with reflection to maintain compatibility with
	             * Java 8
	             *
	             * ModuleLayer bootModuleLayer = ModuleLayer.boot();
	             * moduleLayers.add(bootModuleLayer)
	             */
			let module_layer_class: Class = Class::forName("java.lang.ModuleLayer");
			let boot_module_layer: Object = module_layer_class.getDeclaredMethod("boot").invoke(module_layer_class);
			return Optional::of(boot_module_layer);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<ClassNotFoundException>(e) || java::lang::instance_of::<NoSuchMethodException>(e) || java::lang::instance_of::<IllegalAccessException>(e) || java::lang::instance_of::<InvocationTargetException>(e) => {
				// Expected for Java 8, so just return empty optional
				return Optional::empty();
			},
			Err(_) => {
				// Expected for Java 8, so just return empty optional
				return Optional::empty();
			},
			Ok(_) => {
				return Optional::of(boot_module_layer);
			}
		}
	}
}