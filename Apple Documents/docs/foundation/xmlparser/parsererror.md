---
title: "parserError"
path: /documentation/foundation/xmlparser/parsererror
url: https://developer.apple.com/documentation/foundation/xmlparser/parsererror
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# parserError

*Instance Property*

An [`NSError`](../nserror.md) object from which you can obtain information about a parsing error.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var parserError: (any Error)? { get }
```

## Discussion

You may access this property after a parsing operation abnormally terminates to determine the cause of error.

## See Also

### Parsing

- [`parse()`](parse().md) — Starts the event-driven parsing operation.
- [`abortParsing()`](abortparsing().md) — Stops the parser object.
