---
title: "normalizeAdjacentTextNodesPreservingCDATA(_:)"
path: /documentation/foundation/xmlelement/normalizeadjacenttextnodespreservingcdata(_:)
url: https://developer.apple.com/documentation/foundation/xmlelement/normalizeadjacenttextnodespreservingcdata(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# normalizeAdjacentTextNodesPreservingCDATA(_:)

*Instance Method*

Coalesces adjacent text nodes of the receiver that you have explicitly added, optionally including CDATA sections.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func normalizeAdjacentTextNodesPreservingCDATA(_ preserve: Bool)
```

## Parameters

- `preserve`: [`true`](../../swift/true.md) if CDATA sections are left alone as text nodes, [`false`](../../swift/false.md) otherwise.

## Discussion

A text node with a value of an empty string is removed. When you process an input source of XML, adjacent text nodes are automatically normalized. You should invoke this method (with `preserve` as [`false`](../../swift/false.md)) before using the [`XMLNode`](../xmlnode.md) methods [`objects(forXQuery:constants:)`](../xmlnode/objects(forxquery_constants_)~13c4a9.md) or [`nodes(forXPath:)`](../xmlnode/nodes(forxpath_)~9378c8.md).

## See Also

### Manipulating Child Elements

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node at the end of the receiver’s current list of children.
- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a new child node at a specified location in the receiver’s list of child nodes.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of child nodes at a specified location in the receiver’s list of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node of the receiver identified by a given index.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces a child node at a specified location with another child node.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Sets all child nodes of the receiver at once, replacing any existing children.
