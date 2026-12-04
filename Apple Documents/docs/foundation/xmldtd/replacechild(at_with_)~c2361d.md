---
title: "replaceChild(at:with:)"
path: /documentation/foundation/xmldtd/replacechild(at:with:)
url: https://developer.apple.com/documentation/foundation/xmldtd/replacechild(at:with:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# replaceChild(at:with:)

*Instance Method*

Replaces a child at a particular index with another child.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func replaceChild(at index: Int, with node: XMLNode)
```

## Parameters

- `index`: An integer identifying the position of a node in the receiver’s list of child nodes.
- `node`: An [`XMLNode`](../xmlnode.md) object to replace the object at `index`.

## Discussion

The replaced child node is released.

## See Also

### Manipulating Child Nodes

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node to the end of the list of existing children.
- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a child node in the receiver’s list of children at a specific location in the list.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of child nodes at a specified location in the receiver’s list of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node at a particular location in the receiver’s list of children.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Removes all existing children of the receiver and replaces them with an array of new child nodes.
