---
title: "RunLoop.SchedulerOptions"
path: /documentation/foundation/runloop/scheduleroptions
url: https://developer.apple.com/documentation/foundation/runloop/scheduleroptions
kind: struct
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# RunLoop.SchedulerOptions

*Structure*

A set of options that affect the operation of the run loop scheduler.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SchedulerOptions
```

## Overview

The run loop doesn’t support any scheduler options.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Scheduling Combine Publishers

- [`schedule(options:_:)`](schedule(options___)~147d8b.md) — Performs the action at some time after the specified date, using the scheduler’s minimum tolerance.
- [`schedule(after:tolerance:options:_:)`](schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date, using the specified tolerance and options.
- [`schedule(after:interval:tolerance:options:_:)`](schedule(after_interval_tolerance_options___)~b2d94d.md) — Performs the action at some time after the specified date, at the specified frequency, using the specified tolerance and options.
- [`minimumTolerance`](minimumtolerance.md) — The minimum tolerance the run loop scheduler allows.
- [`now`](now.md) — The run loop scheduler’s definition of the current moment in time.
- [`RunLoop.SchedulerTimeType`](schedulertimetype.md) — The scheduler time type that the run loop uses.
