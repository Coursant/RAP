pub mod alias;
pub mod api_dependency;
pub mod callgraph;
pub mod dataflow;
pub mod heap_ownership;
pub mod path;
pub mod points_to;
pub mod range;
pub mod safety_flow;
pub mod scan;
pub mod ssa_transform;

/// This is a general trait designed for all program analysis features.
pub trait Analysis {
    fn run(&mut self);
}

pub(crate) mod boundchecks;
#[path = "analysis/core/range_analysis/mod.rs"]
pub(crate) mod remove_const_range;
#[path = "analysis/core/ssa_transform/mod.rs"]
pub(crate) mod remove_const_ssa;
