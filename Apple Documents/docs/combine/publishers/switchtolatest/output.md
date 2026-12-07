---
title: "Publishers.SwitchToLatest.Output"
path: /documentation/combine/publishers/switchtolatest/output
url: https://developer.apple.com/documentation/combine/publishers/switchtolatest/output
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.SwitchToLatest.Output

*Type Alias*

The kind of values published by this publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Output = P.Output
```

## Discussion

This publisher produces elements of the type produced by the upstream publisher-of-publishers.

## See Also

### Declaring supporting types

- [`Publishers.SwitchToLatest.Failure`](failure.md) — The kind of errors this publisher might publish.
