---
title: "CMTimebase"
path: /documentation/coremedia/cmtimebase-api
url: https://developer.apple.com/documentation/coremedia/cmtimebase-api
kind: collectionGroup
module: Core Media
---

# CMTimebase

*API Collection*

A model of a timeline under application control.

## Overview

A timebase represents a timeline that clients can control by setting the rate and time. Each timebase has either a host clock or a host timebase, and its rate is expressed relative to its host:

- When a timebase has rate 0.0, its time is fixed and doesn’t change as its host’s time changes.
- When a timebase has rate 1.0, its time increases one second as its host’s time increases by one second.
- When a timebase has rate 2.0, its time increases two seconds as its host’s time increases by one second.
- When a timebase has rate -1.0, its time decreases one second as its host’s time increases by one second.

If a timebase has a host timebase, the host timebase’s rate is a factor in determining the timebase’s effective rate. In fact, a timebase’s effective rate is defined as the product of its rate, its host timebase’s rate, its host timebase’s host timebase’s rate, and so on up to the ultimate host clock. This is the rate at which the timebase’s time changes relative to the ultimate host clock.

## Topics

### Creating Timebases

- [`CMTimebaseCreateWithSourceClock(allocator:sourceClock:timebaseOut:)`](cmtimebasecreatewithsourceclock(allocator_sourceclock_timebaseout_)~7bfda6.md) — Creates a timebase by using a source clock.
- [`CMTimebaseCreateWithSourceTimebase(allocator:sourceTimebase:timebaseOut:)`](cmtimebasecreatewithsourcetimebase(allocator_sourcetimebase_timebaseout_)~e6ad53.md) — Creates a timebase by using a source timebase.

### Copying Timebases

- [`CMTimebaseCopySource(_:)`](cmtimebasecopysource(__)~f72273.md) — Returns the immediate source — either a clock or timebase — of a timebase.
- [`CMTimebaseCopySourceClock(_:)`](cmtimebasecopysourceclock(__)~cf5d38.md) — Returns the immediate source clock of a timebase.
- [`CMTimebaseCopySourceTimebase(_:)`](cmtimebasecopysourcetimebase(__)~1b1a30.md) — Returns the immediate source timebase of a timebase.
- [`CMTimebaseCopyUltimateSourceClock(_:)`](cmtimebasecopyultimatesourceclock(__)~f1b51c.md) — Returns the source clock that’s the source of all of a timebase’s source timebases.

### Getting and Setting Time

- [`CMTimebaseGetTime(_:)`](cmtimebasegettime(__)~3d0de8.md) — Returns the current time from a timebase.
- [`CMTimebaseGetTimeWithTimeScale(_:timescale:method:)`](cmtimebasegettimewithtimescale(__timescale_method_)~3cf052.md) — Returns the current time from a timebase in the specified timescale.
- [`CMTimebaseGetTimeAndRate(_:timeOut:rateOut:)`](cmtimebasegettimeandrate(__timeout_rateout_)~5467b1.md) — Returns the current time and rate of a timebase.
- [`CMTimebaseSetTime(_:time:)`](cmtimebasesettime(__time_)~6d16b0.md) — Sets the current time of a timebase.
- [`CMTimebaseSetSourceClock(_:_:)`](cmtimebasesetsourceclock(____)~2fa850.md) — Sets the source clock of a timebase.
- [`CMTimebaseSetSourceTimebase(_:_:)`](cmtimebasesetsourcetimebase(____)~a46c3d.md) — Sets the source timebase of a timebase.
- [`CMTimebaseSetAnchorTime(_:timebaseTime:immediateSourceTime:)`](cmtimebasesetanchortime(__timebasetime_immediatesourcetime_)~93d937.md) — Sets the time of a timebase at a particular host time.

### Getting and Setting the Time Rate

- [`CMTimebaseGetRate(_:)`](cmtimebasegetrate(__)~db0a37.md) — Returns the current rate of a timebase.
- [`CMTimebaseGetEffectiveRate(_:)`](cmtimebasegeteffectiverate(__)~4ea572.md) — Returns the effective rate of a timebase, which combines its rate with the rates of all its host timebases.
- [`CMTimebaseSetRate(_:rate:)`](cmtimebasesetrate(__rate_)~ffc5c2.md) — Sets the rate of a timebase.
- [`CMTimebaseSetRateAndAnchorTime(_:rate:anchorTime:immediateSourceTime:)`](cmtimebasesetrateandanchortime(__rate_anchortime_immediatesourcetime_)~5996d8.md) — Sets the time of a timebase at a particular host time, and changes the rate at exactly that time.

### Interacting with Timers

- [`CMTimebaseAddTimer(_:timer:runloop:)`](cmtimebaseaddtimer(__timer_runloop_)~691f4e.md) — Adds the timer to the list of timers the timebase manages.
- [`CMTimebaseAddTimerDispatchSource(_:timerSource:)`](cmtimebaseaddtimerdispatchsource(__timersource_)~bac5d5.md) — Adds the timer dispatch source to the list of timers the timebase manages.
- [`CMTimebaseRemoveTimer(_:timer:)`](cmtimebaseremovetimer(__timer_)~8dc827.md) — Removes the timer from the list of timers the timebase manages.
- [`CMTimebaseRemoveTimerDispatchSource(_:timerSource:)`](cmtimebaseremovetimerdispatchsource(__timersource_)~78ee0b.md) — Removes the timer dispatch source from the list of timers the timebase manages.
- [`CMTimebaseSetTimerNextFireTime(_:timer:fireTime:flags:)`](cmtimebasesettimernextfiretime(__timer_firetime_flags_)~9c6957.md) — Sets the time on the timebase’s timeline at which the timer should fire next.
- [`CMTimebaseSetTimerToFireImmediately(_:timer:)`](cmtimebasesettimertofireimmediately(__timer_)~030131.md) — Sets the timer to fire immediately once, overriding any previous timer calls.
- [`CMTimebaseSetTimerDispatchSourceNextFireTime(_:timerSource:fireTime:flags:)`](cmtimebasesettimerdispatchsourcenextfiretime(__timersource_firetime_flags_)~5a398c.md) — Sets the time on the timebase’s timeline at which the timer dispatch source should fire next.
- [`CMTimebaseSetTimerDispatchSourceToFireImmediately(_:timerSource:)`](cmtimebasesettimerdispatchsourcetofireimmediately(__timersource_)~2ab05b.md) — Sets the timer dispatch source to fire immediately once, overriding any previous timer call.

### Pausing Time Notifications

- [`CMTimebaseNotificationBarrier(_:)`](cmtimebasenotificationbarrier(__)~be8afe.md) — Requests that the timebase wait until it isn’t posting notifications.

### Data Types

- [`CMTimebase`](cmtimebase.md) — A model of a timeline under application control.
- [`CMSync`](cmsync.md) — A type that represents time syncing.
- [`CMSyncProtocol`](cmsyncprotocol.md) — A type that provides behavior for syncing time.

### Timebase Errors

- [`kCMTimebaseError_MissingRequiredParameter`](kcmtimebaseerror_missingrequiredparameter.md) — A timebase error that indicates a parameter is missing.
- [`kCMTimebaseError_InvalidParameter`](kcmtimebaseerror_invalidparameter.md) — A timebase error that indicates a parameter isn’t valid.
- [`kCMTimebaseError_AllocationFailed`](kcmtimebaseerror_allocationfailed.md) — A timebase error that indicates the memory allocation fails.
- [`kCMTimebaseError_TimerIntervalTooShort`](kcmtimebaseerror_timerintervaltooshort.md) — A timebase error that indicates the time interval is too short.
- [`kCMTimebaseError_ReadOnly`](kcmtimebaseerror_readonly.md) — A timebase error that indicates the system attempts to modify a read-only timebase.

### Constants

- [`CMTimebaseGetTypeID()`](cmtimebasegettypeid().md) — Returns the Core Foundation type identifier that identifies a timebase object.

### Notifications

- [`kCMTimebaseNotificationKey_EventTime`](kcmtimebasenotificationkey_eventtime.md) — A notification that a timebase posts after a discontinuous time jump.

### Deprecations

- [`CMTimebaseSetRateAndAnchorTime(_:rate:anchorTime:immediateMasterTime:)`](cmtimebasesetrateandanchortime(__rate_anchortime_immediatemastertime_)~1182f0.md) *(deprecated)*
- [`CMTimebaseGetMasterTimebase(_:)`](cmtimebasegetmastertimebase(__)~9e4771.md) — Returns the immediate host timebase of a timebase. *(deprecated)*
- [`CMTimebaseGetMasterClock(_:)`](cmtimebasegetmasterclock(__)~06c80e.md) — Returns the immediate host clock of a timebase. *(deprecated)*
- [`CMTimebaseGetMaster(_:)`](cmtimebasegetmaster(__)~a4f0fa.md) — Returns the immediate host (either timebase or clock) of a timebase. *(deprecated)*
- [`CMTimebaseGetUltimateMasterClock(_:)`](cmtimebasegetultimatemasterclock(__)~9f0f13.md) — Returns the host clock that is the host of all of a timebase’s host timebases. *(deprecated)*
- [`CMTimebaseSetMasterClock(_:_:)`](cmtimebasesetmasterclock(____)~7ca308.md) — Sets the time of a timebase at a particular source time. *(deprecated)*
- [`CMTimebaseSetMasterTimebase(_:_:)`](cmtimebasesetmastertimebase(____)~a63524.md) *(deprecated)*
- [`CMTimebaseSetAnchorTime(_:timebaseTime:immediateMasterTime:)`](cmtimebasesetanchortime(__timebasetime_immediatemastertime_)~58cea3.md) — Sets the time of a timebase at a particular source time. *(deprecated)*
- [`CMTimebaseCopyMaster(_:)`](cmtimebasecopymaster(__)~f3c874.md) — Returns the immediate host timebase of a timebase. *(deprecated)*
- [`CMTimebaseCopyMasterClock(_:)`](cmtimebasecopymasterclock(__)~797498.md) — Returns the immediate host clock of a timebase. *(deprecated)*
- [`CMTimebaseCopyMasterTimebase(_:)`](cmtimebasecopymastertimebase(__)~6c945b.md) — Returns the immediate host timebase of a timebase. *(deprecated)*
- [`CMTimebaseCopyUltimateMasterClock(_:)`](cmtimebasecopyultimatemasterclock(__)~2424dd.md) — Returns the host clock that is the host of all of a timebase’s host timebases. *(deprecated)*
- [`CMTimebaseCreateWithMasterClock(allocator:masterClock:timebaseOut:)`](cmtimebasecreatewithmasterclock(allocator_masterclock_timebaseout_)~c2c6a1.md) — Creates a timebase by using a primary clock. *(deprecated)*
- [`CMTimebaseCreateWithMasterTimebase(allocator:masterTimebase:timebaseOut:)`](cmtimebasecreatewithmastertimebase(allocator_mastertimebase_timebaseout_)~1bae03.md) — Creates a timebase by using a host timebase. *(deprecated)*

## See Also

### Media Synchronization

- [CMClock](cmclock-api.md) — A reference clock you use to synchronize applications and devices.
- [CMAudioClock](cmaudioclock-api.md) — A specialized reference clock that synchronizes with audio sources.
