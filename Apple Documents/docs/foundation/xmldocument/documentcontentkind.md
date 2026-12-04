---
title: "documentContentKind"
path: /documentation/foundation/xmldocument/documentcontentkind
url: https://developer.apple.com/documentation/foundation/xmldocument/documentcontentkind
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# documentContentKind

*Instance Property*

Sets the kind of output content for the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var documentContentKind: XMLDocument.ContentKind { get set }
```

## Parameters

- `kind`: An `enum` constant identifying a kind of document content. The valid NSXMLDocumentContentKind constants are `NSXMLDocumentXMLKind`, `NSXMLDocumentXHTMLKind`, `NSXMLDocumentHTMLKind`, and `NSXMLDocumentTextKind`.

## Discussion

Most of the differences among document-content kind have to do with the handling of content-less tags such as `<br>`.

## See Also

### Managing Document Attributes

- [`characterEncoding`](characterencoding.md) — Sets the character encoding of the receiver to `encoding`,
- [`dtd`](dtd.md) — Returns an [`XMLDTD`](../xmldtd.md) object representing the internal DTD associated with the receiver.
- [`isStandalone`](isstandalone.md) — Sets a Boolean value that specifies whether the receiver represents a standalone XML document.
- [`mimeType`](mimetype.md) — Returns the MIME type for the receiver.
- [`version`](version.md) — Sets the version of the receiver’s XML.
