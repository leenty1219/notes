---
title: "CMTimebaseSetTimerToFireImmediately(_:timer:)"
path: /documentation/coremedia/cmtimebasesettimertofireimmediately(_:timer:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasesettimertofireimmediately(_:timer:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseSetTimerToFireImmediately(_:timer:)

*Function*

Sets the timer to fire immediately once, overriding any previous timer calls.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseSetTimerToFireImmediately(_ timebase: CMTimebase, timer: CFRunLoopTimer) -> OSStatus
```

## Discussion

The timer must be on the list of timers managed by the timebase. This is equivalent to calling `CFRunLoopTimerSetNextFireDate( timer, CFAbsoluteTimeGetCurrent() );` except that the timebase gets to know that it shouldn’t interfere.

## See Also

### Interacting with Timers

- [`CMTimebaseAddTimer(_:timer:runloop:)`](cmtimebaseaddtimer(__timer_runloop_)~691f4e.md) — Adds the timer to the list of timers the timebase manages.
- [`CMTimebaseAddTimerDispatchSource(_:timerSource:)`](cmtimebaseaddtimerdispatchsource(__timersource_)~bac5d5.md) — Adds the timer dispatch source to the list of timers the timebase manages.
- [`CMTimebaseRemoveTimer(_:timer:)`](cmtimebaseremovetimer(__timer_)~8dc827.md) — Removes the timer from the list of timers the timebase manages.
- [`CMTimebaseRemoveTimerDispatchSource(_:timerSource:)`](cmtimebaseremovetimerdispatchsource(__timersource_)~78ee0b.md) — Removes the timer dispatch source from the list of timers the timebase manages.
- [`CMTimebaseSetTimerNextFireTime(_:timer:fireTime:flags:)`](cmtimebasesettimernextfiretime(__timer_firetime_flags_)~9c6957.md) — Sets the time on the timebase’s timeline at which the timer should fire next.
- [`CMTimebaseSetTimerDispatchSourceNextFireTime(_:timerSource:fireTime:flags:)`](cmtimebasesettimerdispatchsourcenextfiretime(__timersource_firetime_flags_)~5a398c.md) — Sets the time on the timebase’s timeline at which the timer dispatch source should fire next.
- [`CMTimebaseSetTimerDispatchSourceToFireImmediately(_:timerSource:)`](cmtimebasesettimerdispatchsourcetofireimmediately(__timersource_)~2ab05b.md) — Sets the timer dispatch source to fire immediately once, overriding any previous timer call.
