---
title: "Publishers.RemoveDuplicates.Output"
path: /documentation/combine/publishers/removeduplicates/output
url: https://developer.apple.com/documentation/combine/publishers/removeduplicates/output
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.RemoveDuplicates.Output

*Type Alias*

The kind of values published by this publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Output = Upstream.Output
```

## Discussion

This publisher uses its upstream publisher’s output type.

## See Also

### Declaring supporting types

- [`Publishers.RemoveDuplicates.Failure`](failure.md) — The kind of errors this publisher might publish.
