import java.nio.file.Files;
import java.nio.file.Path;

import java2rust.JavaTranspiler;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

public class ImportPackageTest {

	// TODO: the expectation drops the field initializers (E0658 field defaults; a
	// constructor is pending) and restores the type parameter the generator drops
	// (Vec -> Vec<String>). `List::of` / `StringWriter::new()` and the `java::...`
	// paths are unresolved names: the name-mapping design (see Coverage.md).
	@Test
	public void canConvertPackageAndImportsToRust() {
		Java2Rust.assertConversion(
			"""
				package com.example;
				
				import java.util.List;
				import java.io.StringWriter;
				
				public class A {
					List<String> l = List.of("a");
					StringWriter w = new StringWriter();
				}
				""", """
				use java::util::List;
				use java::io::StringWriter;
				
				pub struct A {
					l: Vec<String>,
					w: /* Java */ java::io::StringWriter /**/,
				}""");
	}

	// A Java `package-info.java` source file names a Rust module `package-info`,
	// which is not a valid Rust identifier: it must be sanitized to `package_info`,
	// both in the parent's `mod` declaration and as the module file on disk.
	@Test
	public void canSanitizePackageInfoModuleIdentifier() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("pkginfo_src");
		Files.createDirectories(source.resolve("src/com/example"));
		Files.writeString(
			source.resolve("src/com/example/package-info.java"),
			"package com.example;\n");
		Path output = source.resolve("out");

		JavaTranspiler transpiler = new JavaTranspiler();
		transpiler.addSourceDirectory(source.toFile());
		transpiler.preanalyze();
		transpiler.analyze();
		transpiler.generate(output);

		assertEquals(
			"pub mod package_info;\n",
			Files.readString(output.resolve("pkginfo_src/src/com/example/mod.rs")));
		assertTrue(
			Files.exists(output.resolve("pkginfo_src/src/com/example/package_info.rs")),
			"expected the generated package_info.rs module file");
	}

}
