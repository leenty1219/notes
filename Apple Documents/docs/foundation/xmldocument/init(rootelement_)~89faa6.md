---
title: "init(rootElement:)"
path: /documentation/foundation/xmldocument/init(rootelement:)
url: https://developer.apple.com/documentation/foundation/xmldocument/init(rootelement:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(rootElement:)

*Initializer*

Returns an `NSXMLDocument` object initialized with a single child, the root element.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(rootElement element: XMLElement?)
```

## Parameters

- `element`: An [`XMLElement`](../xmlelement.md) object representing an XML element.

## Return Value

An initialized `NSXMLDocument` object, or  `nil` if initialization fails for any reason.

## See Also

### Initializing NSXMLDocument Objects

- [`init(contentsOf:options:)`](init(contentsof_options_)~d45eaa.md) — Initializes and returns an NSXMLDocument object created from the XML or HTML contents of a URL-referenced source
- [`init(data:options:)`](init(data_options_)~d4c873.md) — Initializes and returns an `NSXMLDocument` object created from an [`NSData`](../nsdata.md) object.
- [`init(xmlString:options:)`](init(xmlstring_options_)-65m2r~506a96.md) — Initializes and returns an `NSXMLDocument` object created from a string containing XML markup text.
- [`replacementClass(for:)`](replacementclass(for_)~00c157.md) — Overridden by subclasses to substitute a custom class for an NSXML class that the parser uses to create node instances.
