---
title: "Publishers.Concatenate.Output"
path: /documentation/combine/publishers/concatenate/output
url: https://developer.apple.com/documentation/combine/publishers/concatenate/output
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Concatenate.Output

*Type Alias*

The kind of values published by this publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Output = Suffix.Output
```

## Discussion

This publisher uses its source publishers’ output type.

## See Also

### Declaring supporting types

- [`Publishers.Concatenate.Failure`](failure.md) — The kind of errors this publisher might publish.
