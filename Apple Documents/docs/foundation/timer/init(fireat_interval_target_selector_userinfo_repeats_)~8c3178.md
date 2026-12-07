---
title: "init(fireAt:interval:target:selector:userInfo:repeats:)"
path: /documentation/foundation/timer/init(fireat:interval:target:selector:userinfo:repeats:)
url: https://developer.apple.com/documentation/foundation/timer/init(fireat:interval:target:selector:userinfo:repeats:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(fireAt:interval:target:selector:userInfo:repeats:)

*Initializer*

Initializes a timer using the specified object and selector.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(fireAt date: Date, interval ti: TimeInterval, target t: Any, selector s: Selector, userInfo ui: Any?, repeats rep: Bool)
```

## Parameters

- `date`: The time at which the timer should first fire.
- `ti`: For a repeating timer, this parameter contains the number of seconds between firings of the timer. If `ti` is less than or equal to `0.0`, this method chooses the nonnegative value of `0.0001` seconds instead.
- `t`: The object to which to send the message specified by `aSelector` when the timer fires. The timer maintains a strong reference to this object until it (the timer) is invalidated.
- `s`: The message to send to `target` when the timer fires.

  The selector should have the following signature: `timerFireMethod:` (including a colon to indicate that the method takes an argument). The timer passes itself as the argument, thus the method would adopt the following pattern:

  ```objc
- (void)timerFireMethod:(NSTimer *)timer
```
- `ui`: Custom user info for the timer. The timer maintains a strong reference to this object until it (the timer) is invalidated. This parameter may be `nil`.
- `rep`: If [`true`](../../swift/true.md), the timer will repeatedly reschedule itself until invalidated. If [`false`](../../swift/false.md), the timer will be invalidated after it fires.

## Return Value

The receiver, initialized such that, when added to a run loop, it will fire at `date` and then, if `repeats` is [`true`](../../swift/true.md), every `ti` after that.

## Discussion

You must add the new timer to a run loop, using [`add(_:forMode:)`](../runloop/add(__formode_)-392ag~c1f554.md). Upon firing, the timer sends the message `aSelector` to `target`. (If the timer is configured to repeat, there is no need to subsequently re-add the timer to the run loop.)

## See Also

### Creating a Timer

- [`scheduledTimer(withTimeInterval:repeats:block:)`](scheduledtimer(withtimeinterval_repeats_block_)~7f6355.md) — Creates a timer and schedules it on the current run loop in the default mode.
- [`scheduledTimer(timeInterval:target:selector:userInfo:repeats:)`](scheduledtimer(timeinterval_target_selector_userinfo_repeats_)~3a7224.md) — Creates a timer and schedules it on the current run loop in the default mode.
- [`scheduledTimer(timeInterval:invocation:repeats:)`](scheduledtimer(timeinterval_invocation_repeats_)~3bc773.md) — Creates a new timer and schedules it on the current run loop in the default mode.
- [`init(timeInterval:repeats:block:)`](init(timeinterval_repeats_block_)~ec81c2.md) — Initializes a timer object with the specified time interval and block.
- [`init(timeInterval:target:selector:userInfo:repeats:)`](init(timeinterval_target_selector_userinfo_repeats_)~da74ed.md) — Initializes a timer object with the specified object and selector.
- [`init(timeInterval:invocation:repeats:)`](init(timeinterval_invocation_repeats_)~2985c2.md) — Initializes a timer object with the specified invocation object.
- [`init(fire:interval:repeats:block:)`](init(fire_interval_repeats_block_)~e44376.md) — Initializes a timer for the specified date and time interval with the specified block.
