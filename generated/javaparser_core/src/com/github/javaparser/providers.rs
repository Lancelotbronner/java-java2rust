use crate::com::github::javaparser::*;
use java::lang::*;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use java::io::*;
use java::nio::charset::Charset;
use java::nio::file::Files;
use java::nio::file::Path;

/// Factory for providers of source code for JavaParser. Providers that have no parameter for encoding but need it will
/// use UTF-8.
pub struct Providers;

impl Providers {
	fn new() -> Providers {
		Providers
	}

	pub fn provider(reader: &Reader) -> Provider {
		return StreamProvider::new(&crate::com::github::javaparser::utils::utils::Utils::assert_not_null(reader)?);
	}

	pub fn provider(input: &InputStream, encoding: &Charset) -> Provider {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(input)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(encoding)?;
		let r0 = 'try0: {
			return StreamProvider::new(input, &encoding.name());
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				// and that's a fundamental problem, so runtime exception.
				break 'try0 Err(RuntimeException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return StreamProvider::new(input, &encoding.name());
			}
		}
	}

	pub fn provider(input: &InputStream) -> Provider {
		return Providers::provider(input, crate::com::github::javaparser::providers::UTF8);
	}

	pub fn provider(file: &File, encoding: &Charset) -> Provider {
		return Providers::provider(FileInputStream::new(&crate::com::github::javaparser::utils::utils::Utils::assert_not_null(file)?), &crate::com::github::javaparser::utils::utils::Utils::assert_not_null(encoding)?);
	}

	pub fn provider(file: &File) -> Provider {
		return Providers::provider(&crate::com::github::javaparser::utils::utils::Utils::assert_not_null(file)?, crate::com::github::javaparser::providers::UTF8);
	}

	pub fn provider(path: &Path, encoding: &Charset) -> Provider {
		return Providers::provider(&Files::newInputStream(&crate::com::github::javaparser::utils::utils::Utils::assert_not_null(path)?), &crate::com::github::javaparser::utils::utils::Utils::assert_not_null(encoding)?)?;
	}

	pub fn provider(path: &Path) -> Provider {
		return Providers::provider(&crate::com::github::javaparser::utils::utils::Utils::assert_not_null(path)?, crate::com::github::javaparser::providers::UTF8)?;
	}

	pub fn provider(source: &String) -> Provider {
		return StringProvider::new(&crate::com::github::javaparser::utils::utils::Utils::assert_not_null(source)?);
	}

	/// Provide a Provider from the resource found in class loader with the provided encoding.<br> As resource is
	/// accessed through a class loader, a leading "/" is not allowed in pathToResource
	pub fn resource_provider(class_loader: &ClassLoader, path_to_resource: &String, encoding: &Charset) -> Provider {
		let resource_as_stream: InputStream = class_loader.getResourceAsStream(path_to_resource);
		if resource_as_stream == null {
			return Err(IOException::new("Cannot find " + path_to_resource));
		}
		return Providers::provider(resource_as_stream, encoding)?;
	}

	/// Provide a Provider from the resource found in the current class loader with the provided encoding.<br> As
	/// resource is accessed through a class loader, a leading "/" is not allowed in pathToResource
	pub fn resource_provider(path_to_resource: &String, encoding: &Charset) -> Provider {
		let class_loader: ClassLoader = java::lang::class_of::<Provider>().getClassLoader();
		return Providers::resource_provider(class_loader, path_to_resource, encoding)?;
	}

	/// Provide a Provider from the resource found in the current class loader with UTF-8 encoding.<br> As resource is
	/// accessed through a class loader, a leading "/" is not allowed in pathToResource
	pub fn resource_provider(path_to_resource: &String) -> Provider {
		return Providers::resource_provider(path_to_resource, crate::com::github::javaparser::providers::UTF8)?;
	}
}

pub static UTF8: Charset = Charset::forName("utf-8");