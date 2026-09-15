import org.junit.jupiter.api.Test;

public class RecordTest {

	@Test
	public void canConvertRecordToRust() {
		String java = """
			public record Point(int x, int y) {}
			""";
		String expected = """
			#[derive(Debug, Hash, Eq, PartialEq)]
			pub struct Point;
			""";
		Java2Rust.assertConversion(java, expected);
	}
}