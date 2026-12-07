---
title: "CMTimebaseGetRate(_:)"
path: /documentation/coremedia/cmtimebasegetrate(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasegetrate(_:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseGetRate(_:)

*Function*

Returns the current rate of a timebase.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseGetRate(_ timebase: CMTimebase) -> Float64
```

## Discussion

This is the rate relative to its immediate host clock or timebase. For example, if a timebase is running at twice the rate of its host, its rate is 2.0.

## See Also

### Getting and Setting the Time Rate

- [`CMTimebaseGetEffectiveRate(_:)`](cmtimebasegeteffectiverate(__)~4ea572.md) — Returns the effective rate of a timebase, which combines its rate with the rates of all its host timebases.
- [`CMTimebaseSetRate(_:rate:)`](cmtimebasesetrate(__rate_)~ffc5c2.md) — Sets the rate of a timebase.
- [`CMTimebaseSetRateAndAnchorTime(_:rate:anchorTime:immediateSourceTime:)`](cmtimebasesetrateandanchortime(__rate_anchortime_immediatesourcetime_)~5996d8.md) — Sets the time of a timebase at a particular host time, and changes the rate at exactly that time.
