---
title: "schedule(after:tolerance:options:_:)"
path: /documentation/combine/immediatescheduler/schedule(after:tolerance:options:_:)
url: https://developer.apple.com/documentation/combine/immediatescheduler/schedule(after:tolerance:options:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# schedule(after:tolerance:options:_:)

*Instance Method*

Performs the action at some time after the specified date.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func schedule(after date: ImmediateScheduler.SchedulerTimeType, tolerance: ImmediateScheduler.SchedulerTimeType.Stride, options: ImmediateScheduler.SchedulerOptions?, _ action: @escaping () -> Void)
```

## Discussion

The immediate scheduler ignores `date` and performs the action immediately.

## See Also

### Scheduling actions

- [`schedule(after:interval:tolerance:options:_:)`](schedule(after_interval_tolerance_options___)~b2d94d.md) — Performs the action at some time after the specified date, at the specified frequency, optionally taking into account tolerance if possible.
- [`schedule(options:_:)`](schedule(options___)~147d8b.md) — Performs the action at the next possible opportunity.
