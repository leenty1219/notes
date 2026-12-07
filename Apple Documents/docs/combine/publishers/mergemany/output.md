---
title: "Publishers.MergeMany.Output"
path: /documentation/combine/publishers/mergemany/output
url: https://developer.apple.com/documentation/combine/publishers/mergemany/output
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.MergeMany.Output

*Type Alias*

The kind of values published by this publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Output = Upstream.Output
```

## Discussion

This publisher uses its upstream publishers’ common output type.

## See Also

### Declaring supporting types

- [`Publishers.MergeMany.Failure`](failure.md) — The kind of errors this publisher might publish.
