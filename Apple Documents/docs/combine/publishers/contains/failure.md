---
title: "Publishers.Contains.Failure"
path: /documentation/combine/publishers/contains/failure
url: https://developer.apple.com/documentation/combine/publishers/contains/failure
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Contains.Failure

*Type Alias*

The kind of errors this publisher might publish.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Failure = Upstream.Failure
```

## Discussion

This publisher uses its upstream publisher’s failure type.

## See Also

### Declaring supporting types

- [`Publishers.Contains.Output`](output-swift.typealias.md) — The kind of values published by this publisher.
