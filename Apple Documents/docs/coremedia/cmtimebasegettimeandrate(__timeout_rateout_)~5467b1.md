---
title: "CMTimebaseGetTimeAndRate(_:timeOut:rateOut:)"
path: /documentation/coremedia/cmtimebasegettimeandrate(_:timeout:rateout:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasegettimeandrate(_:timeout:rateout:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseGetTimeAndRate(_:timeOut:rateOut:)

*Function*

Returns the current time and rate of a timebase.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseGetTimeAndRate(_ timebase: CMTimebase, timeOut: UnsafeMutablePointer<CMTime>?, rateOut: UnsafeMutablePointer<Float64>?) -> OSStatus
```

## Discussion

You can use this function to take a consistent snapshot of the two values, avoiding possible inconsistencies due to external changes between retrieval of time and rate.

## See Also

### Getting and Setting Time

- [`CMTimebaseGetTime(_:)`](cmtimebasegettime(__)~3d0de8.md) — Returns the current time from a timebase.
- [`CMTimebaseGetTimeWithTimeScale(_:timescale:method:)`](cmtimebasegettimewithtimescale(__timescale_method_)~3cf052.md) — Returns the current time from a timebase in the specified timescale.
- [`CMTimebaseSetTime(_:time:)`](cmtimebasesettime(__time_)~6d16b0.md) — Sets the current time of a timebase.
- [`CMTimebaseSetSourceClock(_:_:)`](cmtimebasesetsourceclock(____)~2fa850.md) — Sets the source clock of a timebase.
- [`CMTimebaseSetSourceTimebase(_:_:)`](cmtimebasesetsourcetimebase(____)~a46c3d.md) — Sets the source timebase of a timebase.
- [`CMTimebaseSetAnchorTime(_:timebaseTime:immediateSourceTime:)`](cmtimebasesetanchortime(__timebasetime_immediatesourcetime_)~93d937.md) — Sets the time of a timebase at a particular host time.
