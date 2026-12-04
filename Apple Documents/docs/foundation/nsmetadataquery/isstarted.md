---
title: "isStarted"
path: /documentation/foundation/nsmetadataquery/isstarted
url: https://developer.apple.com/documentation/foundation/nsmetadataquery/isstarted
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isStarted

*Instance Property*

A Boolean value that indicates whether the query has started. (read-only)

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isStarted: Bool { get }
```

## Discussion

This property contains [`true`](../../swift/true.md) when the receiver has executed the `startQuery` method; otherwise, [`false`](../../swift/false.md).

## See Also

### Running queries

- [`start()`](start().md) — Attempts to start the query.
- [`isGathering`](isgathering.md) — A Boolean value that indicates whether the receiver is in the initial gathering phase of the query. (read-only)
- [`isStopped`](isstopped.md) — A Boolean value that indicates whether the query has stopped.
- [`stop()`](stop().md) — Stops the receiver’s current query from gathering any further results.
