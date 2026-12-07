---
title: "Publishers.RemoveDuplicates.Failure"
path: /documentation/combine/publishers/removeduplicates/failure
url: https://developer.apple.com/documentation/combine/publishers/removeduplicates/failure
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.RemoveDuplicates.Failure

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

- [`Publishers.RemoveDuplicates.Output`](output.md) — The kind of values published by this publisher.
