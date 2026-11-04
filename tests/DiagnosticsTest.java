import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.file.Files;
import java.nio.file.Path;

import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.StaticJavaParser;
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
		Path source = Files.createTempDirectory("j2r").resolve("diag_src");
		Files.createDirectories(source.resolve("src/a"));
		Files.writeString(
			source.resolve("src/a/A.java"),
			"package a;\npublic class A { UnknownType f; }\n");
		Path output = source.resolve("out");

		JavaTranspiler transpiler = new JavaTranspiler();
		ParserConfiguration config = new ParserConfiguration();
		config.setLanguageLevel(ParserConfiguration.LanguageLevel.JAVA_25);
		config.setSymbolResolver(transpiler.solver);
		StaticJavaParser.setConfiguration(config);
		ByteArrayOutputStream printed = new ByteArrayOutputStream();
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

		Path log = output.resolve("stderr.log");
		assertTrue(Files.exists(log), "expected stderr.log next to the generated crates");
		String persisted = Files.readString(log);
		assertTrue(
			persisted.contains("Couldn't describe type: "),
			"expected the unresolvable field type in " + log);
		for (String line : printed.toString().split("\n"))
			if (!line.isBlank())
				assertTrue(
					persisted.contains(line),
					"stderr output not persisted in stderr.log: " + line);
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

}
