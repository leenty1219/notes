---
title: "Publishers.TimeGroupingStrategy.byTimeOrCount(_:_:_:)"
path: /documentation/combine/publishers/timegroupingstrategy/bytimeorcount(_:_:_:)
url: https://developer.apple.com/documentation/combine/publishers/timegroupingstrategy/bytimeorcount(_:_:_:)
kind: case
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.TimeGroupingStrategy.byTimeOrCount(_:_:_:)

*Case*

A grouping that collects and publishes items periodically or when a buffer reaches a maximum size.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case byTimeOrCount(Context, Context.SchedulerTimeType.Stride, Int)
```

## See Also

### Time groupings

- [`Publishers.TimeGroupingStrategy.byTime(_:_:)`](bytime(____)~5a0048.md) — A grouping that collects and periodically publishes items.
