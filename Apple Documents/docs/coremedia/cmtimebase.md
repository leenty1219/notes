---
title: "CMTimebase"
path: /documentation/coremedia/cmtimebase
url: https://developer.apple.com/documentation/coremedia/cmtimebase
kind: class
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebase

*Class*

A model of a timeline under application control.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
class CMTimebase
```

## Topics

### Timebases

- [`farFuture`](cmtimebase/farfuture.md) — A time far into the future that represents the year 2257.
- [`veryLongTimeInterval`](cmtimebase/verylongtimeinterval.md) — A time far into the future that represents 256 years.

### Inspecting Timebases

- [`time`](cmtimebase/time.md) — The current time.
- [`rate`](cmtimebase/rate.md) — The current rate relative to its immediate primary clock or timebase.
- [`source`](cmtimebase/source.md) — The immediate source that represents the clock or timebase.
- [`sourceClock`](cmtimebase/sourceclock.md) — Returns the immediate source clock, if any.
- [`sourceTimebase`](cmtimebase/sourcetimebase.md) — Returns the immediate source timebase, if any.
- [`effectiveRate`](cmtimebase/effectiverate.md) — The effective rate that combines its rate with the rates of all its primary timebases.
- [`timeAndRate`](cmtimebase/timeandrate.md) — Returns the current time and rate.
- [`ultimateSourceClock`](cmtimebase/ultimatesourceclock.md) — Returns the source clock that’s the source of all the other source timebases.

### Adding and Removing Timers

- [`addTimer(_:on:)`](cmtimebase/addtimer(__on_)~496f84.md) — Adds the timer to the list of timers the timebase manages.
- [`addTimer(_:)`](cmtimebase/addtimer(__)~3034da.md) — Adds the timer dispatch source to the list of timers the timebase manages.
- [`removeTimer(_:)`](cmtimebase/removetimer(__)-4f6re~f11bf9.md) — Removes the timer from the list of timers the timebase manages.
- [`removeTimer(_:)`](cmtimebase/removetimer(__)-448o2~bf0151.md) — Removes the timer dispatch source from the list of timers the timebase manages.

### Getting and Setting Time

- [`setTime(_:)`](cmtimebase/settime(__)~c1ecc1.md) — Sets the current time.
- [`time(withTimescale:rounding:)`](cmtimebase/time(withtimescale_rounding_)~c34fbb.md) — Returns the current time in the timescale you request.

### Getting and Setting the Timebase Rate

- [`setRate(_:)`](cmtimebase/setrate(__)~578e4b.md) — Sets the rate.
- [`setRateAndAnchorTime(rate:anchorTime:referenceTime:)`](cmtimebase/setrateandanchortime(rate_anchortime_referencetime_)~0acdf9.md) — Sets the time at a particular primary time, and changes the rate at exactly that time.

### Setting Timers

- [`setTimerNextFireTime(_:fireTime:)`](cmtimebase/settimernextfiretime(__firetime_)-13hjt~76b481.md) — Sets the time on the timebase’s timeline at which the timer should fire next.
- [`setTimerNextFireTime(_:fireTime:)`](cmtimebase/settimernextfiretime(__firetime_)-2yvaa~735ea5.md) — Sets the time on the timebase’s timeline at which the timer dispatch source should fire next.
- [`setTimerToFireImmediately(_:)`](cmtimebase/settimertofireimmediately(__)-9t3wi~c60940.md) — Sets the timer to fire immediately once, overriding any previous calls.
- [`setTimerToFireImmediately(_:)`](cmtimebase/settimertofireimmediately(__)-4903g~44a182.md) — Sets the timer dispatch source to fire immediately once, overriding any previous calls.

### Pausing Time Notifications

- [`notificationBarrier()`](cmtimebase/notificationbarrier().md) — Requests that the timebase wait until it isn’t posting notifications.

### Setting the Anchor Time

- [`setAnchorTime(_:referenceTime:)`](cmtimebase/setanchortime(__referencetime_)~cf7f6d.md) — Sets the time at a particular source time.

### Notifications

- [`effectiveRateChanged`](cmtimebase/effectiveratechanged.md) — A notification that posts by a timebase after the effective rate changes.
- [`timeJumped`](cmtimebase/timejumped.md) — A notification that posts by a timebase after a discontinuous time jump.

### Constants

- [`CMTimebase.Error`](cmtimebase/error.md) — Constants that describe timebase errors.
- [`CMTimebase.NotificationKey`](cmtimebase/notificationkey.md) — Constants that describe notification keys.
- [`typeID`](cmtimebase/typeid.md) — A Core Foundation type identifier that represents a timebase object.

### Deprecations

- [`master`](cmtimebase/master.md)
- [`masterClock`](cmtimebase/masterclock.md)
- [`masterTimebase`](cmtimebase/mastertimebase.md)
- [`ultimateMasterClock`](cmtimebase/ultimatemasterclock.md)

### Initializers

- [`init(referencing:)`](cmtimebase/init(referencing_)~e960e6.md)

### Type Aliases

- [`CMTimebase.T`](cmtimebase/t.md)

### Default Implementations

- [CMSyncProtocol Implementations](cmtimebase/cmsyncprotocol-implementations.md)

## Relationships

### Conforms To

- [`CMSyncProtocol`](cmsyncprotocol.md) — A type that provides behavior for syncing time.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CMSync`](cmsync.md) — A type that represents time syncing.
- [`CMSyncProtocol`](cmsyncprotocol.md) — A type that provides behavior for syncing time.
