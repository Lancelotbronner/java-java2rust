import java.nio.file.Files;
import java.nio.file.Path;

import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.StaticJavaParser;
import java2rust.Diagnostics;
import java2rust.JavaTranspiler;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

public class ImportPackageTest {

	// The expectation drops the field initializers: Rust struct fields have no default
	// (error[E0658]) and these classes declare no constructor to carry them. The JDK types
	// print as `java::...` crate paths with
	// their type parameters dropped (a generics gap); `List::of` /
	// `StringWriter::new()` keep the JDK crate model's factory/constructor shapes.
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
					l: java::util::List,
					w: java::io::StringWriter,
				}""");
	}

	// A `use` line may name a crate this run neither generated nor assumes: a `--maven`
	// dependency registered for solving only (no `-sources.jar`) prints no crate, so the import
	// stays as a comment and stderr names the package that is missing. The JDK import beside it
	// survives, because D-JDK assumes the `java`/`javax` crate (cf. TypeMapper.isJdk).
	@Test
	public void canCommentOutAnImportOfACrateThisRunNeverGenerated() {
		Java2Rust.assertConversion(
			"""
				package org.apache;
			
				import javassist.CtClass;
				import java.util.List;
			
				public class A {
					void log(List<String> q) { }
				}
				""", """
				// use javassist::CtClass;  // no such package in this run
				use java::util::List;
			
				pub struct A;
			
				impl A {
					fn log(&self, q: &java::util::List) {}
				}""");
	}

	// An import of a package this run never generated — here commons_lang3-style `org.jspecify`,
	// which the `--maven` list registers as neither sources nor a crate — used to print a live
	// `use` of a module that does not exist on disk. {@link JavaTranspiler.locate} walks up the
	// qualifier chain, so on disk the import matches commons_lang3's `org` and prints
	// `use crate::org::jspecify::annotations::NonNull;` (the corpus has 25 such lines in
	// `rust_package.rs` and friends); the disk-driven test in {@link DiagnosticsTest} pins that
	// shape, while from a string source nothing matches at all and it prints unrooted.
	@Test
	public void canCommentOutAnImportWhosePackageMatchesOnlyShallowly() {
		Java2Rust.assertConversion(
			"""
				package org.apache;
			
				import org.jspecify.annotations.NonNull;
			
				public class A {
					void log(@NonNull String m) { }
				}
				""", """
				// use org::jspecify::annotations::NonNull;  // no such package in this run
			
				pub struct A;
			
				impl A {
					fn log(&self, m: &java::lang::String) {}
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
	// A `use` line names the module its type is printed in, so the escaped segment shows
	// on the same path a body prints.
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
				use crate::r#type::holder::Holder;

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
				use lib_src::org::other::helper::Helper;

				pub struct A {
					h: lib_src::org::other::helper::Helper,
				}
				""".trim(),
			Files.readString(output.resolve("app_src/src/com/app/a.rs")).trim());
	}

	// A static member belongs to its declaring type, so a qualified access prints that type’s D-PATH
	// plus the member: the scope expression is never printed, because printing both put the
	// crate root in the middle of a path (`A::crate::A::SHARED`), which resolves
	// nowhere. The registry lookup used the member’s own type as its key, so only the self-typed
	// static below reached it; the other two printed a bare `A::NAME`.
	// D-CONST decides how far the path goes: `COUNT` is a compile-time constant, so it is a `const`
	// inside the item's `impl` block and keeps the type segment, while `SHARED` and `NAME` are
	// printed as module-level `static`s beside the item - their member path ends at the module.
	@Test
	public void canPrintAStaticMemberThroughItsDeclaringType() throws Exception {
		Java2Rust.assertConversion(
			"""
				package p;

				public class A {
					public static A SHARED = null;
					public static String NAME = "x";
					public static final int COUNT = 3;

					public void m(A a) {
						if (a == A.SHARED) {}
						if (A.NAME == null) {}
						if (A.COUNT == 3) {}
					}
				}
				""", """
				pub struct A;

				impl A {
					pub const COUNT: i32 = 3;

					pub fn m(&self, a: &crate::A) {
						if a == crate::SHARED {}
						if crate::NAME == null {}
						if crate::A::COUNT == 3 {}
					}
				}

				pub static SHARED: crate::A = null;

				pub static NAME: java::lang::String = "x";
				""");
	}

	// D-PATH inside the declaring crate: rooted at `crate` plus that module path,
	// whichever module the access sits in.
	// D-CONST decides how far the path goes: `COUNT` is a compile-time constant, so it is a `const`
	// inside the item's `impl` block and keeps the type segment, while `SHARED` and `NAME` are
	// printed as module-level `static`s beside the item - their member path ends at the module.
	@Test
	public void canPrintAStaticMemberOfAnotherModuleInTheSameCrate() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("static_src");
		Files.createDirectories(source.resolve("src/org/other"));
		Files.createDirectories(source.resolve("src/com/app"));
		Files.writeString(
			source.resolve("src/org/other/Helper.java"),
			"package org.other;\npublic class Helper {\n\tpublic static Helper SHARED = null;\n\tpublic static String NAME = \"x\";\n\tpublic static final int COUNT = 3;\n}\n");
		Files.writeString(
			source.resolve("src/com/app/A.java"),
			"package com.app;\nimport org.other.Helper;\npublic class A {\n\tpublic void m(Helper h) {\n\t\tif (h == Helper.SHARED) {}\n\t\tif (Helper.NAME == null) {}\n\t\tif (Helper.COUNT == 3) {}\n\t}\n}\n");
		Path output = source.resolve("out");
		generate(output, source);

		assertEquals(
			"""
				use crate::org::other::helper::Helper;

				pub struct A;

				impl A {
					pub fn m(&self, h: &crate::org::other::helper::Helper) {
						if h == crate::org::other::helper::SHARED {}
						if crate::org::other::helper::NAME == null {}
						if crate::org::other::helper::Helper::COUNT == 3 {}
					}
				}
				""".trim(),
			Files.readString(output.resolve("static_src/src/com/app/a.rs")).trim());
	}

	// D-PATH from another crate: that member path is rooted at the declaring crate’s name,
	// not at `crate` — the root a static’s registered name used to keep.
	// D-CONST decides how far the path goes: `COUNT` is a compile-time constant, so it is a `const`
	// inside the item's `impl` block and keeps the type segment, while `SHARED` and `NAME` are
	// printed as module-level `static`s beside the item - their member path ends at the module.
	@Test
	public void canPrintAStaticMemberOfAnotherCrateRootedAtThatCrate() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("xstatic_src");
		Files.createDirectories(source.resolve("app_src/src/com/app"));
		Files.createDirectories(source.resolve("lib_src/src/org/other"));
		Files.writeString(
			source.resolve("lib_src/src/org/other/Helper.java"),
			"package org.other;\npublic class Helper {\n\tpublic static Helper SHARED = null;\n\tpublic static String NAME = \"x\";\n\tpublic static final int COUNT = 3;\n}\n");
		Files.writeString(
			source.resolve("app_src/src/com/app/A.java"),
			"package com.app;\nimport org.other.Helper;\npublic class A {\n\tpublic void m(Helper h) {\n\t\tif (h == Helper.SHARED) {}\n\t\tif (Helper.NAME == null) {}\n\t\tif (Helper.COUNT == 3) {}\n\t}\n}\n");
		Path output = source.resolve("out");
		generate(output, source.resolve("app_src"), source.resolve("lib_src"));

		assertEquals(
			"""
				use lib_src::org::other::helper::Helper;

				pub struct A;

				impl A {
					pub fn m(&self, h: &lib_src::org::other::helper::Helper) {
						if h == lib_src::org::other::helper::SHARED {}
						if lib_src::org::other::helper::NAME == null {}
						if lib_src::org::other::helper::Helper::COUNT == 3 {}
					}
				}
				""".trim(),
			Files.readString(output.resolve("app_src/src/com/app/a.rs")).trim());
	}

	// A `use` line has to end where its type is printed: a run makes a module per package
	// directory *and* per `.java` file (cf. JavaTranspiler.addSubItem), so a package
	// has no type of its own while a body already reaches the type through NameRegistry. A
	// type nested in a class is flattened into that same file module beside its owner (D-T12),
	// so its import names the enclosing class where a package would be and resolves there instead
	// of reporting a missing package; a static member hangs below its type and `import a.b.*;` still
	// stops at the package.
	@Test
	public void canNameAnImportByTheModuleThatPrintsItsType() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("home_src");
		Files.createDirectories(source.resolve("src/com/app/nested"));
		Files.writeString(
			source.resolve("src/com/app/CommandLine.java"),
			"""
				package com.app;
				
				public class CommandLine {
					private Model m;
					
					public class Model {
						private Spec s;
						
						public class Spec {
							private int x;
						}
					}
				}
				""");
		Files.writeString(
			source.resolve("src/com/app/Helper.java"),
			"""
				package com.app;
				
				public class Helper {
					public static Helper SHARED = null;
					public int n;
				}
				""");
		Files.writeString(
			source.resolve("src/com/app/nested/Thing.java"),
			"""
				package com.app.nested;
				
				public class Thing {
					public int x;
				}
				""");
		Files.writeString(
			source.resolve("src/com/app/A.java"),
			"""
				package com.app;
				
				import com.app.CommandLine.Model;
				import com.app.CommandLine.Model.Spec;
				import static com.app.Helper.SHARED;
				import static com.app.Helper.*;
				import com.app.nested.*;
				
				public class A {
					public void z(Model m, Spec s, Thing t) { }
				}
				""");
		Path output = source.resolve("out");
		generate(output, source);

		assertEquals(
			"""
				use crate::com::app::command_line::Model;
				use crate::com::app::command_line::Spec;
				use crate::com::app::helper::Helper::SHARED;
				use crate::com::app::helper::Helper::*;
				use crate::com::app::nested;
				
				pub struct A;
				
				impl A {
					pub fn z(&self, m: &crate::com::app::command_line::Model, s: &crate::com::app::command_line::Spec, t: &crate::com::app::nested::thing::Thing) {}
				}
				""".trim(),
			Files.readString(output.resolve("home_src/src/com/app/a.rs")).trim());
		// The nested imports used to be commented out with `no package
		// com.app.command_line.model in this run`.
		String log = Files.readString(output.resolve(Diagnostics.LOG_FILE));
		assertTrue(!log.contains("no package"), "expected no missing-package report: " + log);
	}

	// Nothing of that name is registered when the run never parsed the type, so the import
	// keeps its own segments, D-PATH rooted at the package that is on disk — the shape before
	// the type lookup. It still names a module that declares no type: that gap is a type this
	// run does not have, which {@link NameRegistry} cannot invent.
	@Test
	public void canFallBackToPackageLevelForAnUnregisteredType() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("fallback_src");
		Files.createDirectories(source.resolve("src/com/app"));
		Files.writeString(
			source.resolve("src/com/app/A.java"),
			"""
				package com.app;
				
				import com.app.Missing;
				
				public class A {
					public int x;
				}
				""");
		Path output = source.resolve("out");
		generate(output, source);

		assertEquals(
			"""
				use crate::com::app::Missing;
				
				pub struct A {
					x: i32,
				}
				""".trim(),
			Files.readString(output.resolve("fallback_src/src/com/app/a.rs")).trim());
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
