---
title: "setChildren(_:)"
path: /documentation/foundation/xmldocument/setchildren(_:)
url: https://developer.apple.com/documentation/foundation/xmldocument/setchildren(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# setChildren(_:)

*Instance Method*

Sets the child nodes of the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func setChildren(_ children: [XMLNode]?)
```

## Parameters

- `children`: An array of [`XMLNode`](../xmlnode.md) objects. Each of these objects must represent comments, processing instructions, or the root element; otherwise, an exception is raised. Pass in `nil` to remove all children.

## See Also

### Adding and Removing Child Nodes

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node after the last of the receiver’s existing children.
- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a node object at specified position in the receiver’s array of children.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of children at a specified position in the receiver’s array of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node of the receiver located at a specified position in its array of children.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces the child node of the receiver located at a specified position in its array of children with another node.
