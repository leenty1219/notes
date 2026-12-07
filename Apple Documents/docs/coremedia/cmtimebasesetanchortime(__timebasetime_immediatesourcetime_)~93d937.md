---
title: "CMTimebaseSetAnchorTime(_:timebaseTime:immediateSourceTime:)"
path: /documentation/coremedia/cmtimebasesetanchortime(_:timebasetime:immediatesourcetime:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasesetanchortime(_:timebasetime:immediatesourcetime:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseSetAnchorTime(_:timebaseTime:immediateSourceTime:)

*Function*

Sets the time of a timebase at a particular host time.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseSetAnchorTime(_ timebase: CMTimebase, timebaseTime: CMTime, immediateSourceTime: CMTime) -> OSStatus
```

## Discussion

The system interpolates `CMTimebaseGetTime`’s results from the anchor time.

`CMTimebaseSetTime(timebase, time)` is equivalent to calling `CMTimebaseSetAnchorTime(timebase, time, CMSyncGetTime(CMTimebaseCopySource(timebase)))`.

## See Also

### Getting and Setting Time

- [`CMTimebaseGetTime(_:)`](cmtimebasegettime(__)~3d0de8.md) — Returns the current time from a timebase.
- [`CMTimebaseGetTimeWithTimeScale(_:timescale:method:)`](cmtimebasegettimewithtimescale(__timescale_method_)~3cf052.md) — Returns the current time from a timebase in the specified timescale.
- [`CMTimebaseGetTimeAndRate(_:timeOut:rateOut:)`](cmtimebasegettimeandrate(__timeout_rateout_)~5467b1.md) — Returns the current time and rate of a timebase.
- [`CMTimebaseSetTime(_:time:)`](cmtimebasesettime(__time_)~6d16b0.md) — Sets the current time of a timebase.
- [`CMTimebaseSetSourceClock(_:_:)`](cmtimebasesetsourceclock(____)~2fa850.md) — Sets the source clock of a timebase.
- [`CMTimebaseSetSourceTimebase(_:_:)`](cmtimebasesetsourcetimebase(____)~a46c3d.md) — Sets the source timebase of a timebase.
