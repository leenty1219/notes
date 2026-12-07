---
title: "Timer"
path: /documentation/foundation/timer
url: https://developer.apple.com/documentation/foundation/timer
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Timer

*Class*

A timer that fires after a certain time interval has elapsed, sending a specified message to a target object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class Timer
```

## Overview

Timers work in conjunction with run loops. Run loops maintain strong references to their timers, so you don’t have to maintain your own strong reference to a timer after you have added it to a run loop.

To use a timer effectively, you should be aware of how run loops operate. See [Threading Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Multithreading/Introduction/Introduction.html#//apple_ref/doc/uid/10000057i) for more information.

A timer is not a real-time mechanism. If a timer’s firing time occurs during a long run loop callout or while the run loop is in a mode that isn’t monitoring the timer, the timer doesn’t fire until the next time the run loop checks the timer. Therefore, the actual time at which a timer fires can be significantly later. See also [Timer Tolerance](timer.md#Timer-Tolerance).

[`Timer`](timer.md) is toll-free bridged with its Core Foundation counterpart, [`CFRunLoopTimer`](../corefoundation/cfrunlooptimer.md).  See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information.

### Comparing Repeating and Nonrepeating Timers

You specify whether a timer is repeating or nonrepeating at creation time. A nonrepeating timer fires once and then invalidates itself automatically, thereby preventing the timer from firing again. By contrast, a repeating timer fires and then reschedules itself on the same run loop.  A repeating timer always schedules itself based on the scheduled firing time, as opposed to the actual firing time. For example, if a timer is scheduled to fire at a particular time and every 5 seconds after that, the scheduled firing time will always fall on the original 5-second time intervals, even if the actual firing time gets delayed. If the firing time is delayed so far that it passes one or more of the scheduled firing times, the timer is fired only once for that time period; the timer is then rescheduled, after firing, for the next scheduled firing time in the future.

### Timer Tolerance

In iOS 7 and later and macOS 10.9 and later, you can specify a tolerance for a timer ([`tolerance`](timer/tolerance.md)). This flexibility in when a timer fires improves the system’s ability to optimize for increased power savings and responsiveness. The timer may fire at any time between its scheduled fire date and the scheduled fire date plus the tolerance. The timer doesn’t fire before the scheduled fire date. For repeating timers, the next fire date is calculated from the original fire date regardless of tolerance applied at individual fire times, to avoid drift. The default value is zero, which means no additional tolerance is applied. The system reserves the right to apply a small amount of tolerance to certain timers regardless of the value of the [`tolerance`](timer/tolerance.md) property.

As the user of the timer, you can determine the appropriate tolerance for a timer. A general rule, set the tolerance to at least 10% of the interval, for a repeating timer. Even a small amount of tolerance has significant positive impact on the power usage of your application. The system may enforce a maximum value for the tolerance.

### Scheduling Timers in Run Loops

You can register a timer in only one run loop at a time, although it can be added to multiple run loop modes within that run loop. There are three ways to create a timer:

- Use the [`scheduledTimer(timeInterval:invocation:repeats:)`](timer/scheduledtimer(timeinterval_invocation_repeats_)~3bc773.md) or [`scheduledTimer(timeInterval:target:selector:userInfo:repeats:)`](timer/scheduledtimer(timeinterval_target_selector_userinfo_repeats_)~3a7224.md) class method to create the timer and schedule it on the current run loop in the default mode.
- Use the [`init(timeInterval:invocation:repeats:)`](timer/init(timeinterval_invocation_repeats_)~2985c2.md) or [`init(timeInterval:target:selector:userInfo:repeats:)`](timer/init(timeinterval_target_selector_userinfo_repeats_)~da74ed.md) class method to create the timer object without scheduling it on a run loop. (After creating it, you must add the timer to a run loop manually by calling the [`add(_:forMode:)`](runloop/add(__formode_)-392ag~c1f554.md) method of the corresponding [`RunLoop`](runloop.md) object.)
- Allocate the timer and initialize it using the [`init(fireAt:interval:target:selector:userInfo:repeats:)`](timer/init(fireat_interval_target_selector_userinfo_repeats_)~8c3178.md) method. (After creating it, you must add the timer to a run loop manually by calling the [`add(_:forMode:)`](runloop/add(__formode_)-392ag~c1f554.md) method of the corresponding [`RunLoop`](runloop.md) object.)

Once scheduled on a run loop, the timer fires at the specified interval until it is invalidated. A nonrepeating timer invalidates itself immediately after it fires. However, for a repeating timer, you must invalidate the timer object yourself by calling its [`invalidate()`](timer/invalidate().md) method. Calling this method requests the removal of the timer from the current run loop; as a result, you should always call the [`invalidate()`](timer/invalidate().md) method from the same thread on which the timer was installed. Invalidating the timer immediately disables it so that it no longer affects the run loop. The run loop then removes the timer (and the strong reference it had to the timer), either just before the [`invalidate()`](timer/invalidate().md) method returns or at some later point. Once invalidated, timer objects cannot be reused.

After a repeating timer fires, it schedules the next firing for the nearest future date that is an integer multiple of the timer interval after the last scheduled fire date, within the specified [`tolerance`](timer/tolerance.md). If the time taken to call out to perform a selector or invocation is longer than the specified interval, the timer schedules only the next firing; that is, the timer doesn’t attempt to compensate for any missed firings that would have occurred while calling the specified selector or invocation.

### Subclassing Notes

Do not subclass [`Timer`](timer.md).

## Topics

### Creating a Timer

- [`scheduledTimer(withTimeInterval:repeats:block:)`](timer/scheduledtimer(withtimeinterval_repeats_block_)~7f6355.md) — Creates a timer and schedules it on the current run loop in the default mode.
- [`scheduledTimer(timeInterval:target:selector:userInfo:repeats:)`](timer/scheduledtimer(timeinterval_target_selector_userinfo_repeats_)~3a7224.md) — Creates a timer and schedules it on the current run loop in the default mode.
- [`scheduledTimer(timeInterval:invocation:repeats:)`](timer/scheduledtimer(timeinterval_invocation_repeats_)~3bc773.md) — Creates a new timer and schedules it on the current run loop in the default mode.
- [`init(timeInterval:repeats:block:)`](timer/init(timeinterval_repeats_block_)~ec81c2.md) — Initializes a timer object with the specified time interval and block.
- [`init(timeInterval:target:selector:userInfo:repeats:)`](timer/init(timeinterval_target_selector_userinfo_repeats_)~da74ed.md) — Initializes a timer object with the specified object and selector.
- [`init(timeInterval:invocation:repeats:)`](timer/init(timeinterval_invocation_repeats_)~2985c2.md) — Initializes a timer object with the specified invocation object.
- [`init(fire:interval:repeats:block:)`](timer/init(fire_interval_repeats_block_)~e44376.md) — Initializes a timer for the specified date and time interval with the specified block.
- [`init(fireAt:interval:target:selector:userInfo:repeats:)`](timer/init(fireat_interval_target_selector_userinfo_repeats_)~8c3178.md) — Initializes a timer using the specified object and selector.

### Firing a Timer

- [`fire()`](timer/fire().md) — Causes the timer’s message to be sent to its target.

### Stopping a Timer

- [`invalidate()`](timer/invalidate().md) — Stops the timer from ever firing again and requests its removal from its run loop.

### Retrieving Timer Information

- [`isValid`](timer/isvalid.md) — A Boolean value that indicates whether the timer is currently valid.
- [`fireDate`](timer/firedate.md) — The date at which the timer will fire.
- [`timeInterval`](timer/timeinterval.md) — The timer’s time interval, in seconds.
- [`userInfo`](timer/userinfo.md) — The receiver’s `userInfo` object.

### Configuring Firing Tolerance

- [`tolerance`](timer/tolerance.md) — The amount of time after the scheduled fire date that the timer may fire.

### Firing Messages as a Combine Publisher

- [`publish(every:tolerance:on:in:options:)`](timer/publish(every_tolerance_on_in_options_)~e5f62c.md) — Returns a publisher that repeatedly emits the current date on the given interval.
- [`Timer.TimerPublisher`](timer/timerpublisher.md) — A publisher that repeatedly emits the current date on a given interval.

### Initializers

- [`init(fireDate:interval:repeats:block:)`](timer/init(firedate_interval_repeats_block_)~eef5ae.md)
- [`init(fireDate:interval:target:selector:userInfo:repeats:)`](timer/init(firedate_interval_target_selector_userinfo_repeats_)~9336cb.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Run Loop Scheduling

- [`RunLoop`](runloop.md) — The programmatic interface to objects that manage input sources.
