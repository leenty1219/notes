---
title: "advanced(by:)"
path: /documentation/combine/immediatescheduler/schedulertimetype/advanced(by:)
url: https://developer.apple.com/documentation/combine/immediatescheduler/schedulertimetype/advanced(by:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# advanced(by:)

*Instance Method*

Advances the time by the specified amount; this is meaningless in the context of an immediate scheduler.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func advanced(by n: ImmediateScheduler.SchedulerTimeType.Stride) -> ImmediateScheduler.SchedulerTimeType
```

## Parameters

- `n`: The amount to advance by. The `ImmediateScheduler` ignores this value.

## Return Value

An empty `SchedulerTimeType`.

## See Also

### Calculating time offsets

- [`distance(to:)`](distance(to_)~55ea9d.md) — Returns the distance to another immediate scheduler time; this distance is always `0` in the context of an immediate scheduler.
