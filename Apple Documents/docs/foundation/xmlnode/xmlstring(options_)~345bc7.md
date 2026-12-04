---
title: "xmlString(options:)"
path: /documentation/foundation/xmlnode/xmlstring(options:)
url: https://developer.apple.com/documentation/foundation/xmlnode/xmlstring(options:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# xmlString(options:)

*Instance Method*

Returns the string representation of the receiver as it would appear in an XML document, with one or more output options specified.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func xmlString(options: XMLNode.Options = []) -> String
```

## Parameters

- `options`: One or more `enum` constants identifying an output option; bit-OR multiple constants together.  See Constants for a list of valid constants for specifying output options.

## Discussion

The returned string includes the string representations of all children.

## See Also

### Emitting Node Content

- [`xmlString`](xmlstring.md) — Returns the string representation of the receiver as it would appear in an XML document.
- [`canonicalXMLStringPreservingComments(_:)`](canonicalxmlstringpreservingcomments(__)~424e08.md) — Returns a string object encapsulating the receiver’s XML in canonical form.
- [`description`](description.md)
