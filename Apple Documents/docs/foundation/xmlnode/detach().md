---
title: "detach()"
path: /documentation/foundation/xmlnode/detach()
url: https://developer.apple.com/documentation/foundation/xmlnode/detach()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# detach()

*Instance Method*

Detaches the receiver from its parent node.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func detach()
```

## Discussion

This method is applicable to `NSXMLNode` objects representing elements, text, comments, processing instructions, attributes, and namespaces. Once the node object is detached, you can add it as a child node of another parent.

## See Also

### Navigating the Tree of Nodes

- [`rootDocument`](rootdocument.md) — Returns the [`XMLDocument`](../xmldocument.md) object containing the root element and representing the XML document as a whole.
- [`parent`](parent.md) — Returns the parent node of the receiver.
- [`child(at:)`](child(at_)~4fbdfe.md) — Returns the child node of the receiver at the specified location.
- [`childCount`](childcount.md) — Returns the number of child nodes the receiver has.
- [`children`](children.md) — Returns an immutable array containing the child nodes of the receiver (as `NSXMLNode` objects).
- [`next`](next.md) — Returns the next `NSXMLNode` object in document order.
- [`nextSibling`](nextsibling.md) — Returns the next `NSXMLNode` object that is a sibling node to the receiver.
- [`previous`](previous.md) — Returns the previous `NSXMLNode` object in document order.
- [`previousSibling`](previoussibling.md) — Returns the previous `NSXMLNode` object that is a sibling node to the receiver.
