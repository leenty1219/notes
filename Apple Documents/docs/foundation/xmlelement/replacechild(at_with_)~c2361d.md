---
title: "replaceChild(at:with:)"
path: /documentation/foundation/xmlelement/replacechild(at:with:)
url: https://developer.apple.com/documentation/foundation/xmlelement/replacechild(at:with:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# replaceChild(at:with:)

*Instance Method*

Replaces a child node at a specified location with another child node.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func replaceChild(at index: Int, with node: XMLNode)
```

## Parameters

- `index`: An integer identifying a position in the receiver’s list of children. An exception is raised if `index` is out of bounds.
- `node`: An XML node object that will replace the current child.

## Discussion

The replaced XML node object is released upon removal.

## See Also

### Manipulating Child Elements

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node at the end of the receiver’s current list of children.
- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a new child node at a specified location in the receiver’s list of child nodes.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of child nodes at a specified location in the receiver’s list of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node of the receiver identified by a given index.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Sets all child nodes of the receiver at once, replacing any existing children.
- [`normalizeAdjacentTextNodesPreservingCDATA(_:)`](normalizeadjacenttextnodespreservingcdata(__)~9d9556.md) — Coalesces adjacent text nodes of the receiver that you have explicitly added, optionally including CDATA sections.
