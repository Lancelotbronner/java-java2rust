# Next Tasks

## Task: Re-generate `generated`

Delete the `generated` folder and use `mvn -q compile exec:java` to re-generate it.
From now on, you should do this on every task you achieve.

You should also skim the diff in `generated` to make sure you did not introduce regressions.

## Investigation: Look in `generated` for potential missed issues

The 3 following bugs were found by skimming `generated`.
Dispatch a worker to skim generated for such kind of issues.

Add their findings to this file so you can fix them later.

## Bug: Some static functions are no longer called with `::` 

See `generated/commons_lang3/src/org/apache/commons/lang3/builder/diff_builder.rs`:

```diff
-	return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils.to_object(rhs), [Byte; _].class) };
+	return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils.to_object(lhs), || ArrayUtils.to_object(rhs), [Byte; _].class) };
```

The correct answer is `ArrayUtils::to_object` in **both** expressions, so it was already half-broken before.

## Bug: Some impl methods print `null` values

See the diff from `generated/commons_lang3/src/org/apache/commons/lang3/builder/diff.rs` where these `null` obviously come from the transpiler.

```diff
-	fn apply(&self, function: null)nullnull
+	fn apply(&self, function: null)null { function.apply(&self.get_key(), &self.get_value()) }
```

It again seems like it was broken before-hand.

## Bug: Some expressions lose their qualifiers

Here are some diffs introduced in the last few patches, they've reverted to incorrect (and invalid Rust) expressions.

```diff
-	return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::insert(0, array, element)? };
+	return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { .insert(0, array, element) };
```

```diff
-	return !crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array);
+	return !.is_empty(array);
```
