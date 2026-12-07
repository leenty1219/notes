---
title: "Scheduler"
path: /documentation/combine/scheduler
url: https://developer.apple.com/documentation/combine/scheduler
kind: protocol
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Scheduler

*Protocol*

A protocol that defines when and how to execute a closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol Scheduler<SchedulerTimeType>
```

## Mentioned in

- [Receiving and Handling Events with Combine](receiving-and-handling-events-with-combine.md)

## Overview

You can use a scheduler to execute code as soon as possible, or after a future date. Individual scheduler implementations use whatever time-keeping system makes sense for them. Schedulers express this as their `SchedulerTimeType`. Since this type conforms to [`SchedulerTimeIntervalConvertible`](schedulertimeintervalconvertible.md), you can always express these times with the convenience functions like `.milliseconds(500)`. Schedulers can accept options to control how they execute the actions passed to them. These options may control factors like which threads or dispatch queues execute the actions.

## Topics

### Declaring scheduler timekeeping and options

- [`SchedulerTimeType`](scheduler/schedulertimetype.md) — Describes an instant in time for this scheduler.
- [`SchedulerOptions`](scheduler/scheduleroptions.md) — A type that defines options accepted by the scheduler.

### Accessing scheduler time properties

- [`minimumTolerance`](scheduler/minimumtolerance.md) — The minimum tolerance allowed by the scheduler.
- [`now`](scheduler/now.md) — This scheduler’s definition of the current moment in time.

### Scheduling actions

- [`schedule(_:)`](scheduler/schedule(__)~a7b12d.md) — Performs the action at the next possible opportunity, without options.
- [`schedule(after:_:)`](scheduler/schedule(after___)~a00e98.md) — Performs the action at some time after the specified date, using the scheduler’s minimum tolerance.
- [`schedule(after:interval:_:)`](scheduler/schedule(after_interval___)~339e90.md) — Performs the action at some time after the specified date, at the specified frequency, using minimum tolerance possible for this Scheduler.
- [`schedule(after:interval:tolerance:_:)`](scheduler/schedule(after_interval_tolerance___)~dbb190.md) — Performs the action at some time after the specified date, at the specified frequency, taking into account tolerance if possible.
- [`schedule(after:interval:tolerance:options:_:)`](scheduler/schedule(after_interval_tolerance_options___)~b2d94d.md) — Performs the action at some time after the specified date, at the specified frequency, optionally taking into account tolerance if possible.
- [`schedule(after:tolerance:_:)`](scheduler/schedule(after_tolerance___)~37676c.md) — Performs the action at some time after the specified date.
- [`schedule(after:tolerance:options:_:)`](scheduler/schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date.
- [`schedule(options:_:)`](scheduler/schedule(options___)~147d8b.md) — Performs the action at the next possible opportunity.

## Relationships

### Conforming Types

- [`ImmediateScheduler`](immediatescheduler.md) — A scheduler for performing synchronous actions.

## See Also

### Schedulers

- [`ImmediateScheduler`](immediatescheduler.md) — A scheduler for performing synchronous actions.
- [`SchedulerTimeIntervalConvertible`](schedulertimeintervalconvertible.md) — A protocol that provides a scheduler with an expression for relative time.
