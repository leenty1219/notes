---
title: "resolveExternalEntities"
path: /documentation/corefoundation/cfxmlparseroptions/resolveexternalentities
url: https://developer.apple.com/documentation/corefoundation/cfxmlparseroptions/resolveexternalentities
kind: property
module: Core Foundation
platforms: "macOS"
---

# resolveExternalEntities

*Type Property*

Resolves all external entities.

**Availability:** macOS

```swift
static var resolveExternalEntities: CFXMLParserOptions { get }
```

## See Also

### Constants

- [`validateDocument`](validatedocument.md) — Validates the document against its grammar from the DTD, reporting any errors. Currently not supported.
- [`skipMetaData`](skipmetadata.md) — Silently skip over metadata constructs (the DTD and comments).
- [`replacePhysicalEntities`](replacephysicalentities.md) — Replaces declared entities like `&lt`;. Note that other than the 5 predefined entities (`lt`, `gt`, `quot`, `amp`, `apos`), these must be defined in the DTD. Currently not supported.
- [`skipWhitespace`](skipwhitespace.md)
- [`addImpliedAttributes`](addimpliedattributes.md) — Where the DTD specifies implied attribute-value pairs for a particular element, add those pairs to any occurrences of the element in the element tree. Currently not supported.
- [`allOptions`](alloptions.md) — Makes the parser do the most work, returning only the pure elementtree.
