---
title: "CMTimebaseGetMasterClock(_:)"
path: /documentation/coremedia/cmtimebasegetmasterclock(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasegetmasterclock(_:)
kind: func
module: Core Media
platforms: "iOS 6.0+ (deprecated 9.0), iPadOS 6.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.8+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0)"
---

# CMTimebaseGetMasterClock(_:)

*Function*

Returns the immediate host clock of a timebase.

**Availability:** iOS 6.0+ (deprecated 9.0), iPadOS 6.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.8+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0)

```swift
func CMTimebaseGetMasterClock(_ timebase: CMTimebase) -> CMClock?
```

## Discussion

Returns `NULL` if the timebase actually has a host timebase instead of a host clock.

## See Also

### Deprecations

- [`CMTimebaseSetRateAndAnchorTime(_:rate:anchorTime:immediateMasterTime:)`](cmtimebasesetrateandanchortime(__rate_anchortime_immediatemastertime_)~1182f0.md) *(deprecated)*
- [`CMTimebaseGetMasterTimebase(_:)`](cmtimebasegetmastertimebase(__)~9e4771.md) — Returns the immediate host timebase of a timebase. *(deprecated)*
- [`CMTimebaseGetMaster(_:)`](cmtimebasegetmaster(__)~a4f0fa.md) — Returns the immediate host (either timebase or clock) of a timebase. *(deprecated)*
- [`CMTimebaseGetUltimateMasterClock(_:)`](cmtimebasegetultimatemasterclock(__)~9f0f13.md) — Returns the host clock that is the host of all of a timebase’s host timebases. *(deprecated)*
- [`CMTimebaseSetMasterClock(_:_:)`](cmtimebasesetmasterclock(____)~7ca308.md) — Sets the time of a timebase at a particular source time. *(deprecated)*
- [`CMTimebaseSetMasterTimebase(_:_:)`](cmtimebasesetmastertimebase(____)~a63524.md) *(deprecated)*
- [`CMTimebaseSetAnchorTime(_:timebaseTime:immediateMasterTime:)`](cmtimebasesetanchortime(__timebasetime_immediatemastertime_)~58cea3.md) — Sets the time of a timebase at a particular source time. *(deprecated)*
- [`CMTimebaseCopyMaster(_:)`](cmtimebasecopymaster(__)~f3c874.md) — Returns the immediate host timebase of a timebase. *(deprecated)*
- [`CMTimebaseCopyMasterClock(_:)`](cmtimebasecopymasterclock(__)~797498.md) — Returns the immediate host clock of a timebase. *(deprecated)*
- [`CMTimebaseCopyMasterTimebase(_:)`](cmtimebasecopymastertimebase(__)~6c945b.md) — Returns the immediate host timebase of a timebase. *(deprecated)*
- [`CMTimebaseCopyUltimateMasterClock(_:)`](cmtimebasecopyultimatemasterclock(__)~2424dd.md) — Returns the host clock that is the host of all of a timebase’s host timebases. *(deprecated)*
- [`CMTimebaseCreateWithMasterClock(allocator:masterClock:timebaseOut:)`](cmtimebasecreatewithmasterclock(allocator_masterclock_timebaseout_)~c2c6a1.md) — Creates a timebase by using a primary clock. *(deprecated)*
- [`CMTimebaseCreateWithMasterTimebase(allocator:masterTimebase:timebaseOut:)`](cmtimebasecreatewithmastertimebase(allocator_mastertimebase_timebaseout_)~1bae03.md) — Creates a timebase by using a host timebase. *(deprecated)*
