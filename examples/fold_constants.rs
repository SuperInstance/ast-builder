//! Work out sums of two literals: `x * (40 + 2)` becomes `x * 42`.
use ast_builder::traversal::TraversalOrder;
use ast_builder::{AstBuilder, NodeId, NodeKind, Traversal};

fn literal(b: &AstBuilder, id: NodeId) -> Option<i64> {
    match &b.get(id)?.kind {
        NodeKind::Literal { value } => value.parse().ok(),
        _ => None,
    }
}

fn fold(b: &mut AstBuilder, root: NodeId) {
    // Children come before parents, so inner sums are done first.
    for id in Traversal::new(b.arena(), root, TraversalOrder::PostOrder).collect() {
        let Some(node) = b.get(id) else { continue };
        let (NodeKind::BinaryOp { op }, [left, right]) = (&node.kind, &node.children[..]) else {
            continue;
        };
        if op != "+" {
            continue;
        }
        let (Some(x), Some(y)) = (literal(b, *left), literal(b, *right)) else {
            continue;
        };
        let Some(sum) = x.checked_add(y) else {
            continue;
        };
        if let Some(node) = b.get_mut(id) {
            node.kind = NodeKind::Literal {
                value: sum.to_string(),
            };
            node.children.clear();
        }
    }
}

fn show(b: &AstBuilder, id: NodeId) -> String {
    let Some(node) = b.get(id) else {
        return String::new();
    };
    match (&node.kind, &node.children[..]) {
        (NodeKind::BinaryOp { op }, [l, r]) => format!("({} {op} {})", show(b, *l), show(b, *r)),
        (NodeKind::Literal { value }, _) => value.clone(),
        (NodeKind::Ident { name }, _) => name.clone(),
        _ => "?".into(),
    }
}

fn main() {
    let mut b = AstBuilder::new();
    let times = b.binary_op("*");
    let x = b.ident("x");
    let plus = b.binary_op("+");
    let forty = b.literal("40");
    let two = b.literal("2");
    for (parent, child) in [(times, x), (times, plus), (plus, forty), (plus, two)] {
        b.add_child(parent, child).expect("a fresh tree");
    }
    println!("before: {}", show(&b, times));
    fold(&mut b, times);
    println!("after:  {}", show(&b, times));
}
