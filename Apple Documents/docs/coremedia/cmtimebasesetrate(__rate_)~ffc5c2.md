---
title: "CMTimebaseSetRate(_:rate:)"
path: /documentation/coremedia/cmtimebasesetrate(_:rate:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasesetrate(_:rate:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseSetRate(_:rate:)

*Function*

Sets the rate of a timebase.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseSetRate(_ timebase: CMTimebase, rate: Float64) -> OSStatus
```

## See Also

### Getting and Setting the Time Rate

- [`CMTimebaseGetRate(_:)`](cmtimebasegetrate(__)~db0a37.md) — Returns the current rate of a timebase.
- [`CMTimebaseGetEffectiveRate(_:)`](cmtimebasegeteffectiverate(__)~4ea572.md) — Returns the effective rate of a timebase, which combines its rate with the rates of all its host timebases.
- [`CMTimebaseSetRateAndAnchorTime(_:rate:anchorTime:immediateSourceTime:)`](cmtimebasesetrateandanchortime(__rate_anchortime_immediatesourcetime_)~5996d8.md) — Sets the time of a timebase at a particular host time, and changes the rate at exactly that time.
