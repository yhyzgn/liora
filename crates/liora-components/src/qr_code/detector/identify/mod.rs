pub(crate) mod grid;
pub(crate) mod match_capstones;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Default)]
pub(crate) struct Point {
    pub(crate) x: i32,
    pub(crate) y: i32,
}
