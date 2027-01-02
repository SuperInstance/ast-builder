# ast-builder

Build, walk and change a syntax tree: the tree a compiler or code generator makes
from a program. It has the node types of a small language (functions, blocks,
variables, operators, literals, `if`, `while`, `return`).

It does not parse text or print code. No dependencies.

## Quick start

```toml
[dependencies]
ast-builder = "0.2"
```

```rust
use ast_builder::traversal::TraversalOrder;
use ast_builder::{AstBuilder, Traversal};

// fn answer() { return 40 + 2 }
let mut b = AstBuilder::new();
let function = b.function("answer");
let block = b.block();
let ret = b.return_stmt();
let plus = b.binary_op("+");
let forty = b.literal("40");
let two = b.literal("2");

// add_child(parent, child)
b.add_child(function, block).unwrap();
b.add_child(block, ret).unwrap();
b.add_child(ret, plus).unwrap();
b.add_child(plus, forty).unwrap();
b.add_child(plus, two).unwrap();

let walk = Traversal::new(b.arena(), function, TraversalOrder::PreOrder);
assert_eq!(walk.collect(), [function, block, ret, plus, forty, two]);
assert_eq!(walk.node_count(), 6);

// A node has one parent, and no node may contain itself.
assert!(b.add_child(block, two).is_err());
assert!(b.add_child(two, function).is_err());
```

## Visit every node

A visitor is called before (`visit_pre`) and after (`visit_post`) a node's children.
This one turns the tree back into text:

```rust
use ast_builder::visitor::{walk, VisitResult};
use ast_builder::{AstBuilder, AstNode, NodeKind, Visitor};

struct Print(String);

impl Visitor for Print {
    fn visit_pre(&mut self, node: &AstNode) -> VisitResult {
        match &node.kind {
            NodeKind::BinaryOp { op } => self.0 += &format!("({op}"),
            NodeKind::Literal { value } => self.0 += &format!(" {value}"),
            NodeKind::Ident { name } => self.0 += &format!(" {name}"),
            _ => {}
        }
        VisitResult::Continue // or SkipChildren, or Stop
    }
    fn visit_post(&mut self, node: &AstNode) -> VisitResult {
        if let NodeKind::BinaryOp { .. } = node.kind {
            self.0 += ")";
        }
        VisitResult::Continue
    }
}

let mut b = AstBuilder::new();
let plus = b.binary_op("+");
let x = b.ident("x");
let one = b.literal("1");
b.add_child(plus, x).unwrap();
b.add_child(plus, one).unwrap();

let mut print = Print(String::new());
walk(b.arena(), plus, &mut print);
assert_eq!(print.0, "(+ x 1)");
```

`cargo run --example fold_constants` works out sums of literals, so `40 + 2` becomes `42`.

## How it works

- **Nodes live in one list** inside the `AstBuilder`. A `NodeId` is a place in that list,
  so it is cheap to copy. Use it only with the builder that made it.
- **Every node starts alone.** `add_child` links it in, as the last child.
- **Changing a node keeps its id**, so links to it stay right.
- **Names, operators and literals are plain text.** Nothing checks that they make sense.

## API

| Call | Result |
|---|---|
| `.module()`, `.block()`, `.return_stmt()`, `.if_stmt()`, `.while_loop()` | a new node's `NodeId` |
| `.function(name)`, `.var_decl(name)`, `.ident(name)`, `.literal(value)`, `.binary_op(op)`, `.unary_op(op)` | the same, with its text |
| `.add_child(parent, child)` | `Result<(), AstError>`: `AstError::UnknownNode(id)`, `HasParent(id)` or `Cycle(id)` |
| `.get(id)`, `.get_mut(id)` | `Option` of an `AstNode` with `kind`, `children` and `parent` |
| `.arena()` | all nodes, for `Traversal` and `walk` |
| `Traversal::new(arena, root, order)` | then `.collect()`, `.depth()` or `.node_count()`. Orders: `PreOrder`, `PostOrder`, `BreadthFirst` |
| `visitor::walk(arena, root, &mut visitor)` | calls your `Visitor` |
| `transform::apply_transform(&mut b, root, &change)` | runs a `Transform`: `ReplaceLiterals`, `EnsureBlock` or your own |
| `transform::deep_clone(&mut target, &source, id)` | copies a subtree into another builder |

## Where it fits

- [flux-compiler-rs](https://github.com/SuperInstance/flux-compiler-rs) assembles and checks FLUX bytecode, one thing a tree like this could be turned into.
- [flux-core](https://github.com/SuperInstance/flux-core) runs that bytecode.

Neither uses this crate today.

See [CHANGELOG.md](CHANGELOG.md) for changes.

## License

MIT
