---
title: "Publishers.TimeGroupingStrategy.byTime(_:_:)"
path: /documentation/combine/publishers/timegroupingstrategy/bytime(_:_:)
url: https://developer.apple.com/documentation/combine/publishers/timegroupingstrategy/bytime(_:_:)
kind: case
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.TimeGroupingStrategy.byTime(_:_:)

*Case*

A grouping that collects and periodically publishes items.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case byTime(Context, Context.SchedulerTimeType.Stride)
```

## See Also

### Time groupings

- [`Publishers.TimeGroupingStrategy.byTimeOrCount(_:_:_:)`](bytimeorcount(______)~3620de.md) — A grouping that collects and publishes items periodically or when a buffer reaches a maximum size.
