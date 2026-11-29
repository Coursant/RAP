#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(dead_code)]
#![allow(unused_assignments)]
#![allow(unused_parens)]
#![allow(non_snake_case)]

pub mod Replacer;
pub mod SSATransformer;

use rustc_hir::def_id::DefId;
use rustc_middle::{
    mir::{Body, Place},
    ty::TyCtxt,
};
use std::collections::{HashMap, HashSet};

pub struct PassRunner<'tcx> {
    tcx: TyCtxt<'tcx>,
    pub original_locals_map: HashMap<Place<'tcx>, HashSet<Place<'tcx>>>,
}
impl<'tcx> PassRunner<'tcx> {
    pub fn new(tcx: TyCtxt<'tcx>) -> Self {
        Self {
            tcx,
            original_locals_map: HashMap::default(),
        }
    }

    pub fn run_pass(&mut self, body: &mut Body<'tcx>, ssa_def_id: DefId, essa_def_id: DefId) {
        let arg_count = body.arg_count;
        let ssatransformer =
            SSATransformer::SSATransformer::new(self.tcx, body, ssa_def_id, essa_def_id, arg_count);
        let mut replacer = Replacer::Replacer {
            tcx: self.tcx,
            ssatransformer,
            new_local_collection: HashSet::default(),
            new_locals_to_declare: HashMap::default(),
        };
        replacer.insert_phi_statment(body);
        replacer.insert_essa_statement(body);
        replacer.rename_variables(body);
        self.original_locals_map = replacer.ssatransformer.original_locals_map.clone();
        let mut new_places = 0;
        let mut old_places = 0;
        for (place, new_places_set) in &replacer.ssatransformer.places_map {
            old_places += 1;
            new_places += new_places_set.len();
        }
        rap_trace!(
            "places_map: {:?}\noriginal_locals_map: {:?}\nold_places: {:?} new_places: {:?}",
            replacer.ssatransformer.places_map,
            replacer.ssatransformer.original_locals_map,
            old_places,
            new_places
        );
    }
}
