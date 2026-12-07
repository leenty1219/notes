---
title: "init(timeInterval:repeats:block:)"
path: /documentation/foundation/timer/init(timeinterval:repeats:block:)
url: https://developer.apple.com/documentation/foundation/timer/init(timeinterval:repeats:block:)
kind: init
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(timeInterval:repeats:block:)

*Initializer*

Initializes a timer object with the specified time interval and block.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(timeInterval interval: TimeInterval, repeats: Bool, block: @escaping @Sendable (Timer) -> Void)
```

## Parameters

- `interval`: The number of seconds between firings of the timer. If `interval` is less than or equal to `0.0`, this method chooses the nonnegative value of `0.0001` seconds instead.
- `repeats`: If `true`, the timer will repeatedly reschedule itself until invalidated. If `false`, the timer will be invalidated after it fires.
- `block`: A block to be executed when the timer fires. The block takes a single [`Timer`](../timer.md) parameter and has no return value.

## Return Value

A new [`Timer`](../timer.md) object, configured according to the specified parameters.

## Discussion

You must add the new timer to a run loop, using [`add(_:forMode:)`](../runloop/add(__formode_)-392ag~c1f554.md). Then, after `interval` seconds have elapsed, the timer fires, executing `block`. (If the timer is configured to repeat, you don’t need to add the timer to the run loop again.)

## See Also

### Creating a Timer

- [`scheduledTimer(withTimeInterval:repeats:block:)`](scheduledtimer(withtimeinterval_repeats_block_)~7f6355.md) — Creates a timer and schedules it on the current run loop in the default mode.
- [`scheduledTimer(timeInterval:target:selector:userInfo:repeats:)`](scheduledtimer(timeinterval_target_selector_userinfo_repeats_)~3a7224.md) — Creates a timer and schedules it on the current run loop in the default mode.
- [`scheduledTimer(timeInterval:invocation:repeats:)`](scheduledtimer(timeinterval_invocation_repeats_)~3bc773.md) — Creates a new timer and schedules it on the current run loop in the default mode.
- [`init(timeInterval:target:selector:userInfo:repeats:)`](init(timeinterval_target_selector_userinfo_repeats_)~da74ed.md) — Initializes a timer object with the specified object and selector.
- [`init(timeInterval:invocation:repeats:)`](init(timeinterval_invocation_repeats_)~2985c2.md) — Initializes a timer object with the specified invocation object.
- [`init(fire:interval:repeats:block:)`](init(fire_interval_repeats_block_)~e44376.md) — Initializes a timer for the specified date and time interval with the specified block.
- [`init(fireAt:interval:target:selector:userInfo:repeats:)`](init(fireat_interval_target_selector_userinfo_repeats_)~8c3178.md) — Initializes a timer using the specified object and selector.
