---
title: "publicID"
path: /documentation/foundation/xmlparser/publicid
url: https://developer.apple.com/documentation/foundation/xmlparser/publicid
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# publicID

*Instance Property*

The public identifier of the external entity referenced in the XML document.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var publicID: String? { get }
```

## Discussion

You may access this property once a parsing operation has begun or after an error occurs.

## See Also

### Obtaining Parser State

- [`columnNumber`](columnnumber.md) — The column number of the XML document being processed by the parser.
- [`lineNumber`](linenumber.md) — The line number of the XML document being processed by the parser.
- [`systemID`](systemid.md) — The system identifier of the external entity referenced in the XML document.
