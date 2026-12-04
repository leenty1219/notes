---
title: "CMTimebaseAddTimer(_:timer:runloop:)"
path: /documentation/coremedia/cmtimebaseaddtimer(_:timer:runloop:)
url: https://developer.apple.com/documentation/coremedia/cmtimebaseaddtimer(_:timer:runloop:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseAddTimer(_:timer:runloop:)

*Function*

Adds the timer to the list of timers the timebase manages.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseAddTimer(_ timebase: CMTimebase, timer: CFRunLoopTimer, runloop: CFRunLoop) -> OSStatus
```

## Discussion

The timer must be a repeating runloop timer (with a very long interval at least as long as the constant [`kCMTimebaseVeryLongCFTimeInterval`](kcmtimebaseverylongcftimeinterval.md)) attached to a runloop. The timebase retains the timer, and maintains its “NextFireDate” according to the `CMTime` set using [`CMTimebaseSetTimerNextFireTime(_:timer:fireTime:flags:)`](cmtimebasesettimernextfiretime(__timer_firetime_flags_)~9c6957.md). Until the first call to `CMTimebaseSetTimerNextFireTime`, the system sets the “NextFireDate” to a future time. The function retains the  runloop you specify, which must be the runloop you attached to the timer when you created it. The system uses the retained runloop to call `CFRunLoopWakeUp`() when the timebase modifies the timer’s fire date.

## See Also

### Interacting with Timers

- [`CMTimebaseAddTimerDispatchSource(_:timerSource:)`](cmtimebaseaddtimerdispatchsource(__timersource_)~bac5d5.md) — Adds the timer dispatch source to the list of timers the timebase manages.
- [`CMTimebaseRemoveTimer(_:timer:)`](cmtimebaseremovetimer(__timer_)~8dc827.md) — Removes the timer from the list of timers the timebase manages.
- [`CMTimebaseRemoveTimerDispatchSource(_:timerSource:)`](cmtimebaseremovetimerdispatchsource(__timersource_)~78ee0b.md) — Removes the timer dispatch source from the list of timers the timebase manages.
- [`CMTimebaseSetTimerNextFireTime(_:timer:fireTime:flags:)`](cmtimebasesettimernextfiretime(__timer_firetime_flags_)~9c6957.md) — Sets the time on the timebase’s timeline at which the timer should fire next.
- [`CMTimebaseSetTimerToFireImmediately(_:timer:)`](cmtimebasesettimertofireimmediately(__timer_)~030131.md) — Sets the timer to fire immediately once, overriding any previous timer calls.
- [`CMTimebaseSetTimerDispatchSourceNextFireTime(_:timerSource:fireTime:flags:)`](cmtimebasesettimerdispatchsourcenextfiretime(__timersource_firetime_flags_)~5a398c.md) — Sets the time on the timebase’s timeline at which the timer dispatch source should fire next.
- [`CMTimebaseSetTimerDispatchSourceToFireImmediately(_:timerSource:)`](cmtimebasesettimerdispatchsourcetofireimmediately(__timersource_)~2ab05b.md) — Sets the timer dispatch source to fire immediately once, overriding any previous timer call.
