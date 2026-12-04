---
title: "replacePhysicalEntities"
path: /documentation/corefoundation/cfxmlparseroptions/replacephysicalentities
url: https://developer.apple.com/documentation/corefoundation/cfxmlparseroptions/replacephysicalentities
kind: property
module: Core Foundation
platforms: "macOS"
---

# replacePhysicalEntities

*Type Property*

Replaces declared entities like `&lt`;. Note that other than the 5 predefined entities (`lt`, `gt`, `quot`, `amp`, `apos`), these must be defined in the DTD. Currently not supported.

**Availability:** macOS

```swift
static var replacePhysicalEntities: CFXMLParserOptions { get }
```

## See Also

### Constants

- [`validateDocument`](validatedocument.md) — Validates the document against its grammar from the DTD, reporting any errors. Currently not supported.
- [`skipMetaData`](skipmetadata.md) — Silently skip over metadata constructs (the DTD and comments).
- [`skipWhitespace`](skipwhitespace.md)
- [`resolveExternalEntities`](resolveexternalentities.md) — Resolves all external entities.
- [`addImpliedAttributes`](addimpliedattributes.md) — Where the DTD specifies implied attribute-value pairs for a particular element, add those pairs to any occurrences of the element in the element tree. Currently not supported.
- [`allOptions`](alloptions.md) — Makes the parser do the most work, returning only the pure elementtree.
