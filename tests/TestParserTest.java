import cli.TestParser;
import com.github.javaparser.ParserConfiguration;
import org.junit.jupiter.api.Test;

import java.nio.file.Files;
import java.nio.file.Path;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

public class TestParserTest {

	// The fixtures declare test files whose snippets are text blocks, so their delimiters are
	// written as @@@ and substituted: a text block nested in a text block reads badly.
	private static final String Q3 = "@@@";
	private static final String TBQ3 = "\"\"\"";

	// The shape the suite usually uses: the snippets are locals and the call only names them,
	// so a position is only useful if the extractor follows a variable back to its own text block.
	// LOCALS and INLINE each hold a whole test file, @@@ standing in for its quotes.
	private static final String LOCALS = """
		
		public class SomeTest {
		
			@Test
			public void pinWithLocals() {
				String java = @@@
					public class A { }
				@@@;
				String expected = @@@
					pub struct A;
				@@@;
				Java2Rust.assertConversion(java, expected);
			}
		}
		""".replaceAll(Q3, TBQ3);

	// The other shape the suite uses: both snippets written inline at the call site.
	private static final String INLINE = """
		
		public class OtherTest {
		
			@Test
			public void pinInline() {
				Java2Rust.assertConversion(@@@
				public class A { }
				@@@, @@@
				pub struct A;
				@@@);
			}
		}
		""".replaceAll(Q3, TBQ3);

	@Test
	public void followsLocalSnippetsToTheirOwnTextBlocks() throws Exception {
		TestParser.Test test = onlyPin(LOCALS, "SomeTest");

		assertEquals("SomeTest", test.where().suite());
		assertEquals("pinWithLocals", test.where().name());
		assertEquals(0, test.where().ordinal());
		assertTrue(test.where().describe().contains("SomeTest.java:"));

		// The recorded region is the whole literal: delimiters at both ends, the snippet between them.
		String javaRaw = LOCALS.substring(test.java().start(), test.java().end());
		String rustRaw = LOCALS.substring(test.rust().start(), test.rust().end());
		assertEquals("\"\"\"", javaRaw.substring(0, 3));
		assertEquals("\"\"\"", javaRaw.substring(javaRaw.length() - 3));
		assertEquals("public class A { }", javaRaw.replace("\"", "").strip());
		assertEquals("pub struct A;", rustRaw.replace("\"", "").strip());
		assertTrue(test.java().end() < test.rust().start());
		assertTrue(test.java().line() < test.where().line());
	}

	// Writes the given contents as <name>.java in a temporary directory, then extracts its single
	// pin.
	private static TestParser.Test onlyPin(String contents, String name) throws Exception {
		Path dir = Files.createTempDirectory("j2r-testparser");
		Path file = dir.resolve(name + ".java");
		Files.writeString(file, contents);
		TestParser parser = new TestParser(ParserConfiguration.LanguageLevel.JAVA_25);
		parser.process(file.toFile());
		assertEquals(1, parser.tests.size());
		return parser.tests.get(0);
	}

	@Test
	public void inlineSnippetsCarryTextAndPosition() throws Exception {
		TestParser.Test test = onlyPin(INLINE, "OtherTest");
		assertEquals("public class A { }\n", test.java().text());
		assertEquals("pub struct A;\n", test.rust().text());
		assertTrue(test.java().start() < test.rust().start());
		assertTrue(test.rust().end() <= INLINE.length());
	}
}
