---
title: "CMTimebaseGetEffectiveRate(_:)"
path: /documentation/coremedia/cmtimebasegeteffectiverate(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasegeteffectiverate(_:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseGetEffectiveRate(_:)

*Function*

Returns the effective rate of a timebase, which combines its rate with the rates of all its host timebases.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseGetEffectiveRate(_ timebase: CMTimebase) -> Float64
```

## Discussion

Calling `CMTimebaseGetEffectiveRate(timebase)` is equivalent to calling `CMSyncGetRelativeRate(timebase, CMTimebaseGetUltimateMasterClock(timebase))`.

## See Also

### Getting and Setting the Time Rate

- [`CMTimebaseGetRate(_:)`](cmtimebasegetrate(__)~db0a37.md) — Returns the current rate of a timebase.
- [`CMTimebaseSetRate(_:rate:)`](cmtimebasesetrate(__rate_)~ffc5c2.md) — Sets the rate of a timebase.
- [`CMTimebaseSetRateAndAnchorTime(_:rate:anchorTime:immediateSourceTime:)`](cmtimebasesetrateandanchortime(__rate_anchortime_immediatesourcetime_)~5996d8.md) — Sets the time of a timebase at a particular host time, and changes the rate at exactly that time.
