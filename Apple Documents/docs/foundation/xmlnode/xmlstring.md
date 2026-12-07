---
title: "xmlString"
path: /documentation/foundation/xmlnode/xmlstring
url: https://developer.apple.com/documentation/foundation/xmlnode/xmlstring
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# xmlString

*Instance Property*

Returns the string representation of the receiver as it would appear in an XML document.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var xmlString: String { get }
```

## Discussion

The returned string includes the string representations of all children. This method invokes [`xmlString(options:)`](xmlstring(options_)~345bc7.md) with an `options` argument of `NSXMLNodeOptionsNone`.

## See Also

### Emitting Node Content

- [`xmlString(options:)`](xmlstring(options_)~345bc7.md) — Returns the string representation of the receiver as it would appear in an XML document, with one or more output options specified.
- [`canonicalXMLStringPreservingComments(_:)`](canonicalxmlstringpreservingcomments(__)~424e08.md) — Returns a string object encapsulating the receiver’s XML in canonical form.
- [`description`](description.md)
