---
title: "xmlData"
path: /documentation/foundation/xmldocument/xmldata
url: https://developer.apple.com/documentation/foundation/xmldocument/xmldata
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# xmlData

*Instance Property*

Returns the XML string representation of the receiver—that is, the entire document—encapsulated in a data object.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var xmlData: Data { get }
```

## Discussion

This method invokes [`xmlData(options:)`](xmldata(options_)~8f0d47.md) with an option of `NSXMLNodeOptionsNone`. The encoding used is based on the value returned from [`characterEncoding`](characterencoding.md) or UTF-8 if no valid encoding is returned by that method.

## See Also

### Writing a Document as XML Data

- [`xmlData(options:)`](xmldata(options_)~8f0d47.md) — Returns the XML string representation of the receiver—that is, the entire document—encapsulated in a data object.
