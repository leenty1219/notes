---
title: "setRootElement(_:)"
path: /documentation/foundation/xmldocument/setrootelement(_:)
url: https://developer.apple.com/documentation/foundation/xmldocument/setrootelement(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# setRootElement(_:)

*Instance Method*

Set the root element of the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func setRootElement(_ root: XMLElement)
```

## Parameters

- `root`: An [`XMLNode`](../xmlnode.md) object that is to be the root element.

## Discussion

As a side effect, this method removes all other children, including `NSXMLNode` objects representing comments and processing-instructions.

## See Also

### Managing the Root Element

- [`rootElement()`](rootelement().md) — Returns the root element of the receiver.
