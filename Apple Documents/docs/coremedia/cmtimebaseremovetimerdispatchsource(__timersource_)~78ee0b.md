---
title: "CMTimebaseRemoveTimerDispatchSource(_:timerSource:)"
path: /documentation/coremedia/cmtimebaseremovetimerdispatchsource(_:timersource:)
url: https://developer.apple.com/documentation/coremedia/cmtimebaseremovetimerdispatchsource(_:timersource:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseRemoveTimerDispatchSource(_:timerSource:)

*Function*

Removes the timer dispatch source from the list of timers the timebase manages.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseRemoveTimerDispatchSource(_ timebase: CMTimebase, timerSource: dispatch_source_t) -> OSStatus
```

## Discussion

The timebase no longer maintains the timer source’s start time. If the system cancels the timer source, the timebase eventually removes it from its list and releases it even if you don’t call this function.

## See Also

### Interacting with Timers

- [`CMTimebaseAddTimer(_:timer:runloop:)`](cmtimebaseaddtimer(__timer_runloop_)~691f4e.md) — Adds the timer to the list of timers the timebase manages.
- [`CMTimebaseAddTimerDispatchSource(_:timerSource:)`](cmtimebaseaddtimerdispatchsource(__timersource_)~bac5d5.md) — Adds the timer dispatch source to the list of timers the timebase manages.
- [`CMTimebaseRemoveTimer(_:timer:)`](cmtimebaseremovetimer(__timer_)~8dc827.md) — Removes the timer from the list of timers the timebase manages.
- [`CMTimebaseSetTimerNextFireTime(_:timer:fireTime:flags:)`](cmtimebasesettimernextfiretime(__timer_firetime_flags_)~9c6957.md) — Sets the time on the timebase’s timeline at which the timer should fire next.
- [`CMTimebaseSetTimerToFireImmediately(_:timer:)`](cmtimebasesettimertofireimmediately(__timer_)~030131.md) — Sets the timer to fire immediately once, overriding any previous timer calls.
- [`CMTimebaseSetTimerDispatchSourceNextFireTime(_:timerSource:fireTime:flags:)`](cmtimebasesettimerdispatchsourcenextfiretime(__timersource_firetime_flags_)~5a398c.md) — Sets the time on the timebase’s timeline at which the timer dispatch source should fire next.
- [`CMTimebaseSetTimerDispatchSourceToFireImmediately(_:timerSource:)`](cmtimebasesettimerdispatchsourcetofireimmediately(__timersource_)~2ab05b.md) — Sets the timer dispatch source to fire immediately once, overriding any previous timer call.
