---
title: "schedule(after:interval:tolerance:options:_:)"
path: /documentation/combine/immediatescheduler/schedule(after:interval:tolerance:options:_:)
url: https://developer.apple.com/documentation/combine/immediatescheduler/schedule(after:interval:tolerance:options:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# schedule(after:interval:tolerance:options:_:)

*Instance Method*

Performs the action at some time after the specified date, at the specified frequency, optionally taking into account tolerance if possible.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@discardableResult func schedule(after date: ImmediateScheduler.SchedulerTimeType, interval: ImmediateScheduler.SchedulerTimeType.Stride, tolerance: ImmediateScheduler.SchedulerTimeType.Stride, options: ImmediateScheduler.SchedulerOptions?, _ action: @escaping () -> Void) -> any Cancellable
```

## Discussion

The immediate scheduler ignores `date` and performs the action immediately.

## See Also

### Scheduling actions

- [`schedule(after:tolerance:options:_:)`](schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date.
- [`schedule(options:_:)`](schedule(options___)~147d8b.md) — Performs the action at the next possible opportunity.
