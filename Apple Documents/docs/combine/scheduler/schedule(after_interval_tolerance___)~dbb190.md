---
title: "schedule(after:interval:tolerance:_:)"
path: /documentation/combine/scheduler/schedule(after:interval:tolerance:_:)
url: https://developer.apple.com/documentation/combine/scheduler/schedule(after:interval:tolerance:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# schedule(after:interval:tolerance:_:)

*Instance Method*

Performs the action at some time after the specified date, at the specified frequency, taking into account tolerance if possible.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func schedule(after date: Self.SchedulerTimeType, interval: Self.SchedulerTimeType.Stride, tolerance: Self.SchedulerTimeType.Stride, _ action: @escaping () -> Void) -> any Cancellable
```

## Discussion

The immediate scheduler ignores `date` and performs the action immediately.

## See Also

### Scheduling actions

- [`schedule(_:)`](schedule(__)~a7b12d.md) — Performs the action at the next possible opportunity, without options.
- [`schedule(after:_:)`](schedule(after___)~a00e98.md) — Performs the action at some time after the specified date, using the scheduler’s minimum tolerance.
- [`schedule(after:interval:_:)`](schedule(after_interval___)~339e90.md) — Performs the action at some time after the specified date, at the specified frequency, using minimum tolerance possible for this Scheduler.
- [`schedule(after:interval:tolerance:options:_:)`](schedule(after_interval_tolerance_options___)~b2d94d.md) — Performs the action at some time after the specified date, at the specified frequency, optionally taking into account tolerance if possible.
- [`schedule(after:tolerance:_:)`](schedule(after_tolerance___)~37676c.md) — Performs the action at some time after the specified date.
- [`schedule(after:tolerance:options:_:)`](schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date.
- [`schedule(options:_:)`](schedule(options___)~147d8b.md) — Performs the action at the next possible opportunity.
