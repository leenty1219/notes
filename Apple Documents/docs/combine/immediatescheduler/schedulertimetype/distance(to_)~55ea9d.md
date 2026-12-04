---
title: "distance(to:)"
path: /documentation/combine/immediatescheduler/schedulertimetype/distance(to:)
url: https://developer.apple.com/documentation/combine/immediatescheduler/schedulertimetype/distance(to:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# distance(to:)

*Instance Method*

Returns the distance to another immediate scheduler time; this distance is always `0` in the context of an immediate scheduler.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func distance(to other: ImmediateScheduler.SchedulerTimeType) -> ImmediateScheduler.SchedulerTimeType.Stride
```

## Parameters

- `other`: The other scheduler time.

## Return Value

`0`, as a `Stride`.

## See Also

### Calculating time offsets

- [`advanced(by:)`](advanced(by_)~eca6cf.md) — Advances the time by the specified amount; this is meaningless in the context of an immediate scheduler.
