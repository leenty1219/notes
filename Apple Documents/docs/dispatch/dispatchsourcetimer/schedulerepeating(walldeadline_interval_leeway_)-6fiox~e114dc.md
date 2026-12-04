---
title: "scheduleRepeating(wallDeadline:interval:leeway:)"
path: /documentation/dispatch/dispatchsourcetimer/schedulerepeating(walldeadline:interval:leeway:)-6fiox
url: https://developer.apple.com/documentation/dispatch/dispatchsourcetimer/schedulerepeating(walldeadline:interval:leeway:)-6fiox
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS, Swift (deprecated 4.0)"
---

# scheduleRepeating(wallDeadline:interval:leeway:)

*Instance Method*

Schedules a repeating timer with the specified time, repeat interval, and leeway values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS, Swift (deprecated 4.0)

```swift
func scheduleRepeating(wallDeadline: DispatchWallTime, interval: Double, leeway: DispatchTimeInterval = .nanoseconds(0))
```

## Parameters

- `wallDeadline`: The time at which to execute the dispatch source’s event handler.
- `interval`: The repeat interval for the timer, specified as a DispatchTimeInterval value. Specify DispatchTimeInterval.never if you want the timer to fire only once.
- `leeway`: The maximum amount of time after `wallDeadline` by which the system may delay the delivery of the timer event.

## Discussion

The system may defer the deliver of timer events to improve power consumption and system performance. The first time the timer fires, the maximum allowable delay is equal to the value in the `leeway` parameter. For subsequent firings, the timer fires at `wallDeadline + (n * repeating)`, and the maximum delay is equal to `min(leeway, repeating/2)`—that is, the smaller of either the `leeway` value or half the value in the `repeating` parameter.

The system may fire a timer sooner than the value in the `wallDeadline` parameter. If you created the timer with the [`strict`](../dispatchsource/timerflags/strict.md) flag, the system makes every effort to observe the provided `leeway` value, even if it is smaller than the current lower limit.

Calling this method on a cancelled dispatch source has no effect.

## See Also

### Deprecated

- [`scheduleOneshot(deadline:leeway:)`](scheduleoneshot(deadline_leeway_)~ba7306.md) — Schedules a timer to fire once with the specified deadline and leeway values. *(deprecated)*
- [`scheduleOneshot(wallDeadline:leeway:)`](scheduleoneshot(walldeadline_leeway_)~f36256.md) — Schedules a timer to fire once with the specified deadline and leeway values. *(deprecated)*
- [`scheduleRepeating(deadline:interval:leeway:)`](schedulerepeating(deadline_interval_leeway_)-3k199~06d32e.md) — Schedules a repeating timer with the specified deadline, repeat interval, and leeway values. *(deprecated)*
- [`scheduleRepeating(deadline:interval:leeway:)`](schedulerepeating(deadline_interval_leeway_)-4wtot~ec7e46.md) — Schedules a repeating timer with the specified deadline, repeat interval, and leeway values. *(deprecated)*
- [`scheduleRepeating(wallDeadline:interval:leeway:)`](schedulerepeating(walldeadline_interval_leeway_)-942p7~a72b04.md) — Schedules a repeating timer with the specified time, repeat interval, and leeway values. *(deprecated)*
