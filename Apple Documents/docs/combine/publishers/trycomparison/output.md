---
title: "Publishers.TryComparison.Output"
path: /documentation/combine/publishers/trycomparison/output
url: https://developer.apple.com/documentation/combine/publishers/trycomparison/output
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.TryComparison.Output

*Type Alias*

The kind of values published by this publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Output = Upstream.Output
```

## Discussion

This publisher uses its upsteam publisher’s output type.

## See Also

### Declaring supporting types

- [`Publishers.TryComparison.Failure`](failure.md) — The kind of errors this publisher might publish.
