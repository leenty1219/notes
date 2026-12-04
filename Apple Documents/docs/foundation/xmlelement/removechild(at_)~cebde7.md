---
title: "removeChild(at:)"
path: /documentation/foundation/xmlelement/removechild(at:)
url: https://developer.apple.com/documentation/foundation/xmlelement/removechild(at:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# removeChild(at:)

*Instance Method*

Removes the child node of the receiver identified by a given index.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func removeChild(at index: Int)
```

## Parameters

- `index`: An integer identifying the node in the receiver’s list of children to remove. An exception is raised if `index` is out of bounds.

## Discussion

The XML node object is released upon removal. The indices of subsequent children are decremented by one.

## See Also

### Manipulating Child Elements

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node at the end of the receiver’s current list of children.
- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a new child node at a specified location in the receiver’s list of child nodes.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of child nodes at a specified location in the receiver’s list of children.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces a child node at a specified location with another child node.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Sets all child nodes of the receiver at once, replacing any existing children.
- [`normalizeAdjacentTextNodesPreservingCDATA(_:)`](normalizeadjacenttextnodespreservingcdata(__)~9d9556.md) — Coalesces adjacent text nodes of the receiver that you have explicitly added, optionally including CDATA sections.
