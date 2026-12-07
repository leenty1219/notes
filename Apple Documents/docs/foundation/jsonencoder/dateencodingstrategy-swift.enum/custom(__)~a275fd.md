---
title: "JSONEncoder.DateEncodingStrategy.custom(_:)"
path: /documentation/foundation/jsonencoder/dateencodingstrategy-swift.enum/custom(_:)
url: https://developer.apple.com/documentation/foundation/jsonencoder/dateencodingstrategy-swift.enum/custom(_:)
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONEncoder.DateEncodingStrategy.custom(_:)

*Case*

The strategy that formats custom dates by calling a user-defined function.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@preconcurrency case custom(@Sendable (Date, any Encoder) throws -> Void)
```

## Parameters

- `custom`: A closure that receives the data to encode and the encoder instance to encode to.

## Discussion

If the user-defined function throws, the error propagates upward.

If the user-defined function doesn’t perform any encoding at all, the encoder produces an empty JSON object instead.

## See Also

### Custom Formats

- [`JSONEncoder.DateEncodingStrategy.formatted(_:)`](formatted(__)~a4aaa2.md) — The strategy that defers formatting settings to a supplied date formatter.
