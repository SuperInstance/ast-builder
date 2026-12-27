# Changelog

## 0.2.0

- `add_child` returns a `Result` and refuses unknown ids, a second parent and cycles.
- `EnsureBlock` and `ReplaceLiterals` edit the tree in place. Before, the parent kept the old node and nested literals were left alone.
- Traversals, `walk` and `deep_clone` no longer recurse; `deep_clone` returns a `Result`.
