import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.StaticJavaParser;
import java2rust.Diagnostics;
import java2rust.JavaTranspiler;
import org.junit.jupiter.api.Test;

import java.nio.file.Files;
import java.nio.file.Path;

import static org.junit.jupiter.api.Assertions.*;

public class ImportPackageTest {

	// Field initializers remain on the struct fields. Imported JDK types use their imported names,
	// with type parameters dropped (a generics gap); `List::of` /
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
			use crate::com::example::*;
			use java::util::List;
			use java::io::StringWriter;

			pub struct A {
				l: List = List::of("a"),
				w: StringWriter = StringWriter::new(),
			}
			""");
	}

	@Test
	public void canShortenTypesMadeVisibleByPackageAndImports() {
		Java2Rust.assertConversion(
			"""
				package com.example;

				import java.util.List;

				public class A {
					List<String> names;
					String value;
					java.util.Date date;
				}
			""", """
			use crate::com::example::*;
			use java::lang::*;
			use java::util::List;

			pub struct A {
				names: List,
				value: String,
				date: java::util::Date,
			}
			""");
	}

	@Test
	public void keepsExplicitImportsScopedToTheirSourceUnit() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("unit_import_src");
		Path pkg = source.resolve("src/p");
		Files.createDirectories(pkg);
		Files.writeString(
			pkg.resolve("A.java"),
			"package p;\nimport java.util.List;\npublic class A { List values; }\n");
		Files.writeString(
			pkg.resolve("B.java"),
			"package p;\npublic class B { java.util.List values; }\n");
		Path output = source.resolve("out");
		generate(output, source);

		assertEquals(
			"""
				use crate::p::*;
				use java::util::List;
				
				pub struct A {
					values: List,
				}
				""".trim(),
			Files.readString(output.resolve("unit_import_src/src/p/a.rs")).trim());
		assertEquals(
			"""
				use crate::p::*;

				pub struct B {
					values: java::util::List,
				}
				""".trim(),
			Files.readString(output.resolve("unit_import_src/src/p/b.rs")).trim());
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
			use crate::org::apache::*;
			// use javassist::CtClass;  // no such package in this run
			use java::util::List;

			pub struct A;

			impl A {
				fn log(&self, q: &List) {}
			}
			""");
	}

	// An import whose package is not present in the parsed sources stays commented out.
	// Its printed path reflects the source root when the imported package is known.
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
			use crate::org::apache::*;
			use java::lang::*;
			// use org::jspecify::annotations::NonNull;  // no such package in this run

			pub struct A;

			impl A {
				fn log(&self, m: &String) {}
			}
			""");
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
				""".trim(), Files.readString(output.resolve("kw_src/src/lib.rs")).trim());
		assertTrue(
			Files.exists(output.resolve("kw_src/src/type/holder.rs")),
			"expected the module file on disk to keep the unescaped name");

		assertEquals(
			"""
				use crate::other::*;
				use crate::r#type::holder::Holder;
				
				pub struct A {
					h: Holder,
				}
				""".trim(), Files.readString(output.resolve("kw_src/src/other/a.rs")).trim());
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

	// The package wildcard makes sibling source types available by simple name.
	@Test
	public void canUsePackageImportForTypesWithinACrate() throws Exception {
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
			use crate::org::apache::commons::lang3::*;

			pub struct A {
				p: SystemProperties,
			}

			impl A {
				pub fn m(&self, q: &SystemProperties) {}
			}
			""".trim(),
			Files.readString(output.resolve("path_src/src/org/apache/commons/lang3/a.rs")).trim());
	}

	// An explicit import shortens a cross-crate type; a fully qualified, unimported
	// source type keeps the dependency crate root and its registering file module.
	@Test
	public void canCrateNameTypePathsFromAnotherCrate() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("xcrate_src");
		Files.createDirectories(source.resolve("app_src/src/com/app"));
		Files.createDirectories(source.resolve("lib_src/src/org/other"));
		Files.writeString(
			source.resolve("lib_src/src/org/other/Helper.java"),
			"package org.other;\npublic class Helper {\n\tprivate int y;\n}\n");
		Files.writeString(
			source.resolve("lib_src/src/org/other/Other.java"),
			"package org.other;\npublic class Other {}\n");
		Files.writeString(
			source.resolve("app_src/src/com/app/A.java"),
			"package com.app;\nimport org.other.Helper;\npublic class A {\n\tprivate Helper h;\n\tprivate org.other.Other other;\n}\n");
		Path output = source.resolve("out");
		generate(output, source.resolve("app_src"), source.resolve("lib_src"));

		assertEquals(
			"""
				use crate::com::app::*;
				use lib_src::org::other::helper::Helper;
				
				pub struct A {
					h: Helper,
					other: lib_src::org::other::other::Other,
				}
				""".trim(), Files.readString(output.resolve("app_src/src/com/app/a.rs")).trim());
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
				use crate::p::*;
				use java::lang::*;

				pub struct A;
				
				impl A {
					pub const COUNT: i32 = 3;
				
					pub fn m(&self, a: &A) {
						if a == crate::SHARED {}
						if crate::NAME == null {}
						if crate::A::COUNT == 3 {}
					}
				}
				
				pub static SHARED: A = null;
				
				pub static NAME: String = "x";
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
				use crate::com::app::*;
				use crate::org::other::helper::Helper;
				
				pub struct A;
				
				impl A {
					pub fn m(&self, h: &Helper) {
						if h == crate::org::other::helper::SHARED {}
						if crate::org::other::helper::NAME == null {}
						if crate::org::other::helper::Helper::COUNT == 3 {}
					}
				}
				""".trim(), Files.readString(output.resolve("static_src/src/com/app/a.rs")).trim());
	}

	// D-PATH from another crate: member paths start at the declaring crate's name, not `crate`.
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
				use crate::com::app::*;
				use lib_src::org::other::helper::Helper;
				
				pub struct A;
				
				impl A {
					pub fn m(&self, h: &Helper) {
						if h == lib_src::org::other::helper::SHARED {}
						if lib_src::org::other::helper::NAME == null {}
						if lib_src::org::other::helper::Helper::COUNT == 3 {}
					}
				}
				""".trim(), Files.readString(output.resolve("app_src/src/com/app/a.rs")).trim());
	}

	// A `use` line has to end where its type is printed: a run makes a module per package
	// directory *and* per `.java` file (cf. JavaTranspiler.addSubItem), so an explicit
	// single-type import ends at its registering file module. A
	// type nested in a class is flattened into that same file module beside its owner (D-T12),
	// so its import names the enclosing class where a package would be and resolves there instead
	// of reporting a missing package; a static member hangs below its type and `import a.b.*;` still
	// stops at the package.
	@Test
	public void canNameAnImportByTheModuleThatPrintsItsType() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("home_src");
		Files.createDirectories(source.resolve("src/com/app/nested"));
		Files.writeString(
			source.resolve("src/com/app/CommandLine.java"), """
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
			source.resolve("src/com/app/Helper.java"), """
				package com.app;
				
				public class Helper {
					public static Helper SHARED = null;
					public int n;
				}
				""");
		Files.writeString(
			source.resolve("src/com/app/nested/Thing.java"), """
				package com.app.nested;
				
				public class Thing {
					public int x;
				}
				""");
		Files.writeString(
			source.resolve("src/com/app/A.java"), """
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
				use crate::com::app::*;
				use crate::com::app::command_line::Model;
				use crate::com::app::command_line::Spec;
				use crate::com::app::helper::Helper::SHARED;
				use crate::com::app::helper::Helper::*;
				use crate::com::app::nested::*;
				
				pub struct A;
				
				impl A {
					pub fn z(&self, m: &Model, s: &Spec, t: &Thing) {}
				}
				""".trim(), Files.readString(output.resolve("home_src/src/com/app/a.rs")).trim());
		// The generated package and flattened nested types resolve without missing-package diagnostics.
		String log = Files.readString(output.resolve(Diagnostics.LOG_FILE));
		assertFalse(log.contains("no package"), "expected no missing-package report: " + log);
	}

	// With no registered type, the import falls back to its package path. The path may still
	// name a type missing from this run, which {@link NameRegistry} cannot invent.
	@Test
	public void canFallBackToPackageLevelForAnUnregisteredType() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("fallback_src");
		Files.createDirectories(source.resolve("src/com/app"));
		Files.writeString(
			source.resolve("src/com/app/A.java"), """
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
				use crate::com::app::*;
				use crate::com::app::Missing;
				
				pub struct A {
					x: i32,
				}
				""".trim(),
			Files.readString(output.resolve("fallback_src/src/com/app/a.rs")).trim());
	}
}
