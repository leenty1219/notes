---
title: "schedule(options:_:)"
path: /documentation/foundation/runloop/schedule(options:_:)
url: https://developer.apple.com/documentation/foundation/runloop/schedule(options:_:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# schedule(options:_:)

*Instance Method*

Performs the action at some time after the specified date, using the scheduler’s minimum tolerance.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func schedule(options: RunLoop.SchedulerOptions?, _ action: @escaping () -> Void)
```

## See Also

### Scheduling Combine Publishers

- [`schedule(after:tolerance:options:_:)`](schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date, using the specified tolerance and options.
- [`schedule(after:interval:tolerance:options:_:)`](schedule(after_interval_tolerance_options___)~b2d94d.md) — Performs the action at some time after the specified date, at the specified frequency, using the specified tolerance and options.
- [`minimumTolerance`](minimumtolerance.md) — The minimum tolerance the run loop scheduler allows.
- [`now`](now.md) — The run loop scheduler’s definition of the current moment in time.
- [`RunLoop.SchedulerTimeType`](schedulertimetype.md) — The scheduler time type that the run loop uses.
- [`RunLoop.SchedulerOptions`](scheduleroptions.md) — A set of options that affect the operation of the run loop scheduler.
