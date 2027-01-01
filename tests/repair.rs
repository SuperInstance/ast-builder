use ast_builder::transform::{EnsureBlock, ReplaceLiterals};
use ast_builder::traversal::{Traversal, TraversalOrder};
use ast_builder::{AstBuilder, NodeKind, Transform};

#[test]
fn ensure_block_keeps_the_module_pointing_at_the_function() {
    let mut b = AstBuilder::new();
    let m = b.module();
    let f = b.function("f");
    let s = b.var_decl("x");
    b.add_child(m, f).unwrap();
    b.add_child(f, s).unwrap();
    let out = EnsureBlock.transform(&mut b, f);
    assert_eq!(b.get(m).unwrap().children, vec![out]);
    let block = b.get(out).unwrap().children[0];
    assert_eq!(b.get(block).unwrap().kind, NodeKind::Block);
    assert_eq!(b.get(s).unwrap().parent, Some(block));
}

#[test]
fn replace_literals_rewrites_nested_literals() {
    let mut b = AstBuilder::new();
    let op = b.binary_op("+");
    let l = b.literal("0");
    b.add_child(op, l).unwrap();
    let root = ReplaceLiterals {
        new_value: "1".into(),
    }
    .transform(&mut b, op);
    let child = b.get(root).unwrap().children[0];
    assert_eq!(
        b.get(child).unwrap().kind,
        NodeKind::Literal { value: "1".into() }
    );
}

#[test]
fn a_cycle_or_a_second_parent_is_not_linked() {
    let mut b = AstBuilder::new();
    let (a, c, d) = (b.block(), b.block(), b.block());
    b.add_child(a, c).unwrap();
    assert!(b.add_child(c, a).is_err());
    assert!(b.add_child(d, c).is_err());
    assert!(b.add_child(d, d).is_err());
    assert!(b.get(c).unwrap().children.is_empty());
    assert_eq!(b.get(c).unwrap().parent, Some(a));
    assert!(b.get(d).unwrap().children.is_empty());
}

#[test]
fn a_very_deep_tree_does_not_overflow_the_stack() {
    let mut b = AstBuilder::new();
    let root = b.block();
    let mut last = root;
    for _ in 0..200_000 {
        let n = b.block();
        b.add_child(last, n).unwrap();
        last = n;
    }
    let t = Traversal::new(b.arena(), root, TraversalOrder::PostOrder);
    assert_eq!(t.depth(), 200_001);
    assert_eq!(t.collect().len(), 200_001);
}
