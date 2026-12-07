---
title: "SchedulerTimeType"
path: /documentation/combine/scheduler/schedulertimetype
url: https://developer.apple.com/documentation/combine/scheduler/schedulertimetype
kind: associatedtype
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# SchedulerTimeType

*Associated Type*

Describes an instant in time for this scheduler.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
associatedtype SchedulerTimeType : Strideable where Self.SchedulerTimeType.Stride : SchedulerTimeIntervalConvertible
```

## See Also

### Declaring scheduler timekeeping and options

- [`SchedulerOptions`](scheduleroptions.md) — A type that defines options accepted by the scheduler.
