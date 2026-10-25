use crate::com::github::javaparser::utils::Utils::assertNotNull;
use java::io;
use java::nio::charset::Charset;
use java::nio::file::Files;
use java::nio::file::Path;

/// Factory for providers of source code for JavaParser. Providers that have no parameter for encoding but need it will
/// use UTF-8.
pub struct Providers;

impl Providers {
	pub static UTF8: /* Java */ java::nio::charset::Charset /**/ = Charset::forName("utf-8");

	fn new() -> com::github::javaparser::providers::Providers {}

	pub fn provider(reader: &/* Java */ java::io::Reader /**/) -> com::github::javaparser::provider::Provider {
		return StreamProvider::new(&com::github::javaparser::utils::utils::Utils::assert_not_null(reader)?);
	}

	pub fn provider(input: &/* Java */ java::io::InputStream /**/, encoding: &/* Java */ java::nio::charset::Charset /**/) -> com::github::javaparser::provider::Provider {
		com::github::javaparser::utils::utils::Utils::assert_not_null(input)?;
		com::github::javaparser::utils::utils::Utils::assert_not_null(encoding)?;
		let r0 = 'try0: {
			return StreamProvider::new(input, &encoding.name());
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ IOException) => {
				// and that's a fundamental problem, so runtime exception.
				break 'try0 Err(RuntimeException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return StreamProvider::new(input, &encoding.name());
			}
		}
	}

	pub fn provider(input: &/* Java */ java::io::InputStream /**/) -> com::github::javaparser::provider::Provider {
		return com::github::javaparser::providers::Providers::provider(input, self.UTF8)?;
	}

	pub fn provider(file: &/* Java */ java::io::File /**/, encoding: &/* Java */ java::nio::charset::Charset /**/) -> com::github::javaparser::provider::Provider {
		return com::github::javaparser::providers::Providers::provider(FileInputStream::new(&com::github::javaparser::utils::utils::Utils::assert_not_null(file)?), &com::github::javaparser::utils::utils::Utils::assert_not_null(encoding)?)?;
	}

	pub fn provider(file: &/* Java */ java::io::File /**/) -> com::github::javaparser::provider::Provider {
		return com::github::javaparser::providers::Providers::provider(&com::github::javaparser::utils::utils::Utils::assert_not_null(file)?, self.UTF8)?;
	}

	pub fn provider(path: &/* Java */ java::nio::file::Path /**/, encoding: &/* Java */ java::nio::charset::Charset /**/) -> com::github::javaparser::provider::Provider {
		return com::github::javaparser::providers::Providers::provider(&Files::newInputStream(&com::github::javaparser::utils::utils::Utils::assert_not_null(path)?), &com::github::javaparser::utils::utils::Utils::assert_not_null(encoding)?)?;
	}

	pub fn provider(path: &/* Java */ java::nio::file::Path /**/) -> com::github::javaparser::provider::Provider {
		return com::github::javaparser::providers::Providers::provider(&com::github::javaparser::utils::utils::Utils::assert_not_null(path)?, self.UTF8)?;
	}

	pub fn provider(source: String) -> com::github::javaparser::provider::Provider {
		return StringProvider::new(&com::github::javaparser::utils::utils::Utils::assert_not_null(source)?);
	}

	/// Provide a Provider from the resource found in class loader with the provided encoding.<br> As resource is
	/// accessed through a class loader, a leading "/" is not allowed in pathToResource
	pub fn resource_provider(class_loader: &/* Java */ java::lang::ClassLoader /**/, path_to_resource: String, encoding: &/* Java */ java::nio::charset::Charset /**/) -> com::github::javaparser::provider::Provider {
		let resource_as_stream: InputStream = class_loader.getResourceAsStream(path_to_resource);
		if resource_as_stream == null {
			return Err(IOException::new(format!("Cannot find {path_to_resource}")));
		}
		return com::github::javaparser::providers::Providers::provider(resource_as_stream, encoding)?;
	}

	/// Provide a Provider from the resource found in the current class loader with the provided encoding.<br> As
	/// resource is accessed through a class loader, a leading "/" is not allowed in pathToResource
	pub fn resource_provider(path_to_resource: String, encoding: &/* Java */ java::nio::charset::Charset /**/) -> com::github::javaparser::provider::Provider {
		let class_loader: ClassLoader = Provider.class.getClassLoader();
		return com::github::javaparser::providers::Providers::resource_provider(class_loader, path_to_resource, encoding)?;
	}

	/// Provide a Provider from the resource found in the current class loader with UTF-8 encoding.<br> As resource is
	/// accessed through a class loader, a leading "/" is not allowed in pathToResource
	pub fn resource_provider(path_to_resource: String) -> com::github::javaparser::provider::Provider {
		return com::github::javaparser::providers::Providers::resource_provider(path_to_resource, self.UTF8)?;
	}
}