---
title: "addChild(_:)"
path: /documentation/foundation/xmlelement/addchild(_:)
url: https://developer.apple.com/documentation/foundation/xmlelement/addchild(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# addChild(_:)

*Instance Method*

Adds a child node at the end of the receiver’s current list of children.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func addChild(_ child: XMLNode)
```

## Parameters

- `child`: An XML node object to add to the receiver’s children.

## Discussion

The new node has an index value that is one greater than the last of the current children.

## See Also

### Manipulating Child Elements

- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a new child node at a specified location in the receiver’s list of child nodes.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of child nodes at a specified location in the receiver’s list of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node of the receiver identified by a given index.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces a child node at a specified location with another child node.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Sets all child nodes of the receiver at once, replacing any existing children.
- [`normalizeAdjacentTextNodesPreservingCDATA(_:)`](normalizeadjacenttextnodespreservingcdata(__)~9d9556.md) — Coalesces adjacent text nodes of the receiver that you have explicitly added, optionally including CDATA sections.
