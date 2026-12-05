use crate::org::apache::commons::lang3::*;
use java::lang::*;
use crate::org::apache::commons::lang3::math::number_utils::NumberUtils;

/// Enumerates all known versions of the Java specification. This is intended to mirror available values from the <em>java.specification.version</em> System
/// property.
/// @since 3.0
pub enum JavaVersion {
	Java09,
	Java11,
	Java12,
	Java13,
	Java14,
	Java15,
	Java16,
	Java17,
	Java18,
	Java19,
	Java9,
	Java10,
	Java11,
	Java12,
	Java13,
	Java14,
	Java15,
	Java16,
	Java17,
	Java18,
	Java19,
	Java20,
	Java21,
	Java22,
	Java23,
	Java24,
	Java25,
	Java26,
	JavaRecent
}

impl JavaVersion {
	pub fn value(self) -> f32 {
		match self {
			JavaVersion::Java09 => 1.5f,
			JavaVersion::Java11 => 1.1f,
			JavaVersion::Java12 => 1.2f,
			JavaVersion::Java13 => 1.3f,
			JavaVersion::Java14 => 1.4f,
			JavaVersion::Java15 => 1.5f,
			JavaVersion::Java16 => 1.6f,
			JavaVersion::Java17 => 1.7f,
			JavaVersion::Java18 => 1.8f,
			JavaVersion::Java19 => 9.0f,
			JavaVersion::Java9 => 9.0f,
			JavaVersion::Java10 => 10.0f,
			JavaVersion::Java11 => 11.0f,
			JavaVersion::Java12 => 12.0f,
			JavaVersion::Java13 => 13.0f,
			JavaVersion::Java14 => 14.0f,
			JavaVersion::Java15 => 15.0f,
			JavaVersion::Java16 => 16.0f,
			JavaVersion::Java17 => 17.0f,
			JavaVersion::Java18 => 18.0f,
			JavaVersion::Java19 => 19.0f,
			JavaVersion::Java20 => 20,
			JavaVersion::Java21 => 21,
			JavaVersion::Java22 => 22,
			JavaVersion::Java23 => 23,
			JavaVersion::Java24 => 24,
			JavaVersion::Java25 => 25,
			JavaVersion::Java26 => 26,
			JavaVersion::JavaRecent => JavaVersion::max_version(),
		}
	}

	pub fn name(self) -> String {
		match self {
			JavaVersion::Java09 => "0.9",
			JavaVersion::Java11 => "1.1",
			JavaVersion::Java12 => "1.2",
			JavaVersion::Java13 => "1.3",
			JavaVersion::Java14 => "1.4",
			JavaVersion::Java15 => "1.5",
			JavaVersion::Java16 => "1.6",
			JavaVersion::Java17 => "1.7",
			JavaVersion::Java18 => "1.8",
			JavaVersion::Java19 => "9",
			JavaVersion::Java9 => "9",
			JavaVersion::Java10 => "10",
			JavaVersion::Java11 => "11",
			JavaVersion::Java12 => "12",
			JavaVersion::Java13 => "13",
			JavaVersion::Java14 => "14",
			JavaVersion::Java15 => "15",
			JavaVersion::Java16 => "16",
			JavaVersion::Java17 => "17",
			JavaVersion::Java18 => "18",
			JavaVersion::Java19 => "19",
			JavaVersion::Java20 => "20",
			JavaVersion::Java21 => "21",
			JavaVersion::Java22 => "22",
			JavaVersion::Java23 => "23",
			JavaVersion::Java24 => "24",
			JavaVersion::Java25 => "25",
			JavaVersion::Java26 => "26",
			JavaVersion::JavaRecent => Float::toString(&JavaVersion::max_version()),
		}
	}
}