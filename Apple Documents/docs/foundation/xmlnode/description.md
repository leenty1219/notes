---
title: "description"
path: /documentation/foundation/xmlnode/description
url: https://developer.apple.com/documentation/foundation/xmlnode/description
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# description

*Instance Property*

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var description: String { get }
```

## Discussion

Used for debugging. May give more information than XMLString.

## See Also

### Emitting Node Content

- [`xmlString`](xmlstring.md) — Returns the string representation of the receiver as it would appear in an XML document.
- [`xmlString(options:)`](xmlstring(options_)~345bc7.md) — Returns the string representation of the receiver as it would appear in an XML document, with one or more output options specified.
- [`canonicalXMLStringPreservingComments(_:)`](canonicalxmlstringpreservingcomments(__)~424e08.md) — Returns a string object encapsulating the receiver’s XML in canonical form.
