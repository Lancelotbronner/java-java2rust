import java.nio.file.Files;
import java.nio.file.Path;

import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.StaticJavaParser;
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

	// A Java package may be named after a Rust keyword (`type` is a legal Java
	// identifier): every printed module path must escape the collision as `r#type`
	// — the parent’s `mod` declaration, an imported name, a type path — while the
	// module file on disk keeps the bare name, because `mod r#type;` reads `type.rs`.
	// The import keeps the package-level path shape of the import model; only
	// its keyword segment is escaped.
	@Test
	public void canEscapeKeywordModuleNames() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("kw_src");
		Files.createDirectories(source.resolve("src/type"));
		Files.createDirectories(source.resolve("src/other"));
		Files.writeString(
			source.resolve("src/type/Holder.java"),
			"package type;\npublic class Holder {\n\tpublic int value;\n}\n");
		Files.writeString(
			source.resolve("src/other/A.java"),
			"package other;\nimport type.Holder;\npublic class A {\n\tprivate Holder h;\n}\n");
		Path output = source.resolve("out");
		generate(output, source);
		
		assertEquals(
			"""
				pub mod other;
				pub mod r#type;
				""".trim(),
			Files.readString(output.resolve("kw_src/src/lib.rs")).trim());
		assertTrue(
			Files.exists(output.resolve("kw_src/src/type/holder.rs")),
			"expected the module file on disk to keep the unescaped name");
		
		assertEquals(
			"""
				use crate::r#type::Holder;
				
				pub struct A {
					h: crate::r#type::holder::Holder,
				}
				""".trim(),
			Files.readString(output.resolve("kw_src/src/other/a.rs")).trim());
	}

	// D-PATH: a printed type path is crate-rooted — `crate::` followed by the module
	// path from the crate root — so a nested Java package cannot drop the crate segment
	// (it used to print `org::apache::commons::lang3::…`, which resolves nowhere).
	@Test
	public void canCrateRootTypePathsWithinACrate() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("path_src");
		Files.createDirectories(source.resolve("src/org/apache/commons/lang3"));
		Path deep = source.resolve("src/org/apache/commons/lang3");
		Files.writeString(
			deep.resolve("A.java"),
			"package org.apache.commons.lang3;\npublic class A {\n\tprivate SystemProperties p;\n\n\tpublic void m(SystemProperties q) {}\n}\n");
		Files.writeString(
			deep.resolve("SystemProperties.java"),
			"package org.apache.commons.lang3;\npublic class SystemProperties {\n\tprivate int x;\n}\n");
		Path output = source.resolve("out");
		generate(output, source);

		// The `.trim()` on both sides: a text block keeps the newline that
		// ends before its closing delimiter.
		assertEquals(
			"""
				pub struct A {
					p: crate::org::apache::commons::lang3::system_properties::SystemProperties,
				}

				impl A {
					pub fn m(&self, q: &crate::org::apache::commons::lang3::system_properties::SystemProperties) {}
				}
				""".trim(),
			Files.readString(output.resolve("path_src/src/org/apache/commons/lang3/a.rs")).trim());
	}

	// D-PATH: from another crate the same type is rooted at that crate’s name, the
	// way RustImport already spells a cross-crate `use` statement.
	@Test
	public void canCrateNameTypePathsFromAnotherCrate() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("xcrate_src");
		Files.createDirectories(source.resolve("app_src/src/com/app"));
		Files.createDirectories(source.resolve("lib_src/src/org/other"));
		Files.writeString(
			source.resolve("lib_src/src/org/other/Helper.java"),
			"package org.other;\npublic class Helper {\n\tprivate int y;\n}\n");
		Files.writeString(
			source.resolve("app_src/src/com/app/A.java"),
			"package com.app;\nimport org.other.Helper;\npublic class A {\n\tprivate Helper h;\n}\n");
		Path output = source.resolve("out");
		generate(output, source.resolve("app_src"), source.resolve("lib_src"));

		assertEquals(
			"""
				use lib_src::org::other::Helper;

				pub struct A {
					h: lib_src::org::other::helper::Helper,
				}
				""".trim(),
			Files.readString(output.resolve("app_src/src/com/app/a.rs")).trim());
	}

	/// Runs the pipeline over source directories, with the symbol resolver configured
	/// the way {@link JavaTranspiler.transpile} does it for a single snippet.
	private static void generate(Path output, Path... crates) throws Exception {
		JavaTranspiler transpiler = new JavaTranspiler();
		ParserConfiguration config = new ParserConfiguration();
		config.setLanguageLevel(ParserConfiguration.LanguageLevel.JAVA_25);
		config.setSymbolResolver(transpiler.solver);
		StaticJavaParser.setConfiguration(config);
		for (Path crate : crates)
			transpiler.addSourceDirectory(crate.toFile());
		transpiler.preanalyze();
		transpiler.analyze();
		transpiler.generate(output);
	}
}
