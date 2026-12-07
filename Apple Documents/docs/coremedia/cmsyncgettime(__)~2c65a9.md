---
title: "CMSyncGetTime(_:)"
path: /documentation/coremedia/cmsyncgettime(_:)
url: https://developer.apple.com/documentation/coremedia/cmsyncgettime(_:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSyncGetTime(_:)

*Function*

Returns the time from a clock or timebase.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSyncGetTime(_ clockOrTimebase: CMClockOrTimebase) -> CMTime
```

## Discussion

`CMSyncGetTime` calls either [`CMClockGetTime(_:)`](cmclockgettime(__)~b0779e.md) or [`CMTimebaseGetTime(_:)`](cmtimebasegettime(__)~3d0de8.md), as appropriate.

## See Also

### Getting and Syncing Time

- [`CMSyncGetRelativeRate(_:relativeTo:)`](cmsyncgetrelativerate(__relativeto_)~41c880.md) — Returns the relative rate of one timebase or clock relative to another timebase or clock.
- [`CMSyncGetRelativeRateAndAnchorTime(_:relativeTo:relativeRateOut:anchorTimeOut:relativeToAnchorTimeOut:)`](cmsyncgetrelativerateandanchortime(__relativeto_relativerateout_anchortimeout_relativetoanchortimeout_)~97b55c.md) — Returns the relative rate of one timebase or clock relative to another timebase or clock and the times of each timebase or clock at which the relative rate went into effect.
- [`CMSyncConvertTime(_:from:to:)`](cmsyncconverttime(__from_to_)~6287a2.md) — Converts a time from one timebase or clock to another timebase or clock.
