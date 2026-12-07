---
title: "insertChildren(_:at:)"
path: /documentation/foundation/xmlelement/insertchildren(_:at:)
url: https://developer.apple.com/documentation/foundation/xmlelement/insertchildren(_:at:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# insertChildren(_:at:)

*Instance Method*

Inserts an array of child nodes at a specified location in the receiver’s list of children.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func insertChildren(_ children: [XMLNode], at index: Int)
```

## Parameters

- `children`: An array of XML node objects to add as children of the receiver.
- `index`: An integer identifying a position in the receiver’s list of children. An exception is raised if `index` is out of bounds.

## Discussion

Insertion of the node increases the indexes of sibling nodes after it by the count of `children`.

## See Also

### Manipulating Child Elements

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node at the end of the receiver’s current list of children.
- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a new child node at a specified location in the receiver’s list of child nodes.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node of the receiver identified by a given index.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces a child node at a specified location with another child node.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Sets all child nodes of the receiver at once, replacing any existing children.
- [`normalizeAdjacentTextNodesPreservingCDATA(_:)`](normalizeadjacenttextnodespreservingcdata(__)~9d9556.md) — Coalesces adjacent text nodes of the receiver that you have explicitly added, optionally including CDATA sections.
