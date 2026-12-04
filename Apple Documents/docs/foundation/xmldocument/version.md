---
title: "version"
path: /documentation/foundation/xmldocument/version
url: https://developer.apple.com/documentation/foundation/xmldocument/version
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# version

*Instance Property*

Sets the version of the receiver’s XML.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var version: String? { get set }
```

## Parameters

- `version`: A string object identifying the version of the XML.

## Discussion

Currently, the version should be either “1.0 “or “1.1”.

## See Also

### Managing Document Attributes

- [`characterEncoding`](characterencoding.md) — Sets the character encoding of the receiver to `encoding`,
- [`documentContentKind`](documentcontentkind.md) — Sets the kind of output content for the receiver.
- [`dtd`](dtd.md) — Returns an [`XMLDTD`](../xmldtd.md) object representing the internal DTD associated with the receiver.
- [`isStandalone`](isstandalone.md) — Sets a Boolean value that specifies whether the receiver represents a standalone XML document.
- [`mimeType`](mimetype.md) — Returns the MIME type for the receiver.
