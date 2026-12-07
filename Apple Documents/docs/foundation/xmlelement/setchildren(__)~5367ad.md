---
title: "setChildren(_:)"
path: /documentation/foundation/xmlelement/setchildren(_:)
url: https://developer.apple.com/documentation/foundation/xmlelement/setchildren(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# setChildren(_:)

*Instance Method*

Sets all child nodes of the receiver at once, replacing any existing children.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func setChildren(_ children: [XMLNode]?)
```

## Parameters

- `children`: An array of `NSXMLElement` objects or [`XMLNode`](../xmlnode.md) objects of kinds [`XMLNode.Kind.element`](../xmlnode/kind-swift.enum/element.md), [`XMLNode.Kind.processingInstruction`](../xmlnode/kind-swift.enum/processinginstruction.md), [`XMLNode.Kind.text`](../xmlnode/kind-swift.enum/text.md), or [`XMLNode.Kind.comment`](../xmlnode/kind-swift.enum/comment.md).

## Discussion

Send this message with `children` as `nil` to remove all child nodes.

## See Also

### Manipulating Child Elements

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node at the end of the receiver’s current list of children.
- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a new child node at a specified location in the receiver’s list of child nodes.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of child nodes at a specified location in the receiver’s list of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node of the receiver identified by a given index.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces a child node at a specified location with another child node.
- [`normalizeAdjacentTextNodesPreservingCDATA(_:)`](normalizeadjacenttextnodespreservingcdata(__)~9d9556.md) — Coalesces adjacent text nodes of the receiver that you have explicitly added, optionally including CDATA sections.
