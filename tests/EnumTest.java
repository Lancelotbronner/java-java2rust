import org.junit.jupiter.api.Test;

/**
 * Tests for enum conversion.
 */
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
						Status::Active => _Status::ACTIVE.code,
						Status::Inactive => _Status::INACTIVE.code;,
					}
				}
			}
			
			struct _Status {
				pub code: i32
			}
			
			impl Status {
				pub const ACTIVE: Status = Status {
					code: 1,
				};
				pub const INACTIVE: Status = Status {
					code: 0,
				};
			}
			""";
		Java2Rust.assertConversion(java, expected);
	}
}
