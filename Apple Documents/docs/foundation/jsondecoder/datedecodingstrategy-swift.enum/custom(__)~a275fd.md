---
title: "JSONDecoder.DateDecodingStrategy.custom(_:)"
path: /documentation/foundation/jsondecoder/datedecodingstrategy-swift.enum/custom(_:)
url: https://developer.apple.com/documentation/foundation/jsondecoder/datedecodingstrategy-swift.enum/custom(_:)
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONDecoder.DateDecodingStrategy.custom(_:)

*Case*

The strategy that formats custom dates by calling a user-defined function.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@preconcurrency case custom(@Sendable (any Decoder) throws -> Date)
```

## See Also

### Custom Formats

- [`JSONDecoder.DateDecodingStrategy.formatted(_:)`](formatted(__)~a4aaa2.md) — The strategy that defers formatting settings to a supplied date formatter.
