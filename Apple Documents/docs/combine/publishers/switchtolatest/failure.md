---
title: "Publishers.SwitchToLatest.Failure"
path: /documentation/combine/publishers/switchtolatest/failure
url: https://developer.apple.com/documentation/combine/publishers/switchtolatest/failure
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.SwitchToLatest.Failure

*Type Alias*

The kind of errors this publisher might publish.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Failure = P.Failure
```

## Discussion

This publisher produces errors of the type produced by the upstream publisher-of-publishers.

## See Also

### Declaring supporting types

- [`Publishers.SwitchToLatest.Output`](output.md) — The kind of values published by this publisher.
