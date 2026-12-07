---
title: "skipWhitespace"
path: /documentation/corefoundation/cfxmlparseroptions/skipwhitespace
url: https://developer.apple.com/documentation/corefoundation/cfxmlparseroptions/skipwhitespace
kind: property
module: Core Foundation
platforms: "macOS"
---

# skipWhitespace

*Type Property*

**Availability:** macOS

```swift
static var skipWhitespace: CFXMLParserOptions { get }
```

## Discussion

Skip over all whitespace that does not abut non-whitespace character data. In other words, given “`<foo>  <bar> blah </bar></foo>`,” the whitespace between foo’s open tag and bar’s open tag would be suppressed, but the whitespace around `blah` would be preserved.

## See Also

### Constants

- [`validateDocument`](validatedocument.md) — Validates the document against its grammar from the DTD, reporting any errors. Currently not supported.
- [`skipMetaData`](skipmetadata.md) — Silently skip over metadata constructs (the DTD and comments).
- [`replacePhysicalEntities`](replacephysicalentities.md) — Replaces declared entities like `&lt`;. Note that other than the 5 predefined entities (`lt`, `gt`, `quot`, `amp`, `apos`), these must be defined in the DTD. Currently not supported.
- [`resolveExternalEntities`](resolveexternalentities.md) — Resolves all external entities.
- [`addImpliedAttributes`](addimpliedattributes.md) — Where the DTD specifies implied attribute-value pairs for a particular element, add those pairs to any occurrences of the element in the element tree. Currently not supported.
- [`allOptions`](alloptions.md) — Makes the parser do the most work, returning only the pure elementtree.
