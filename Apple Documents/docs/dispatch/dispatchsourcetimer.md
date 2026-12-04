---
title: "DispatchSourceTimer"
path: /documentation/dispatch/dispatchsourcetimer
url: https://developer.apple.com/documentation/dispatch/dispatchsourcetimer
kind: protocol
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSourceTimer

*Protocol*

A dispatch source that submits the event handler block based on a timer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol DispatchSourceTimer : DispatchSourceProtocol, Sendable
```

## Overview

You do not adopt this protocol in your objects. Instead, use the [`makeTimerSource(flags:queue:)`](dispatchsource/maketimersource(flags_queue_)~82d778.md) method to create an object that adopts this protocol.

## Topics

### Scheduling the Timer Trigger Conditions

- [`schedule(deadline:repeating:leeway:)`](dispatchsourcetimer/schedule(deadline_repeating_leeway_)-hvhp~b69d84.md) — Schedules a timer with the specified deadline, repeat interval, and leeway values.
- [`schedule(deadline:repeating:leeway:)`](dispatchsourcetimer/schedule(deadline_repeating_leeway_)-24w9r~9c4a68.md) — Schedules a timer with the specified deadline, repeat interval, and leeway values.
- [`schedule(wallDeadline:repeating:leeway:)`](dispatchsourcetimer/schedule(walldeadline_repeating_leeway_)-7c4d7~254f3b.md) — Schedules a timer with the specified time, repeat interval, and leeway values.
- [`schedule(wallDeadline:repeating:leeway:)`](dispatchsourcetimer/schedule(walldeadline_repeating_leeway_)-21bay~d773c4.md) — Schedules a timer with the specified time, repeat interval, and leeway values.

### Deprecated

- [`scheduleOneshot(deadline:leeway:)`](dispatchsourcetimer/scheduleoneshot(deadline_leeway_)~ba7306.md) — Schedules a timer to fire once with the specified deadline and leeway values. *(deprecated)*
- [`scheduleOneshot(wallDeadline:leeway:)`](dispatchsourcetimer/scheduleoneshot(walldeadline_leeway_)~f36256.md) — Schedules a timer to fire once with the specified deadline and leeway values. *(deprecated)*
- [`scheduleRepeating(deadline:interval:leeway:)`](dispatchsourcetimer/schedulerepeating(deadline_interval_leeway_)-3k199~06d32e.md) — Schedules a repeating timer with the specified deadline, repeat interval, and leeway values. *(deprecated)*
- [`scheduleRepeating(deadline:interval:leeway:)`](dispatchsourcetimer/schedulerepeating(deadline_interval_leeway_)-4wtot~ec7e46.md) — Schedules a repeating timer with the specified deadline, repeat interval, and leeway values. *(deprecated)*
- [`scheduleRepeating(wallDeadline:interval:leeway:)`](dispatchsourcetimer/schedulerepeating(walldeadline_interval_leeway_)-6fiox~e114dc.md) — Schedules a repeating timer with the specified time, repeat interval, and leeway values. *(deprecated)*
- [`scheduleRepeating(wallDeadline:interval:leeway:)`](dispatchsourcetimer/schedulerepeating(walldeadline_interval_leeway_)-942p7~a72b04.md) — Schedules a repeating timer with the specified time, repeat interval, and leeway values. *(deprecated)*

## Relationships

### Inherits From

- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

## See Also

### Creating a Timer Source

- [`makeTimerSource(flags:queue:)`](dispatchsource/maketimersource(flags_queue_)~82d778.md) — Creates a new dispatch source object for monitoring timer events.
- [`DispatchSource.TimerFlags`](dispatchsource/timerflags.md) — Flags to use when configuring a timer dispatch source.
