---
title: "scheduleOneshot(wallDeadline:leeway:)"
path: /documentation/dispatch/dispatchsourcetimer/scheduleoneshot(walldeadline:leeway:)
url: https://developer.apple.com/documentation/dispatch/dispatchsourcetimer/scheduleoneshot(walldeadline:leeway:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS, Swift (deprecated 4.0)"
---

# scheduleOneshot(wallDeadline:leeway:)

*Instance Method*

Schedules a timer to fire once with the specified deadline and leeway values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS, Swift (deprecated 4.0)

```swift
func scheduleOneshot(wallDeadline: DispatchWallTime, leeway: DispatchTimeInterval = .nanoseconds(0))
```

## Parameters

- `wallDeadline`: The time at which to execute the dispatch source’s event handler.
- `leeway`: The maximum amount of time after deadline by which the system may delay the delivery of the timer event.

## Discussion

The system may defer the deliver of timer events to improve power consumption and system performance. The first time the timer fires, the maximum allowable delay is equal to the value in the `leeway` parameter.

The system may fire a timer sooner than the value in the `deadline` parameter. If you created the timer with the [`strict`](../dispatchsource/timerflags/strict.md) flag, the system makes every effort to observe the provided `leeway` value, even if it is smaller than the current lower limit.

Calling this method on a cancelled dispatch source has no effect.

## See Also

### Deprecated

- [`scheduleOneshot(deadline:leeway:)`](scheduleoneshot(deadline_leeway_)~ba7306.md) — Schedules a timer to fire once with the specified deadline and leeway values. *(deprecated)*
- [`scheduleRepeating(deadline:interval:leeway:)`](schedulerepeating(deadline_interval_leeway_)-3k199~06d32e.md) — Schedules a repeating timer with the specified deadline, repeat interval, and leeway values. *(deprecated)*
- [`scheduleRepeating(deadline:interval:leeway:)`](schedulerepeating(deadline_interval_leeway_)-4wtot~ec7e46.md) — Schedules a repeating timer with the specified deadline, repeat interval, and leeway values. *(deprecated)*
- [`scheduleRepeating(wallDeadline:interval:leeway:)`](schedulerepeating(walldeadline_interval_leeway_)-6fiox~e114dc.md) — Schedules a repeating timer with the specified time, repeat interval, and leeway values. *(deprecated)*
- [`scheduleRepeating(wallDeadline:interval:leeway:)`](schedulerepeating(walldeadline_interval_leeway_)-942p7~a72b04.md) — Schedules a repeating timer with the specified time, repeat interval, and leeway values. *(deprecated)*
