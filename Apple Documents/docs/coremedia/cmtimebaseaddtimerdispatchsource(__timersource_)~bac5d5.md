---
title: "CMTimebaseAddTimerDispatchSource(_:timerSource:)"
path: /documentation/coremedia/cmtimebaseaddtimerdispatchsource(_:timersource:)
url: https://developer.apple.com/documentation/coremedia/cmtimebaseaddtimerdispatchsource(_:timersource:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseAddTimerDispatchSource(_:timerSource:)

*Function*

Adds the timer dispatch source to the list of timers the timebase manages.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseAddTimerDispatchSource(_ timebase: CMTimebase, timerSource: dispatch_source_t) -> OSStatus
```

## Discussion

You must create the timer source by calling `dispatch_source_create(DISPATCH_SOURCE_TYPE_TIMER, 0, 0, some_dispatch_queue)` and associate an event handler with it from `dispatch_source_set_event_handler(timerSource, some_handler_block)` or `dispatch_source_set_event_handler_f(timerSource, some_handler_function)`. Call `dispatch_resume(timerSource)` because the system creates dispatch sources in a suspended state.

The timebase retains the timer source, and maintains its start time according to the `CMTime` set using [`CMTimebaseSetTimerDispatchSourceNextFireTime(_:timerSource:fireTime:flags:)`](cmtimebasesettimerdispatchsourcenextfiretime(__timersource_firetime_flags_)~5a398c.md). Until the first call to [`CMTimebaseSetTimerDispatchSourceNextFireTime(_:timerSource:fireTime:flags:)`](cmtimebasesettimerdispatchsourcenextfiretime(__timersource_firetime_flags_)~5a398c.md), the system sets the start time to `DISPATCH_TIME_FOREVER`.

For more information on dispatch sources, see [Dispatch Sources](http://developer.apple.com/library/mac/#DOCUMENTATION/General/Conceptual/ConcurrencyProgrammingGuide/GCDWorkQueues/GCDWorkQueues.html).

## See Also

### Interacting with Timers

- [`CMTimebaseAddTimer(_:timer:runloop:)`](cmtimebaseaddtimer(__timer_runloop_)~691f4e.md) — Adds the timer to the list of timers the timebase manages.
- [`CMTimebaseRemoveTimer(_:timer:)`](cmtimebaseremovetimer(__timer_)~8dc827.md) — Removes the timer from the list of timers the timebase manages.
- [`CMTimebaseRemoveTimerDispatchSource(_:timerSource:)`](cmtimebaseremovetimerdispatchsource(__timersource_)~78ee0b.md) — Removes the timer dispatch source from the list of timers the timebase manages.
- [`CMTimebaseSetTimerNextFireTime(_:timer:fireTime:flags:)`](cmtimebasesettimernextfiretime(__timer_firetime_flags_)~9c6957.md) — Sets the time on the timebase’s timeline at which the timer should fire next.
- [`CMTimebaseSetTimerToFireImmediately(_:timer:)`](cmtimebasesettimertofireimmediately(__timer_)~030131.md) — Sets the timer to fire immediately once, overriding any previous timer calls.
- [`CMTimebaseSetTimerDispatchSourceNextFireTime(_:timerSource:fireTime:flags:)`](cmtimebasesettimerdispatchsourcenextfiretime(__timersource_firetime_flags_)~5a398c.md) — Sets the time on the timebase’s timeline at which the timer dispatch source should fire next.
- [`CMTimebaseSetTimerDispatchSourceToFireImmediately(_:timerSource:)`](cmtimebasesettimerdispatchsourcetofireimmediately(__timersource_)~2ab05b.md) — Sets the timer dispatch source to fire immediately once, overriding any previous timer call.
