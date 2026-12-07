---
title: "abortParsing()"
path: /documentation/foundation/xmlparser/abortparsing()
url: https://developer.apple.com/documentation/foundation/xmlparser/abortparsing()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# abortParsing()

*Instance Method*

Stops the parser object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func abortParsing()
```

## Discussion

If you invoke this method, the delegate, if it implements [`parser(_:parseErrorOccurred:)`](../xmlparserdelegate/parser(__parseerroroccurred_)~1564d1.md), is informed of the cancelled parsing operation.

## See Also

### Parsing

- [`parse()`](parse().md) — Starts the event-driven parsing operation.
- [`parserError`](parsererror.md) — An [`NSError`](../nserror.md) object from which you can obtain information about a parsing error.
