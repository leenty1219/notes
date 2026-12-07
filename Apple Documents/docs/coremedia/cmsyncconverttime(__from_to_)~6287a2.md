---
title: "CMSyncConvertTime(_:from:to:)"
path: /documentation/coremedia/cmsyncconverttime(_:from:to:)
url: https://developer.apple.com/documentation/coremedia/cmsyncconverttime(_:from:to:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSyncConvertTime(_:from:to:)

*Function*

Converts a time from one timebase or clock to another timebase or clock.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSyncConvertTime(_ time: CMTime, from fromClockOrTimebase: CMClockOrTimebase, to toClockOrTimebase: CMClockOrTimebase) -> CMTime
```

## Discussion

If both have a common host, the function syncs the clock or timebase based on the rates in the common tree rooted in that host.

If they have different host clocks (or are both clocks), this calculation also compensates for measured drift between the clocks. To convert to or from host time, pass `CMClockGetHostTimeClock`() as the appropriate argument.

## See Also

### Getting and Syncing Time

- [`CMSyncGetTime(_:)`](cmsyncgettime(__)~2c65a9.md) — Returns the time from a clock or timebase.
- [`CMSyncGetRelativeRate(_:relativeTo:)`](cmsyncgetrelativerate(__relativeto_)~41c880.md) — Returns the relative rate of one timebase or clock relative to another timebase or clock.
- [`CMSyncGetRelativeRateAndAnchorTime(_:relativeTo:relativeRateOut:anchorTimeOut:relativeToAnchorTimeOut:)`](cmsyncgetrelativerateandanchortime(__relativeto_relativerateout_anchortimeout_relativetoanchortimeout_)~97b55c.md) — Returns the relative rate of one timebase or clock relative to another timebase or clock and the times of each timebase or clock at which the relative rate went into effect.
