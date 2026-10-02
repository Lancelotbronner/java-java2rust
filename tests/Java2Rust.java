import com.github.javaparser.ParserConfiguration;
import java2rust.JavaTranspiler;

import static org.junit.jupiter.api.Assertions.assertEquals;


public class Java2Rust {
	public static void assertConversion(String java, String rust) {
		assertEquals(rust.trim(), test(java).trim());
	}

	public static String test(String java) {
		return JavaTranspiler.transpile(java, ParserConfiguration.LanguageLevel.JAVA_25);
	}
}
