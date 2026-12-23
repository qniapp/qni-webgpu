//! GPU simulation-plan construction.
//!
//! No quantum math runs here. These helpers only linearise placed gates into
//! the ordered WebGPU op stream, then validate that the fixed GPU buffers can
//! hold the plan. Per AGENTS.md, production simulation remains GPU-only.

#[cfg(test)]
mod arith_tests;
mod arithmetic_field;
mod capacity;
mod column_analysis;
mod flag_sources;
mod linearize;
mod op;

pub(crate) use capacity::{validate_simulation_plan_capacity, SimulationPlanLimits};
pub(crate) use column_analysis::{
    external_parity_controls, AnalyzedColumn, ColumnAnalysis, PhaseGroupKey, RzzGroupKey,
    SimulationColumnAnalysis,
};
pub(crate) use flag_sources::{FlagSource, FlagSources};
#[cfg(test)]
pub(crate) use linearize::linearize_ops;
pub(crate) use linearize::linearize_ops_with_params;
pub(crate) use op::SimulationOp;
