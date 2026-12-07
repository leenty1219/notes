---
title: "mimeType"
path: /documentation/foundation/xmldocument/mimetype
url: https://developer.apple.com/documentation/foundation/xmldocument/mimetype
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# mimeType

*Instance Property*

Returns the MIME type for the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var mimeType: String? { get set }
```

## Return Value

The MIME type for the receiver (for example, “text/xml”).

## Discussion

MIME types are assigned by IANA (see [http://www.iana.org/assignments/media-types/index.html](http://www.iana.org/assignments/media-types/index.html)).

## See Also

### Managing Document Attributes

- [`characterEncoding`](characterencoding.md) — Sets the character encoding of the receiver to `encoding`,
- [`documentContentKind`](documentcontentkind.md) — Sets the kind of output content for the receiver.
- [`dtd`](dtd.md) — Returns an [`XMLDTD`](../xmldtd.md) object representing the internal DTD associated with the receiver.
- [`isStandalone`](isstandalone.md) — Sets a Boolean value that specifies whether the receiver represents a standalone XML document.
- [`version`](version.md) — Sets the version of the receiver’s XML.
