---
title: "scheduledTimer(timeInterval:target:selector:userInfo:repeats:)"
path: /documentation/foundation/timer/scheduledtimer(timeinterval:target:selector:userinfo:repeats:)
url: https://developer.apple.com/documentation/foundation/timer/scheduledtimer(timeinterval:target:selector:userinfo:repeats:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# scheduledTimer(timeInterval:target:selector:userInfo:repeats:)

*Type Method*

Creates a timer and schedules it on the current run loop in the default mode.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func scheduledTimer(timeInterval ti: TimeInterval, target aTarget: Any, selector aSelector: Selector, userInfo: Any?, repeats yesOrNo: Bool) -> Timer
```

## Parameters

- `ti`: The number of seconds between firings of the timer. If `ti` is less than or equal to `0.0`, this method chooses the nonnegative value of `0.0001` seconds instead.
- `aTarget`: The object to which to send the message specified by `aSelector` when the timer fires. The timer maintains a strong reference to `target` until it (the timer) is invalidated.
- `aSelector`: The message to send to `target` when the timer fires.

  The selector should have the following signature: `timerFireMethod:` (including a colon to indicate that the method takes an argument). The timer passes itself as the argument, thus the method would adopt the following pattern:

  ```objc
- (void)timerFireMethod:(NSTimer *)timer
```
- `userInfo`: The user info for the timer. The timer maintains a strong reference to this object until it (the timer) is invalidated. This parameter may be `nil`.
- `yesOrNo`: If [`true`](../../swift/true.md), the timer will repeatedly reschedule itself until invalidated. If [`false`](../../swift/false.md), the timer will be invalidated after it fires.

## Return Value

A new `NSTimer` object, configured according to the specified parameters.

## Discussion

After `ti` seconds have elapsed, the timer fires, sending the message `aSelector` to `target`.

## See Also

### Creating a Timer

- [`scheduledTimer(withTimeInterval:repeats:block:)`](scheduledtimer(withtimeinterval_repeats_block_)~7f6355.md) — Creates a timer and schedules it on the current run loop in the default mode.
- [`scheduledTimer(timeInterval:invocation:repeats:)`](scheduledtimer(timeinterval_invocation_repeats_)~3bc773.md) — Creates a new timer and schedules it on the current run loop in the default mode.
- [`init(timeInterval:repeats:block:)`](init(timeinterval_repeats_block_)~ec81c2.md) — Initializes a timer object with the specified time interval and block.
- [`init(timeInterval:target:selector:userInfo:repeats:)`](init(timeinterval_target_selector_userinfo_repeats_)~da74ed.md) — Initializes a timer object with the specified object and selector.
- [`init(timeInterval:invocation:repeats:)`](init(timeinterval_invocation_repeats_)~2985c2.md) — Initializes a timer object with the specified invocation object.
- [`init(fire:interval:repeats:block:)`](init(fire_interval_repeats_block_)~e44376.md) — Initializes a timer for the specified date and time interval with the specified block.
- [`init(fireAt:interval:target:selector:userInfo:repeats:)`](init(fireat_interval_target_selector_userinfo_repeats_)~8c3178.md) — Initializes a timer using the specified object and selector.
