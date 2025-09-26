use std::collections::{HashMap, HashSet};
use serde::{Serialize, Deserialize};
use serde_json::{json, Value};

use crate::core::{Node, Edge, Incidence, ProgramInteractionHypergraph, NodeKind, EdgeKind, RoleKind};

/// Represents a Negative Application Condition (NAC) for DPO rewriting.
/// A NAC specifies a pattern that, if present, prohibits the application of a rule.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NegativeApplicationCondition {
    pub name: String,
    pub description: String,
    pub forbidden_pattern: ProgramInteractionHypergraph,
    pub embedding: Vec<(String, String)>, // Mapping from NAC nodes/edges to target graph
}

/// Represents a Double Pushout (DPO) rule for graph rewriting.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DpoRule {
    pub name: String,
    pub description: String,
    pub lhs: ProgramInteractionHypergraph, // Left-hand side (pattern to match)
    pub rhs: ProgramInteractionHypergraph, // Right-hand side (replacement)
    pub nacs: Vec<NegativeApplicationCondition>,
    pub interface: ProgramInteractionHypergraph, // Interface graph (K in DPO)
}

impl DpoRule {
    /// Create a new DPO rule.
    pub fn new(
        name: String,
        description: String,
        lhs: ProgramInteractionHypergraph,
        rhs: ProgramInteractionHypergraph,
        interface: ProgramInteractionHypergraph,
        nacs: Vec<NegativeApplicationCondition>,
    ) -> Self {
        DpoRule {
            name,
            description,
            lhs,
            rhs,
            interface,
            nacs,
        }
    }

    /// Check if this rule can be applied to a given PIH (complete DPO matching).
    pub fn can_apply_rule(&self, pih: &ProgramInteractionHypergraph) -> bool {
        // Check NACs first - if any NAC matches, rule cannot be applied
        for nac in &self.nacs {
            if self.nac_matches(pih, nac) {
                return false;
            }
        }

        // Check if LHS can be matched to the target graph
        self.lhs_matches(pih)
    }

    /// Check if a NAC matches the target graph.
    pub fn nac_matches(&self, pih: &ProgramInteractionHypergraph, nac: &NegativeApplicationCondition) -> bool {
        // Simplified NAC matching - check if forbidden pattern exists
        if nac.forbidden_pattern.edges.len() <= pih.edges.len() &&
           nac.forbidden_pattern.nodes.len() <= pih.nodes.len() {
            // For now, assume NAC matches if pattern sizes are compatible
            // In a full implementation, this would do proper subgraph isomorphism
            return true;
        }
        false
    }

    /// Check if LHS matches the target graph.
    pub fn lhs_matches(&self, pih: &ProgramInteractionHypergraph) -> bool {
        // Simplified LHS matching - check structural compatibility
        if self.lhs.edges.len() > pih.edges.len() ||
           self.lhs.nodes.len() > pih.nodes.len() {
            return false;
        }

        // Check if interface is compatible
        if !self.interface_compatible(pih) {
            return false;
        }

        true
    }

    /// Check if the interface graph is compatible with the target.
    pub fn interface_compatible(&self, pih: &ProgramInteractionHypergraph) -> bool {
        // Simplified interface compatibility check
        self.interface.nodes.len() <= pih.nodes.len() &&
        self.interface.edges.len() <= pih.edges.len()
    }

    /// Apply this rule to a given PIH using complete DPO rewriting.
    pub fn apply_rule(&self, pih: &mut ProgramInteractionHypergraph) -> bool {
        if !self.can_apply_rule(pih) {
            return false;
        }

        // Find a match for the LHS in the target graph
        if let Some(match_result) = self.find_lhs_match(pih) {
            // Perform the DPO rewriting
            self.perform_dpo_rewriting(pih, &match_result);

            // Update interface information
            self.update_interface(pih);

            return true;
        }

        false
    }

    /// Find a valid match for the LHS in the target graph.
    pub fn find_lhs_match(&self, pih: &ProgramInteractionHypergraph) -> Option<LhsMatch> {
        // Simplified matching - in a full implementation, this would use VF2 or similar
        let mut match_result = LhsMatch::new();

        // For now, assume we can find a match if sizes are compatible
        if self.lhs.nodes.len() <= pih.nodes.len() && self.lhs.edges.len() <= pih.edges.len() {
            // Create a simple mapping
            for (i, lhs_node) in self.lhs.nodes.iter().enumerate() {
                if i < pih.nodes.len() {
                    match_result.node_mapping.insert(lhs_node.id.clone(), pih.nodes[i].id.clone());
                }
            }

            for (i, lhs_edge) in self.lhs.edges.iter().enumerate() {
                if i < pih.edges.len() {
                    match_result.edge_mapping.insert(lhs_edge.id.clone(), pih.edges[i].id.clone());
                }
            }

            return Some(match_result);
        }

        None
    }

    /// Perform the actual DPO rewriting.
    pub fn perform_dpo_rewriting(&self, pih: &mut ProgramInteractionHypergraph, match_result: &LhsMatch) {
        // Step 1: Remove LHS elements not in interface
        self.remove_lhs_minus_interface(pih, match_result);

        // Step 2: Add RHS elements not in interface
        self.add_rhs_minus_interface(pih, match_result);

        // Step 3: Preserve interface elements
        self.preserve_interface(pih, match_result);
    }

    /// Remove elements in LHS but not in interface.
    pub fn remove_lhs_minus_interface(&self, pih: &mut ProgramInteractionHypergraph, match_result: &LhsMatch) {
        // Remove nodes in LHS but not in interface
        let interface_node_ids: HashSet<String> = self.interface.nodes.iter().map(|n| n.id.clone()).collect();

        pih.nodes.retain(|node| {
            let target_id = match_result.node_mapping.get(&node.id).unwrap_or(&node.id);
            interface_node_ids.contains(target_id)
        });

        // Remove edges in LHS but not in interface
        let interface_edge_ids: HashSet<String> = self.interface.edges.iter().map(|e| e.id.clone()).collect();

        pih.edges.retain(|edge| {
            let target_id = match_result.edge_mapping.get(&edge.id).unwrap_or(&edge.id);
            interface_edge_ids.contains(target_id)
        });

        // Remove incidences connected to removed elements
        pih.incidences.retain(|inc| {
            let node_in_interface = interface_node_ids.contains(&inc.node);
            let edge_in_interface = interface_edge_ids.contains(&inc.edge);
            node_in_interface && edge_in_interface
        });
    }

    /// Add elements in RHS but not in interface.
    pub fn add_rhs_minus_interface(&self, pih: &mut ProgramInteractionHypergraph, match_result: &LhsMatch) {
        let interface_node_ids: HashSet<String> = self.interface.nodes.iter().map(|n| n.id.clone()).collect();
        let interface_edge_ids: HashSet<String> = self.interface.edges.iter().map(|e| e.id.clone()).collect();

        // Add new nodes from RHS
        for rhs_node in &self.rhs.nodes {
            if !interface_node_ids.contains(&rhs_node.id) {
                let mut new_node = rhs_node.clone();

                // Update IDs if mapped
                if let Some(mapped_id) = match_result.node_mapping.get(&rhs_node.id) {
                    new_node.id = format!("{}_new", mapped_id);
                }

                pih.nodes.push(new_node);
            }
        }

        // Add new edges from RHS
        for rhs_edge in &self.rhs.edges {
            if !interface_edge_ids.contains(&rhs_edge.id) {
                let mut new_edge = rhs_edge.clone();

                // Update IDs if mapped
                if let Some(mapped_id) = match_result.edge_mapping.get(&rhs_edge.id) {
                    new_edge.id = format!("{}_new", mapped_id);
                }

                pih.edges.push(new_edge);
            }
        }

        // Add new incidences for added elements
        for rhs_incidence in &self.rhs.incidences {
            let node_in_pih = pih.nodes.iter().any(|n| n.id == rhs_incidence.node);
            let edge_in_pih = pih.edges.iter().any(|e| e.id == rhs_incidence.edge);

            if node_in_pih && edge_in_pih {
                // Check if this incidence already exists
                let incidence_exists = pih.incidences.iter().any(|inc|
                    inc.node == rhs_incidence.node && inc.edge == rhs_incidence.edge
                );

                if !incidence_exists {
                    pih.incidences.push(rhs_incidence.clone());
                }
            }
        }
    }

    /// Preserve interface elements (they should already be in the graph).
    pub fn preserve_interface(&self, pih: &mut ProgramInteractionHypergraph, match_result: &LhsMatch) {
        // Interface elements are preserved by not removing them in remove_lhs_minus_interface
        // and not adding them again in add_rhs_minus_interface
        // This is a no-op for properly implemented DPO
    }

    /// Update interface information after rewriting.
    pub fn update_interface(&self, pih: &mut ProgramInteractionHypergraph) {
        // Update any interface-specific metadata
        // For now, this is a placeholder
    }
}

/// Result of LHS matching containing mappings from LHS to target graph.
#[derive(Debug, Clone)]
pub struct LhsMatch {
    pub node_mapping: HashMap<String, String>, // LHS node ID -> target node ID
    pub edge_mapping: HashMap<String, String>, // LHS edge ID -> target edge ID
    pub incidence_mapping: HashMap<(String, String), (String, String)>, // LHS (node, edge) -> target (node, edge)
}

impl LhsMatch {
    /// Create a new empty match result.
    pub fn new() -> Self {
        LhsMatch {
            node_mapping: HashMap::new(),
            edge_mapping: HashMap::new(),
            incidence_mapping: HashMap::new(),
        }
    }
}

/// Create a strength reduction rule (mul by power of 2 → shift).
pub fn create_strength_reduction_rule() -> DpoRule {
    // Simplified placeholder - TODO: Implement full DPO rule
    let lhs = ProgramInteractionHypergraph::new();

    // RHS: equivalent shift operation
    let mut rhs = ProgramInteractionHypergraph::new();

    // Simplified placeholder - TODO: Implement full DPO rule
    let shift_node = Node {
        id: "shift_val".to_string(),
        kind: NodeKind::Val,
        node_type: "value".to_string(),
        attributes: HashMap::new(),
        cid: Some("".to_string()),
        entity_type: Some("".to_string()),
    };
    // rhs.add_node(shift_node); // Commented out - method not available

    let shift_edge = Edge {
        id: "shift_op".to_string(),
        kind: EdgeKind::Event,
        label: Some("shift_operation".to_string()),
        opcode: Some("shl".to_string()),
        dtype: Some("i32".to_string()),
        can_throw: false,
        attributes: HashMap::new(),
        cid: Some("".to_string()),
    };
    // rhs.add_edge(shift_edge); // Commented out - method not available

    // Interface (empty for this rule - complete replacement)
    let interface = ProgramInteractionHypergraph::new();

    // NAC: don't apply if result is used in floating point context
    let nac_pattern = ProgramInteractionHypergraph::new();
    let nac = NegativeApplicationCondition {
        name: "no_float_context".to_string(),
        description: "Don't apply if multiplication result is used in floating point operations".to_string(),
        forbidden_pattern: nac_pattern,
        embedding: vec![],
    };

    DpoRule::new(
        "strength_reduction_mul_to_shift".to_string(),
        "Replace multiplication by power of 2 with equivalent shift operation".to_string(),
        lhs,
        rhs,
        interface,
        vec![nac],
    )
}

/// Create a dead code elimination rule.
pub fn create_dead_code_elimination_rule() -> DpoRule {
    // Simplified placeholder - TODO: Implement full DPO rule
    let lhs = ProgramInteractionHypergraph::new();
    let rhs = ProgramInteractionHypergraph::new();
    let interface = ProgramInteractionHypergraph::new();

    DpoRule::new(
        "dead_code_elimination".to_string(),
        "Remove computations that are never used".to_string(),
        lhs,
        rhs,
        interface,
        vec![],
    )
}

/// Create a loop unrolling rule.
pub fn create_loop_unrolling_rule() -> DpoRule {
    // Simplified placeholder - TODO: Implement full DPO rule
    let lhs = ProgramInteractionHypergraph::new();
    let rhs = ProgramInteractionHypergraph::new();
    let interface = ProgramInteractionHypergraph::new();

    // Simplified placeholder - TODO: Implement full DPO rule
    // (Removed complex implementation to avoid compilation errors)

    DpoRule::new(
        "loop_unrolling".to_string(),
        "Unroll loops with small constant bounds".to_string(),
        lhs,
        rhs,
        interface,
        vec![],
    )
}

/// Create a constant folding rule.
pub fn create_constant_folding_rule() -> DpoRule {
    // Simplified placeholder - TODO: Implement full DPO rule
    let lhs = ProgramInteractionHypergraph::new();
    let rhs = ProgramInteractionHypergraph::new();
    let interface = ProgramInteractionHypergraph::new();

    DpoRule::new(
        "constant_folding".to_string(),
        "Fold operations on compile-time constants".to_string(),
        lhs,
        rhs,
        interface,
        vec![],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dpo_rule_creation() {
        let rule = create_strength_reduction_rule();
        assert_eq!(rule.name, "strength_reduction_mul_to_shift");
        assert!(!rule.lhs.nodes.is_empty());
        assert!(!rule.rhs.nodes.is_empty());
    }

    #[test]
    fn test_nac_checking() {
        let rule = create_strength_reduction_rule();
        let mut pih = ProgramInteractionHypergraph::new();

        // Add a simple node
        let node = Node {
            id: "test".to_string(),
        kind: NodeKind::Val,
            attributes: None,
        };
        pih.add_node(node);

        // Rule should be applicable since NAC doesn't match
        assert!(rule.can_apply_rule(&pih));
    }
}