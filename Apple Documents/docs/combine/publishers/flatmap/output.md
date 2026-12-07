---
title: "Publishers.FlatMap.Output"
path: /documentation/combine/publishers/flatmap/output
url: https://developer.apple.com/documentation/combine/publishers/flatmap/output
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.FlatMap.Output

*Type Alias*

The kind of values published by this publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Output = NewPublisher.Output
```

## Discussion

This publisher uses the output type declared by the new publisher.

## See Also

### Declaring supporting types

- [`Publishers.FlatMap.Failure`](failure.md) — The kind of errors this publisher might publish.
