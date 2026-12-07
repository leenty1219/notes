---
title: "CMTimebaseSetRateAndAnchorTime(_:rate:anchorTime:immediateSourceTime:)"
path: /documentation/coremedia/cmtimebasesetrateandanchortime(_:rate:anchortime:immediatesourcetime:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasesetrateandanchortime(_:rate:anchortime:immediatesourcetime:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseSetRateAndAnchorTime(_:rate:anchorTime:immediateSourceTime:)

*Function*

Sets the time of a timebase at a particular host time, and changes the rate at exactly that time.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseSetRateAndAnchorTime(_ timebase: CMTimebase, rate: Float64, anchorTime timebaseTime: CMTime, immediateSourceTime: CMTime) -> OSStatus
```

## Discussion

The system interpolates `CMTimebaseGetTime`’s results from the anchor time as though the timebase has been running at the requested rate since that time.

`CMTimebaseSetRate(timebase, rate)` is approximately equivalent to calling `CMTimebaseSetRateAndAnchorTime(timebase, rate, CMTimebaseGetTime(timebase), CMSyncGetTime(CMTimebaseGetMaster(timebase)))`, except that `CMTimebaseSetRate` doesn’t generate a `TimeJumped` notification.

## See Also

### Getting and Setting the Time Rate

- [`CMTimebaseGetRate(_:)`](cmtimebasegetrate(__)~db0a37.md) — Returns the current rate of a timebase.
- [`CMTimebaseGetEffectiveRate(_:)`](cmtimebasegeteffectiverate(__)~4ea572.md) — Returns the effective rate of a timebase, which combines its rate with the rates of all its host timebases.
- [`CMTimebaseSetRate(_:rate:)`](cmtimebasesetrate(__rate_)~ffc5c2.md) — Sets the rate of a timebase.
