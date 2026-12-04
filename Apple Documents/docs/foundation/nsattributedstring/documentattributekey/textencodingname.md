---
title: "textEncodingName"
path: /documentation/foundation/nsattributedstring/documentattributekey/textencodingname
url: https://developer.apple.com/documentation/foundation/nsattributedstring/documentattributekey/textencodingname
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# textEncodingName

*Type Property*

The name of the text encoding to use.

**Availability:** macOS 10.0+

```swift
static let textEncodingName: NSAttributedString.DocumentAttributeKey
```

## Discussion

An [`NSString`](../../nsstring.md) object containing the name, IANA or otherwise, of a text encoding to be used. This attribute is mutually exclusive with [`characterEncoding`](characterencoding.md).

## See Also

### Getting document type keys

- [`documentType`](documenttype.md) — The document type.
- [`fileType`](filetype.md) — The document type for interpreting the document.
