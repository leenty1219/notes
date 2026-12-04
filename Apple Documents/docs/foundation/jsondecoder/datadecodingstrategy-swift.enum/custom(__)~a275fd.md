---
title: "JSONDecoder.DataDecodingStrategy.custom(_:)"
path: /documentation/foundation/jsondecoder/datadecodingstrategy-swift.enum/custom(_:)
url: https://developer.apple.com/documentation/foundation/jsondecoder/datadecodingstrategy-swift.enum/custom(_:)
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONDecoder.DataDecodingStrategy.custom(_:)

*Case*

The strategy that decodes data using a user-defined function.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@preconcurrency case custom(@Sendable (any Decoder) throws -> Data)
```
