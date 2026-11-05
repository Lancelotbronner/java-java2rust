import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;

import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.StaticJavaParser;
import com.github.javaparser.resolution.MethodAmbiguityException;
import com.github.javaparser.resolution.UnsolvedSymbolException;
import java2rust.Diagnostics;
import java2rust.JavaTranspiler;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

public class DiagnosticsTest {

	// Every diagnostic printed to stderr while running the pipeline must also be
	// persisted in an `stderr.log` written next to the generated crates.
	@Test
	public void diagnosticsArePersistedWithGeneratedSources() throws Exception {
		ByteArrayOutputStream printed = new ByteArrayOutputStream();
		String persisted =
			logOf(
				Files.createTempDirectory("j2r").resolve("diag_src"),
				"package a;\npublic class A { UnknownType f; }\n",
				printed);
		assertTrue(
			persisted.contains("Couldn't describe type"),
			"expected the unresolvable field type in " + persisted);
		for (String line : printed.toString().split("\n"))
			if (!line.isBlank())
				assertTrue(
					persisted.contains(line),
					"stderr output not persisted in stderr.log: " + line);
	}
	// {@link JavaTranspiler.locate} walks up the qualifier chain, so an import of a package this
	// run never generated still matches a shallow package of the crate being printed: the use line
	// has to stay a comment — its module path is not on disk — and stderr has to name the package
	// that is missing.
	@Test
	public void useOfAPackageThisRunNeverGeneratedIsReported() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("use_src");
		String log =
			logOf(
				source,
				"package a;\n\nimport a.bogus.C;\n\npublic class A { }\n",
				new ByteArrayOutputStream());
		assertTrue(
			log.contains("no package a.bogus in this run"),
			"expected the missing package in " + log);
		String printed =
			Files.readString(source.resolve("out/use_src/src/a/a.rs"));
		assertTrue(
			printed.contains("// use a::bogus::C;  // no such package in this run"),
			"expected the use line to stay a comment");
	}
	// A static initializer block has no Rust equivalent: the run has to say so on stderr
	// rather than stay silent about the writes it cannot express, and the translated body
	// has to stay a comment in the crate rather than print as live Java.
	@Test
	public void anInitializerBlockIsReportedAndCommentedOut() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("init_src");
		String log =
			logOf(
				source,
				"package a;\npublic class A { static int f; static { f = 1; } }\n",
				new ByteArrayOutputStream());
		assertTrue(
			log.contains("A static initializer block: Rust has no equivalent"),
			"expected the initializer block in " + log);
		String printed =
			Files.readString(source.resolve("out/init_src/src/a/a.rs"));
		assertTrue(
			printed.contains("// init {  // Rust has no static initializer"),
			"expected the initializer block to stay a comment in " + printed);
	}

	/// Writes `java` to `<source>/src/a/A.java` and runs the whole pipeline over
	/// it, returning the log written into `stderr.log` beside the generated crates
	/// in `<source>/out`; the run's stderr is captured into `printed` so a test
	/// can compare the two.
	private static String logOf(
			final Path source,
			final String java,
			final ByteArrayOutputStream printed) throws Exception {
		Files.createDirectories(source.resolve("src/a"));
		Files.writeString(source.resolve("src/a/A.java"), java);
		Path output = source.resolve("out");

		JavaTranspiler transpiler = new JavaTranspiler();
		ParserConfiguration config = new ParserConfiguration();
		config.setLanguageLevel(ParserConfiguration.LanguageLevel.JAVA_25);
		config.setSymbolResolver(transpiler.solver);
		StaticJavaParser.setConfiguration(config);
		PrintStream original = System.err;
		try {
			System.setErr(new PrintStream(printed));
			transpiler.addSourceDirectory(source.toFile());
			transpiler.preanalyze();
			transpiler.analyze();
			transpiler.generate(output);
		} finally {
			System.setErr(original);
		}
		return Files.readString(output.resolve(Diagnostics.LOG_FILE));
	}

	// javaparser's resolution exceptions embed whole node dumps, so one diagnostic
	// can span hundreds of lines. A diagnostic is recorded as a single line: runs
	// of whitespace (including the dump's newlines) collapse to one space.
	@Test
	public void diagnosticsCollapseEachMessageToOneLine() {
		Diagnostics diagnostics = new Diagnostics();
		diagnostics.errorEveryTime("Unsolved symbol in\n\tfoo(1, 2)\n   : foo\n\t\t<dump>\n");
		assertEquals("Unsolved symbol in foo(1, 2) : foo <dump>\n", diagnostics.log());
	}

	// A message longer than the limit is cut at it and marked with an ellipsis, so
	// a node dump can never bloat the log past a bounded per-diagnostic size.
	@Test
	public void diagnosticsCutMessagesAtTheLimit() {
		Diagnostics diagnostics = new Diagnostics();
		diagnostics.error("x".repeat(Diagnostics.MESSAGE_LIMIT + 40));
		assertEquals("x".repeat(Diagnostics.MESSAGE_LIMIT) + "…\n", diagnostics.log());
	}

	// Two dumps that differ only past the cut are the same problem: printed every
	// time by `errorEveryTime`, but stored once, so the log keeps one line for
	// the construct rather than one per occurrence.
	@Test
	public void diagnosticsCollapseDumpVariants() {
		Diagnostics diagnostics = new Diagnostics();
		String head = "Ambiguous method call: cannot find a most applicable method: " + "a".repeat(Diagnostics.MESSAGE_LIMIT);
		diagnostics.errorEveryTime(head + "first tail");
		diagnostics.errorEveryTime(head + "second tail");
		assertEquals(1, diagnostics.log().split("\n").length);
	}

	// A unit read from a Maven -sources.jar has no path a reader can open, so the log
	// names the jar's own file and the entry inside it: the ~/.m2/repository/<group path>/
	// <artifact>/<version>/ prefix states nothing actionable and pushes the message off the line.
	@Test
	public void diagnosticsNameAJarEntryRelativeToItsSourcesJar() throws Exception {
		Path dir = Files.createTempDirectory("j2r");
		Path zip = dir.resolve("probe-1.0-sources.jar");
		String java = """
			package a;
			
			public class A {
				void m() { missingCall(); }
			}
			""";
		try (ZipOutputStream entries = new ZipOutputStream(Files.newOutputStream(zip))) {
			entries.putNextEntry(new ZipEntry("a/A.java"));
			entries.write(java.getBytes());
		}
	
		JavaTranspiler transpiler = new JavaTranspiler();
		ParserConfiguration config = new ParserConfiguration();
		config.setLanguageLevel(ParserConfiguration.LanguageLevel.JAVA_25);
		config.setSymbolResolver(transpiler.solver);
		StaticJavaParser.setConfiguration(config);
		transpiler.addSourceZip("probe:probe:1.0", "probe", zip);
	
		Path output = dir.resolve("out");
		PrintStream original = System.err;
		try {
			System.setErr(new PrintStream(new ByteArrayOutputStream()));
			transpiler.preanalyze();
			transpiler.analyze();
			transpiler.generate(output);
		} finally {
			System.setErr(original);
		}
	
		String log = Files.readString(output.resolve(Diagnostics.LOG_FILE));
		assertTrue(
			log.contains("probe-1.0-sources.jar/a/A.java:4:13 in A#m: "),
			"expected the jar entry named by its own file in " + log);
		assertTrue(
			!log.contains(dir.toString()),
			"expected the repository directory itself not to be printed in " + log);
	}
	// One unit can match two roots — a sources jar sitting inside a `--sources`
	// directory — and the longer match must win: the jar's name is what identifies
	// the dependency, so the entry may not be printed against the directory that merely
	// holds the jar.
	@Test
	public void diagnosticsPreferTheLongestMatchingRoot() throws Exception {
		Path dir = Files.createTempDirectory("j2r");
		Path zip = dir.resolve("probe-1.0-sources.jar");
		String java = """
			package a;

			public class A {
				void m() { missingCall(); }
			}
			"""
			;
		try (ZipOutputStream entries = new ZipOutputStream(Files.newOutputStream(zip))) {
			entries.putNextEntry(new ZipEntry("a/A.java"));
			entries.write(java.getBytes());
		}
		Files.createDirectories(dir.resolve("src/a"));
		Files.writeString(dir.resolve("src/a/B.java"), java.replace("class A", "class B"));

		JavaTranspiler transpiler = new JavaTranspiler();
		ParserConfiguration config = new ParserConfiguration();
		config.setLanguageLevel(ParserConfiguration.LanguageLevel.JAVA_25);
		config.setSymbolResolver(transpiler.solver);
		StaticJavaParser.setConfiguration(config);
		transpiler.addSourceZip("probe:probe:1.0", "probe", zip);
		transpiler.addSourceDirectory(dir.toFile());

		Path output = dir.resolve("out");
		PrintStream original = System.err;
		try {
			System.setErr(new PrintStream(new ByteArrayOutputStream()));
			transpiler.preanalyze();
			transpiler.analyze();
			transpiler.generate(output);
		} finally {
			System.setErr(original);
		}

		String log = Files.readString(output.resolve(Diagnostics.LOG_FILE));
		assertTrue(
			log.contains("probe-1.0-sources.jar/a/A.java:4:13 in A#m: "),
			"expected the jar entry against the jar that holds it in " + log);
		assertTrue(
			log.contains("src/a/B.java:4:13 in B#m: "),
			"expected the plain unit against its sources directory in " + log);
	}
	// A diagnostic about a printed construct says where it came from: the unit's
	// path, the node's line and column, and the declaration being printed, so it
	// can be read against the source rather than against the visitor that caught
	// the exception. The path is relative to the `--sources` directory it was read
	// from: the full user path says nothing a reader can act on and pushes the
	// message off the line (see {@link Diagnostics.sourceRoot}).
	@Test
	public void diagnosticsPointAtTheOffendingNode() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("pos_src");
		String java = """
			package a;

			public class A {
				UnknownType f;
				void m() { missingCall(); }
			}
			""";
		String log = logOf(source, java, new ByteArrayOutputStream());

		assertTrue(
			log.contains("src/a/A.java:4:2 in A: "),
			"expected the field type's path relative to its sources directory in " + log);
		assertTrue(
			log.contains("src/a/A.java:5:13 in A#m: "),
			"expected the unresolved call's position and enclosing method in " + log);
		assertTrue(
			!log.contains(source.toString()),
			"expected the sources directory itself not to be printed in " + log);
	}

	// The solver converts a static field's type recursively and throws when the type or
	// one of its arguments is unknown. `StaticInfo.analyze` called it outside any catch,
	// so the whole run died with a JVM stack trace and no log at all: analyze() aborted,
	// generate() and the log never ran. It is now a diagnostic naming the field, the
	// field falls back to the type as printed from the AST, and the crate is generated.
	@Test
	public void anUnresolvableStaticFieldTypeIsReportedNotFatal() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("static_src");
		String java = """
			package a;

			public class A {
				static Map<String, Missing> m = null;
			}
			"""
		;
		String log = logOf(source, java, new ByteArrayOutputStream());

		assertTrue(
			log.contains("src/a/A.java:4:30 in A: Cannot resolve the declared type of this static field"),
			"expected the static field and its failed type in " + log);
		long generated =
			Files.walk(source.resolve("out")).filter((Path entry) -> entry.toString().endsWith("/a/a.rs")).count();
		assertEquals(1, (int) generated, "expected the unit to be generated: " + log);
	}

	// Both phases resolve every call; only the printer reports one the solver cannot resolve
	// (D-DET): mid-preanalysis this run's own members are still being registered, so a call of a
	// member declared below its caller cannot be judged there, and javaparser's own answer for
	// an overloaded call walks identity hashes and moves between launches. `error` still
	// deduplicates by its printed form, so an unresolvable call keeps one line in the log.
	@Test
	public void anUnresolvableCallIsReportedOnce() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("call_src");
		String java = """
			public class A {
				void m() {
					missingCall(1);
				}
			}
		"""
		;
		String log = logOf(source, java, new ByteArrayOutputStream());
		int reported = 0;
		for (String line : log.split("\n"))
			if (line.contains("this call of 'missingCall'"))
				reported++;
		assertEquals(1, reported, "expected one line for the failing call: " + log);
		assertTrue(log.contains("Cannot resolve this call of 'missingCall' (1 argument(s))"), log);
	}

	// javaparser keeps a method reference's left-hand side in a ClassOrInterfaceType, so
	// `s::toString` stores the *expression* `s` there and the solver can only fail to find
	// a type for it. The printer falls back to the source form, which prints the reference
	// as written — already valid Rust — so the failed type lookup is noise, not a gap.
	@Test
	public void aMethodReferenceQualifierIsNotReportedAsAType() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("ref_src");
		String java = """
			package a;

			public class A {
				void m(String s) {
					run(s::toString);
				}
				void run(Object r) { }
			}
			"""
		;
		String log = logOf(source, java, new ByteArrayOutputStream());
		assertTrue(
			!log.contains("Cannot resolve this type"),
			"expected no failed type for the method reference's qualifier: " + log);
	}

	// `if (o instanceof String s)` binds a pattern variable, and javaparser resolves a
	// use of it to a kind of declaration the printer has no branch for: the fallthrough
	// reported the *type* (`ReferenceType{…String…}`) and no kind at all, one line per
	// use. The binding has nowhere to live in the printed type-only test, so the use prints
	// bare like a local and the failed lookup is not reported per use.
	@Test
	public void anInstanceOfPatternBindingPrintsWithoutADiagnostic() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("pattern_src");
		String java = """
			package a;

			public class A {
				void m(Object o) {
					if (o instanceof String s) {
						System.out.println(s.length());
					}
				}
			}
			"""
		;
		String log = logOf(source, java, new ByteArrayOutputStream());
		assertTrue(
			!log.contains("declaration the printer does not handle"),
			"expected no report for the pattern binding: " + log);
	}

	// javaparser puts the unsolved symbol at the end of a message that starts with
	// the whole expression it failed in, so the decisive name is the part a cut
	// drops: the reason reorders it to the front.
	@Test
	public void diagnosticsLeadWithTheUnsolvedSymbol() {
		String reason = Diagnostics.reason(
			new UnsolvedSymbolException("foo", "a".repeat(Diagnostics.MESSAGE_LIMIT)));
		assertTrue(reason.startsWith("'foo'"), reason);
	}

	// A call whose overloads cannot be told apart is reported as an ambiguity,
	// not as a dump of every candidate's javacard and body.
	@Test
	public void diagnosticsCallAnAmbiguityAnAmbiguity() {
		String reason = Diagnostics.reason(
			new MethodAmbiguityException("a".repeat(Diagnostics.MESSAGE_LIMIT)));
		assertTrue(reason.contains("overload"), reason);
	}

	// A throwable without a message says what it is instead of the message coming
	// out as "null"; one with a message keeps it verbatim.
	@Test
	public void diagnosticsLabelAThrowableWithoutAMessage() {
		assertEquals(
			"NullPointerException with no message",
				Diagnostics.reason(new NullPointerException()));
		// The class also leads a message: which throwable fired is the clue that separates
		// "the solver refused this step" from "the solver found no such name".
		assertEquals("IllegalStateException: bad state", Diagnostics.reason(new IllegalStateException("bad state")));
	}

	// javaparser's context classes throw with a qualified name as the whole message — a declaration's
	// identity dump (`ContextHelper:52`) or a `getClass().getCanonicalName()` (`MethodCallExprContext:646`):
	// the only thing either states is the kind the solver could not use, so the reason keeps that kind and
	// drops the per-object hash.
	@Test
	public void diagnosticsKeepTheKindOfASolverNameDump() {
		String dump = Diagnostics.reason(new UnsupportedOperationException(
			"com.github.javaparser.symbolsolver.javaparsermodel.declarations"
				+ ".JavaParserAnnotationDeclaration@76ba9e72"));
		assertTrue(dump.contains("JavaParserAnnotationDeclaration"), dump);
		assertTrue(dump.contains("cannot use"), dump);
		assertTrue(!dump.contains("@76ba9e72"), dump);
		String name = Diagnostics.reason(
			new UnsupportedOperationException("com.github.javaparser.resolution.types.ResolvedLambdaConstraintType"));
		assertTrue(name.contains("ResolvedLambdaConstraintType"), name);
	}

	// A failed type lookup keeps the plain `/* Java */` marker in the crate and puts why it
	// stayed unknown on stderr, where the node's position is: javaparser's own sentence — a
	// whole node dump for some failures — must never reach the printed program.
	@Test
	public void aFailedTypeLookupReportsItsReasonNotItsOwnText() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("solver_src");
		String java = """
			package a;

			public class A {
				Foo f;
			}
			"""
		;
		String log = logOf(source, java, new ByteArrayOutputStream());
		assertTrue(
			log.contains("Couldn't describe type 'Foo': 'Foo' is unknown to the symbol solver"),
			"expected the failure kind in " + log);
		String printed = Files.readString(source.resolve("out/solver_src/src/a/a.rs"));
		assertTrue(
			printed.contains("f: /* Java */ Foo,"),
			"expected the marker in the crate: " + printed);
		assertTrue(
			!printed.contains("Unsolved symbol"),
			"expected javaparser's text not to reach the crate: " + printed);
	}

	// A record is the one declaration kind the preanalyze pass did not register: its own
	// struct rendered while every field, parameter and return of its type printed the
	// unknown-type placeholder and stderr called the name an "Unknown identifier".
	@Test
	public void aRecordTypeInASignaturePrintsItsRegisteredPath() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("record_src");
		String log =
			logOf(
				source,
				"package a;\n\npublic record Snippet(String text, int line) {\n}\n\npublic class A {\n\tSnippet snippet;\n}\n",
				new ByteArrayOutputStream());
		assertTrue(
			!log.contains("Unknown identifier"),
			"expected the record to be registered, log was: " + log);
		String printed = Files.readString(source.resolve("out/record_src/src/a/a.rs"));
		assertTrue(
			printed.contains("snippet: crate::a::a::Snippet,"),
			"expected the registered path in " + printed);
		assertTrue(
			!printed.contains("/* Java */"),
			"expected no unknown-type placeholder in " + printed);
	}

	// A record may not declare a non-static field (javac 25: "field declaration must be static"),
	// so javaparser's parse of this file is unsuccessful — and javaparser puts the configured symbol
	// solver into a CompilationUnit only for a successful parse, so the whole file used to lose resolution
	// and the run aborted in TranspilerTypeSolver.reload with "Symbol resolution not configured".
	@Test
	public void aParseProblemIsReportedAndTheUnitStillTranspiles() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("parse_src");
		String log =
			logOf(
				source,
				"package a;\n\npublic record Snippet(String text, int line) {\n\tString method;\n}\n\npublic class A {\n\tSnippet snippet;\n}\n",
				new ByteArrayOutputStream());
		assertTrue(
			log.contains("parse problem: (line 3,col 1) Record Declarations must have zero non-static fields."),
			"expected the parse problem, with javaparser's position, in " + log);
		assertTrue(
			!log.contains("Symbol resolution not configured"),
			"expected resolution to survive the parse problem, log was: " + log);
		String printed = Files.readString(source.resolve("out/parse_src/src/a/a.rs"));
		assertTrue(
			printed.contains("snippet: crate::a::a::Snippet,"),
			"expected the record's registered path in " + printed);
		assertTrue(
			printed.contains("method: java::lang::String,"),
			"expected the record's body field in " + printed);
	}

	// D-DET: an ambiguous call this run can name is no longer a diagnostic. javaparser's
	// most-applicable pass walks `pick(String)` and `pick(Object)` in identity-hash order,
	// so one launch refused `pick(null)` and the next resolved it - and the refused half printed
	// a line into the tracked `stderr.log`. The enclosing type declares both members, so this
	// run decides the call itself and says nothing about it.
	@Test
	public void anAmbiguousCallThisRunCanNameReportsNothing() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("ambiguous_src");
		String java = """
			package a;

				public class A {
					void n() {
						pick(null);
					}
					void pick(String s) throws Exception { }
					void pick(Object o) { }
				}
				"""
			;
		assertEquals("", logOf(source, java, new ByteArrayOutputStream()), "expected no diagnostic for a call this run can name");
	}

	// A call this run cannot name - no member of that name in the enclosing type or its
	// supertypes - still gets exactly one line, now from the printer alone (the preanalyze
	// report was the launch-dependent half of that pair). The wording and the node's position
	// are unchanged, so the corpus's `Cannot resolve this call of` family stays countable.
	@Test
	public void anUnnameableCallIsStillReportedOnce() throws Exception {
		Path source = Files.createTempDirectory("j2r").resolve("unnameable_src");
		String java = """
			package a;

				public class A {
					void n() {
						nope(null);
					}
				}
				"""
			;
		String log = logOf(source, java, new ByteArrayOutputStream());
		int reported = 0;
		for (String line : log.split("\\n"))
			if (line.contains("this call of 'nope'"))
				reported++;
		assertEquals(1, reported, "expected one line for the unnameable call: " + log);
		assertTrue(
			log.contains("src/a/A.java:5:4 in A#n: Cannot resolve this call of 'nope' (1 argument(s))"),
			"expected the printer's line with the node's position in " + log);
		assertTrue(
			Files.readString(source.resolve("out/unnameable_src/src/a/a.rs")).contains("self.nope(null);"),
			"expected the call to keep printing through the fallback");
	}

}
