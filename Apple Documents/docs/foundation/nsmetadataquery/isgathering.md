---
title: "isGathering"
path: /documentation/foundation/nsmetadataquery/isgathering
url: https://developer.apple.com/documentation/foundation/nsmetadataquery/isgathering
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isGathering

*Instance Property*

A Boolean value that indicates whether the receiver is in the initial gathering phase of the query. (read-only)

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isGathering: Bool { get }
```

## Discussion

This property contains [`true`](../../swift/true.md) when the query is in the initial gathering phase; otherwise, [`false`](../../swift/false.md).

## See Also

### Running queries

- [`isStarted`](isstarted.md) — A Boolean value that indicates whether the query has started. (read-only)
- [`start()`](start().md) — Attempts to start the query.
- [`isStopped`](isstopped.md) — A Boolean value that indicates whether the query has stopped.
- [`stop()`](stop().md) — Stops the receiver’s current query from gathering any further results.
