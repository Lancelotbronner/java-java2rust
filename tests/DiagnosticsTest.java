import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.file.Files;
import java.nio.file.Path;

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

	// A diagnostic about a printed construct says where it came from: the unit's
	// path, the node's line and column, and the declaration being printed, so it
	// can be read against the source rather than against the visitor that caught
	// the exception.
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
		Path unit = source.resolve("src/a/A.java");

		assertTrue(
			log.contains(unit + ":4:2 in A: "),
			"expected the unresolvable field type's position in " + log);
		assertTrue(
			log.contains(unit + ":5:13 in A#m: "),
			"expected the unresolved call's position and enclosing method in " + log);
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
		assertEquals("bad state", Diagnostics.reason(new IllegalStateException("bad state")));
	}

}
