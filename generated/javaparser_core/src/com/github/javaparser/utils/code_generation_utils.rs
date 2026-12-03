use crate::com::github::javaparser::utils::utils::Utils::capitalize;
use crate::com::github::javaparser::utils::utils::Utils::decapitalize;
use java::io::File;
use java::net::URISyntaxException;
use java::nio::file::Path;
use java::nio::file::Paths;

/// Utilities that can be useful when generating code.
pub struct CodeGenerationUtils;

impl CodeGenerationUtils {
	fn new() -> crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils {
		let mut self_ = CodeGenerationUtils;
		self_
	}

	pub fn getter_name(r#type: &java::lang::Class, name: &java::lang::String) -> java::lang::String {
		if name.startsWith("is") && java::lang::class_of::<bool>().equals(r#type) {
			return name;
		}
		if Boolean::TYPE.equals(r#type) {
			return "is" + crate::com::github::javaparser::utils::utils::Utils::capitalize(name);
		}
		return "get" + crate::com::github::javaparser::utils::utils::Utils::capitalize(name);
	}

	pub fn getter_to_property_name(getter_name: &java::lang::String) -> java::lang::String {
		if getter_name.startsWith("is") {
			return crate::com::github::javaparser::utils::utils::Utils::decapitalize(&getter_name.substring(&"is".length()));
		}
		if getter_name.startsWith("get") {
			return crate::com::github::javaparser::utils::utils::Utils::decapitalize(&getter_name.substring(&"get".length()));
		}
		if getter_name.startsWith("has") {
			return crate::com::github::javaparser::utils::utils::Utils::decapitalize(&getter_name.substring(&"has".length()));
		}
		return Err(IllegalArgumentException::new("Unexpected getterName '" + getter_name + "'"));
	}

	pub fn setter_name(field_name: &java::lang::String) -> java::lang::String {
		if field_name.startsWith("is") {
			return "set" + field_name.substring(2);
		}
		return "set" + crate::com::github::javaparser::utils::utils::Utils::capitalize(field_name);
	}

	pub fn optional_of(text: &java::lang::String, is_optional: bool) -> java::lang::String {
		if is_optional {
			return crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("Optional.of(%s)", text);
		}
		return "Optional.empty()";
	}

	/// A shortcut to String.format.
	pub fn f(format: &java::lang::String, params: &[java::lang::Object]) -> java::lang::String {
		return String::format(format, params);
	}

	/// Calculates the path to a file in a package.
	/// @param root the root directory in which the package resides
	/// @param pkg the package in which the file resides, like "com.laamella.parser"
	/// @param file the filename of the file in the package.
	pub fn file_in_package_absolute_path(root: &java::lang::String, pkg: &mut java::lang::String, file: &java::lang::String) -> java::nio::file::Path {
		pkg = crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_to_path(pkg);
		return Paths::get(root, pkg, file).normalize();
	}

	pub fn file_in_package_absolute_path(root: &java::nio::file::Path, pkg: &java::lang::String, file: &java::lang::String) -> java::nio::file::Path {
		return crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::file_in_package_absolute_path(&root.toString(), pkg, file);
	}

	/// Turns a package and a file into a relative path. "com.laamella" and "Simple.java" will become
	/// "com/laamella/Simple.java"
	pub fn file_in_package_relative_path(pkg: &mut java::lang::String, file: &java::lang::String) -> java::nio::file::Path {
		pkg = crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_to_path(pkg);
		return Paths::get(pkg, file).normalize();
	}

	/// Converts a package name like "com.laamella.parser" to a path like "com/laamella/parser"
	pub fn package_to_path(pkg: &java::lang::String) -> java::lang::String {
		return pkg.replace('.', File::separatorChar);
	}

	/// Calculates the path of a package.
	/// @param root the root directory in which the package resides
	/// @param pkg the package, like "com.laamella.parser"
	pub fn package_absolute_path(root: &java::lang::String, pkg: &mut java::lang::String) -> java::nio::file::Path {
		pkg = crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_to_path(pkg);
		return Paths::get(root, pkg).normalize();
	}

	pub fn package_absolute_path(root: &java::nio::file::Path, pkg: &java::lang::String) -> java::nio::file::Path {
		return crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_absolute_path(&root.toString(), pkg);
	}

	/// @return the root directory of the classloader for class c.
	pub fn class_loader_root(c: &java::lang::Class) -> java::nio::file::Path {
		let r0 = 'try0: {
			return Paths::get(&c.getProtectionDomain().getCodeSource().getLocation().toURI());
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<URISyntaxException>(e) => {
				break 'try0 Err(AssertionError::new("Bug in JavaParser, please report.", e));
			},
			Err(_) => (),
			Ok(_) => {
				return Paths::get(&c.getProtectionDomain().getCodeSource().getLocation().toURI());
			}
		}
	}

	/// Useful for locating source code in your Maven project. Finds the classpath for class c, then backs up out of
	/// "target/(test-)classes", giving the directory containing the pom.xml.
	pub fn maven_module_root(c: &java::lang::Class) -> java::nio::file::Path {
		return crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::class_loader_root(c)?.resolve(&Paths::get("..", "..")).normalize();
	}

	/// Shortens path "full" by cutting "difference" off the end of it.
	pub fn subtract_paths(full: &mut java::nio::file::Path, difference: &mut java::nio::file::Path) -> java::nio::file::Path {
		while difference != null {
			if difference.getFileName().equals(&full.getFileName()) {
				difference = difference.getParent();
				full = full.getParent();
			} else {
				return Err(RuntimeException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("'%s' could not be subtracted from '%s'", difference, full)));
			}
		}
		return full;
	}
}