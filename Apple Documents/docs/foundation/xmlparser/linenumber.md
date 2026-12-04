---
title: "lineNumber"
path: /documentation/foundation/xmlparser/linenumber
url: https://developer.apple.com/documentation/foundation/xmlparser/linenumber
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# lineNumber

*Instance Property*

The line number of the XML document being processed by the parser.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var lineNumber: Int { get }
```

## Discussion

You may access this property once a parsing operation has begun or after an error occurs.

## See Also

### Obtaining Parser State

- [`columnNumber`](columnnumber.md) — The column number of the XML document being processed by the parser.
- [`publicID`](publicid.md) — The public identifier of the external entity referenced in the XML document.
- [`systemID`](systemid.md) — The system identifier of the external entity referenced in the XML document.
