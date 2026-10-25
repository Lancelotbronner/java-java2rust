use crate::com::github::javaparser::utils::Utils::capitalize;
use crate::com::github::javaparser::utils::Utils::decapitalize;
use java::io::File;
use java::net::URISyntaxException;
use java::nio::file::Path;
use java::nio::file::Paths;

/// Utilities that can be useful when generating code.
pub struct CodeGenerationUtils;

impl CodeGenerationUtils {
	fn new() -> com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils {}

	pub fn getter_name(type_: &/* Java */ java::lang::Class /**/, name: String) -> String {
		if name.startsWith("is") && bool.class.equals(type_) {
			return name;
		}
		if Boolean::TYPE.equals(type_) {
			return format!("is{a0 = com::github::javaparser::utils::utils::Utils::capitalize(name)}");
		}
		return format!("get{a0 = com::github::javaparser::utils::utils::Utils::capitalize(name)}");
	}

	pub fn getter_to_property_name(getter_name: String) -> String {
		if getter_name.startsWith("is") {
			return com::github::javaparser::utils::utils::Utils::decapitalize(&getter_name.substring(&"is".length()));
		}
		if getter_name.startsWith("get") {
			return com::github::javaparser::utils::utils::Utils::decapitalize(&getter_name.substring(&"get".length()));
		}
		if getter_name.startsWith("has") {
			return com::github::javaparser::utils::utils::Utils::decapitalize(&getter_name.substring(&"has".length()));
		}
		return Err(IllegalArgumentException::new(format!("Unexpected getterName '{getter_name}'")));
	}

	pub fn setter_name(field_name: String) -> String {
		if field_name.startsWith("is") {
			return format!("set{a0 = field_name.substring(2)}");
		}
		return format!("set{a0 = com::github::javaparser::utils::utils::Utils::capitalize(field_name)}");
	}

	pub fn optional_of(text: String, is_optional: bool) -> String {
		if is_optional {
			return com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("Optional.of(%s)", text);
		}
		return "Optional.empty()";
	}

	/// A shortcut to String.format.
	pub fn f(format: String, params: &[()]) -> String {
		return String::format(format, params);
	}

	/// Calculates the path to a file in a package.
	/// @param root the root directory in which the package resides
	/// @param pkg the package in which the file resides, like "com.laamella.parser"
	/// @param file the filename of the file in the package.
	pub fn file_in_package_absolute_path(root: String, mut pkg: String, file: String) -> /* Java */ java::nio::file::Path /**/ {
		pkg = com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_to_path(pkg);
		return Paths::get(root, pkg, file).normalize();
	}

	pub fn file_in_package_absolute_path(root: &/* Java */ java::nio::file::Path /**/, pkg: String, file: String) -> /* Java */ java::nio::file::Path /**/ {
		return com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::file_in_package_absolute_path(&root.toString(), pkg, file);
	}

	/// Turns a package and a file into a relative path. "com.laamella" and "Simple.java" will become
	/// "com/laamella/Simple.java"
	pub fn file_in_package_relative_path(mut pkg: String, file: String) -> /* Java */ java::nio::file::Path /**/ {
		pkg = com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_to_path(pkg);
		return Paths::get(pkg, file).normalize();
	}

	/// Converts a package name like "com.laamella.parser" to a path like "com/laamella/parser"
	pub fn package_to_path(pkg: String) -> String {
		return pkg.replace('.', File::separatorChar);
	}

	/// Calculates the path of a package.
	/// @param root the root directory in which the package resides
	/// @param pkg the package, like "com.laamella.parser"
	pub fn package_absolute_path(root: String, mut pkg: String) -> /* Java */ java::nio::file::Path /**/ {
		pkg = com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_to_path(pkg);
		return Paths::get(root, pkg).normalize();
	}

	pub fn package_absolute_path(root: &/* Java */ java::nio::file::Path /**/, pkg: String) -> /* Java */ java::nio::file::Path /**/ {
		return com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_absolute_path(&root.toString(), pkg);
	}

	/// @return the root directory of the classloader for class c.
	pub fn class_loader_root(c: &/* Java */ java::lang::Class /**/) -> /* Java */ java::nio::file::Path /**/ {
		let r0 = 'try0: {
			return Paths::get(&c.getProtectionDomain().getCodeSource().getLocation().toURI());
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ URISyntaxException) => {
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
	pub fn maven_module_root(c: &/* Java */ java::lang::Class /**/) -> /* Java */ java::nio::file::Path /**/ {
		return com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::class_loader_root(c)?.resolve(&Paths::get("..", "..")).normalize();
	}

	/// Shortens path "full" by cutting "difference" off the end of it.
	pub fn subtract_paths(full: &mut /* Java */ java::nio::file::Path /**/, difference: &mut /* Java */ java::nio::file::Path /**/) -> /* Java */ java::nio::file::Path /**/ {
		while difference != null {
			if difference.getFileName().equals(&full.getFileName()) {
				difference = difference.getParent();
				full = full.getParent();
			} else {
				return Err(RuntimeException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("'%s' could not be subtracted from '%s'", difference, full)));
			}
		}
		return full;
	}
}