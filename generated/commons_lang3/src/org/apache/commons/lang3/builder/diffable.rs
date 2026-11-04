/// {@link Diffable} classes can be compared with other objects
/// for differences. The {@link DiffResult} object retrieved can be queried
/// for a list of differences or printed using the {@link DiffResult#toString()}.
/// <p>The calculation of the differences is <em>consistent with equals</em> if
/// and only if {@code d1.equals(d2)} implies {@code d1.diff(d2) == ""}.
/// It is strongly recommended that implementations are consistent with equals
/// to avoid confusion. Note that {@code null} is not an instance of any class
/// and {@code d1.diff(null)} should throw a {@link NullPointerException}.</p>
/// <p>
/// {@link Diffable} classes lend themselves well to unit testing, in which a
/// easily readable description of the differences between an anticipated result and
/// an actual result can be retrieved. For example:
/// </p>
/// <pre>
/// Assert.assertEquals(expected.diff(result), expected, result);
/// </pre>
/// @param <T> the type of objects that this object may be differentiated against
/// @since 3.3
pub trait Diffable<T> {
	/// Retrieves a list of the differences between
	/// this object and the supplied object.
	/// @param obj the object to diff against, can be {@code null}
	/// @return a list of differences
	/// @throws NullPointerException if the specified object is {@code null}
	fn diff(&self, obj: T) -> crate::org::apache::commons::lang3::builder::diff_result::DiffResult;
}