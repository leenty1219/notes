---
title: "init(fire:interval:repeats:block:)"
path: /documentation/foundation/timer/init(fire:interval:repeats:block:)
url: https://developer.apple.com/documentation/foundation/timer/init(fire:interval:repeats:block:)
kind: init
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(fire:interval:repeats:block:)

*Initializer*

Initializes a timer for the specified date and time interval with the specified block.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
convenience init(fire date: Date, interval: TimeInterval, repeats: Bool, block: @escaping @Sendable (Timer) -> Void)
```

## Parameters

- `date`: The time at which the timer should first fire.
- `interval`: For a repeating timer, this parameter contains the number of seconds between firings of the timer. If `interval` is less than or equal to `0.0`, this method chooses the nonnegative value of `0.0001` seconds instead.
- `repeats`: If [`true`](../../swift/true.md), the timer will repeatedly reschedule itself until invalidated. If [`false`](../../swift/false.md), the timer will be invalidated after it fires.
- `block`: A block to be executed when the timer fires. The block takes a single [`Timer`](../timer.md) parameter and has no return value.

## Return Value

A new [`Timer`](../timer.md) object, configured according to the specified parameters.

## Discussion

You must add the new timer to a run loop, using [`add(_:forMode:)`](../runloop/add(__formode_)-392ag~c1f554.md). Upon firing, after `interval` seconds have elapsed, the timer fires, executing `block`. (If the timer is configured to repeat, you don’t need to add the timer to the run loop again.)

## See Also

### Creating a Timer

- [`scheduledTimer(withTimeInterval:repeats:block:)`](scheduledtimer(withtimeinterval_repeats_block_)~7f6355.md) — Creates a timer and schedules it on the current run loop in the default mode.
- [`scheduledTimer(timeInterval:target:selector:userInfo:repeats:)`](scheduledtimer(timeinterval_target_selector_userinfo_repeats_)~3a7224.md) — Creates a timer and schedules it on the current run loop in the default mode.
- [`scheduledTimer(timeInterval:invocation:repeats:)`](scheduledtimer(timeinterval_invocation_repeats_)~3bc773.md) — Creates a new timer and schedules it on the current run loop in the default mode.
- [`init(timeInterval:repeats:block:)`](init(timeinterval_repeats_block_)~ec81c2.md) — Initializes a timer object with the specified time interval and block.
- [`init(timeInterval:target:selector:userInfo:repeats:)`](init(timeinterval_target_selector_userinfo_repeats_)~da74ed.md) — Initializes a timer object with the specified object and selector.
- [`init(timeInterval:invocation:repeats:)`](init(timeinterval_invocation_repeats_)~2985c2.md) — Initializes a timer object with the specified invocation object.
- [`init(fireAt:interval:target:selector:userInfo:repeats:)`](init(fireat_interval_target_selector_userinfo_repeats_)~8c3178.md) — Initializes a timer using the specified object and selector.
