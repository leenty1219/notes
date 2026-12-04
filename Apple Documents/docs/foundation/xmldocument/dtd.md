---
title: "dtd"
path: /documentation/foundation/xmldocument/dtd
url: https://developer.apple.com/documentation/foundation/xmldocument/dtd
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# dtd

*Instance Property*

Returns an [`XMLDTD`](../xmldtd.md) object representing the internal DTD associated with the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
@NSCopying var dtd: XMLDTD? { get set }
```

## Return Value

An [`XMLDTD`](../xmldtd.md) object representing the internal DTD associated with the receiver or `nil` if no DTD has been associated.

## See Also

### Managing Document Attributes

- [`characterEncoding`](characterencoding.md) — Sets the character encoding of the receiver to `encoding`,
- [`documentContentKind`](documentcontentkind.md) — Sets the kind of output content for the receiver.
- [`isStandalone`](isstandalone.md) — Sets a Boolean value that specifies whether the receiver represents a standalone XML document.
- [`mimeType`](mimetype.md) — Returns the MIME type for the receiver.
- [`version`](version.md) — Sets the version of the receiver’s XML.
