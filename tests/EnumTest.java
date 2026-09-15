import org.junit.jupiter.api.Test;

public class EnumTest {

	@Test
	public void canConvertSimpleEnumToRust() {
		String java = """
			enum Color { RED, GREEN, BLUE }
			""";
		String expected = """
			enum Color {
				Red,
				Green,
				Blue
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertEnumWithValuesToRust() {
		String java = """
			enum Status {
				ACTIVE(1),
				INACTIVE(0);
				int code;
				Status(int c) { code = c; }
			}
			""";
		String expected = """
			enum Status {
				Active,
				Inactive,
			}
			
			impl Status {
				pub fn code(self) -> i32 {
					match self {
						Status::Active => 1,
						Status::Inactive => 0,
					}
				}
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertEnumWithFieldToRust() {
		String java = """
			enum Status {
				ACTIVE(1),
				INACTIVE(0);
				int code;
				Status(int c) { code = c; }
			}
			""";
		String expected = """
			enum Status {
				Active,
				Inactive,
				code: i32
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
