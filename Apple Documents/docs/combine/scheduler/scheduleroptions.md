---
title: "SchedulerOptions"
path: /documentation/combine/scheduler/scheduleroptions
url: https://developer.apple.com/documentation/combine/scheduler/scheduleroptions
kind: associatedtype
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# SchedulerOptions

*Associated Type*

A type that defines options accepted by the scheduler.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
associatedtype SchedulerOptions
```

## Discussion

This type is freely definable by each `Scheduler`. Typically, operations that take a `Scheduler` parameter will also take `SchedulerOptions`.

## See Also

### Declaring scheduler timekeeping and options

- [`SchedulerTimeType`](schedulertimetype.md) — Describes an instant in time for this scheduler.
