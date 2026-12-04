---
title: "CMTimebaseCreateWithMasterClock(allocator:masterClock:timebaseOut:)"
path: /documentation/coremedia/cmtimebasecreatewithmasterclock(allocator:masterclock:timebaseout:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasecreatewithmasterclock(allocator:masterclock:timebaseout:)
kind: func
module: Core Media
platforms: "iOS 6.0+ (deprecated 8.0), iPadOS 6.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.8+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 6.0)"
---

# CMTimebaseCreateWithMasterClock(allocator:masterClock:timebaseOut:)

*Function*

Creates a timebase by using a primary clock.

**Availability:** iOS 6.0+ (deprecated 8.0), iPadOS 6.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.8+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 6.0)

```swift
func CMTimebaseCreateWithMasterClock(allocator: CFAllocator?, masterClock: CMClock, timebaseOut: UnsafeMutablePointer<CMTimebase?>) -> OSStatus
```

## Discussion

The timebase will initially have rate zero and time zero. Pass [`CMClockGetHostTimeClock()`](cmclockgethosttimeclock().md)() for masterClock to have the host time clock drive this timebase.

## See Also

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
- [`CMTimebaseCreateWithMasterTimebase(allocator:masterTimebase:timebaseOut:)`](cmtimebasecreatewithmastertimebase(allocator_mastertimebase_timebaseout_)~1bae03.md) — Creates a timebase by using a host timebase. *(deprecated)*
