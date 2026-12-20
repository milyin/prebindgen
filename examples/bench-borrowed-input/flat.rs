use prebindgen_proc_macro::{features, prebindgen, prebindgen_out_dir};
pub const PREBINDGEN_OUT_DIR: &str = prebindgen_out_dir!();
pub const FEATURES: &str = features!();

#[prebindgen]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectBoundaryLeaf {
    pub value: i64,
}

macro_rules! object_boundary_level {
    ($name:ident, $child:ty) => {
        #[prebindgen]
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name {
            pub left: $child,
            pub right: $child,
        }
    };
}

object_boundary_level!(ObjectBoundary2, ObjectBoundaryLeaf);
object_boundary_level!(ObjectBoundary4, ObjectBoundary2);
object_boundary_level!(ObjectBoundary8, ObjectBoundary4);
object_boundary_level!(ObjectBoundary16, ObjectBoundary8);
object_boundary_level!(ObjectBoundary32, ObjectBoundary16);
object_boundary_level!(ObjectBoundary64, ObjectBoundary32);

/// Structural twin of [`ObjectBoundary64`] used to benchmark an explicit
/// whole-`JObject` input against recursive 64-leaf flattening.
#[prebindgen]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectBoundary64Object {
    pub left: ObjectBoundary32,
    pub right: ObjectBoundary32,
}

trait ObjectBoundarySum {
    fn boundary_sum(&self) -> i64;
}

impl ObjectBoundarySum for ObjectBoundaryLeaf {
    fn boundary_sum(&self) -> i64 {
        self.value
    }
}

macro_rules! impl_object_boundary_sum {
    ($($name:ty),+ $(,)?) => {
        $(
            impl ObjectBoundarySum for $name {
                fn boundary_sum(&self) -> i64 {
                    self.left.boundary_sum() + self.right.boundary_sum()
                }
            }
        )+
    };
}

impl_object_boundary_sum!(
    ObjectBoundary2,
    ObjectBoundary4,
    ObjectBoundary8,
    ObjectBoundary16,
    ObjectBoundary32,
    ObjectBoundary64,
    ObjectBoundary64Object,
);

/// Sum the 64 scalar leaves after recursive JNI parameter flattening.
#[prebindgen]
pub fn large_flat_input_sum(value: &ObjectBoundary64) -> i64 {
    value.boundary_sum()
}

/// Sum the same 64-leaf shape after decoding one whole `JObject` input.
#[prebindgen]
pub fn large_object_input_sum(value: &ObjectBoundary64Object) -> i64 {
    value.boundary_sum()
}
