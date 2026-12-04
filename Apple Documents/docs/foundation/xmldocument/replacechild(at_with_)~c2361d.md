---
title: "replaceChild(at:with:)"
path: /documentation/foundation/xmldocument/replacechild(at:with:)
url: https://developer.apple.com/documentation/foundation/xmldocument/replacechild(at:with:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# replaceChild(at:with:)

*Instance Method*

Replaces the child node of the receiver located at a specified position in its array of children with another node.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func replaceChild(at index: Int, with node: XMLNode)
```

## Parameters

- `index`: An integer identifying a position in the receiver’s array of children. If `index` is less than zero or greater than the number of children minus one, an out-of-bounds exception is raised.
- `node`: An [`XMLNode`](../xmlnode.md) object to replace the one at `index`; it must represent a comment, a processing instruction, or the root element.

## Discussion

The removed `NSXMLNode` object is autoreleased.

## See Also

### Adding and Removing Child Nodes

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node after the last of the receiver’s existing children.
- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a node object at specified position in the receiver’s array of children.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of children at a specified position in the receiver’s array of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node of the receiver located at a specified position in its array of children.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Sets the child nodes of the receiver.
