---
title: "isStandalone"
path: /documentation/foundation/xmldocument/isstandalone
url: https://developer.apple.com/documentation/foundation/xmldocument/isstandalone
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# isStandalone

*Instance Property*

Sets a Boolean value that specifies whether the receiver represents a standalone XML document.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var isStandalone: Bool { get set }
```

## Parameters

- `standalone`: [`true`](../../swift/true.md) if the receiver represents a standalone XML document, [`false`](../../swift/false.md) otherwise.

## Discussion

A standalone document does not have an external DTD associated with it.

## See Also

### Managing Document Attributes

- [`characterEncoding`](characterencoding.md) — Sets the character encoding of the receiver to `encoding`,
- [`documentContentKind`](documentcontentkind.md) — Sets the kind of output content for the receiver.
- [`dtd`](dtd.md) — Returns an [`XMLDTD`](../xmldtd.md) object representing the internal DTD associated with the receiver.
- [`mimeType`](mimetype.md) — Returns the MIME type for the receiver.
- [`version`](version.md) — Sets the version of the receiver’s XML.
