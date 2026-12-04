---
title: "deferredDistanceFiltered"
path: /documentation/corelocation/clerror-swift.struct/deferreddistancefiltered
url: https://developer.apple.com/documentation/corelocation/clerror-swift.struct/deferreddistancefiltered
kind: property
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# deferredDistanceFiltered

*Type Property*

A constant that indicates deferred mode doesn’t support distance filters.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var deferredDistanceFiltered: CLError.Code { get }
```

## Discussion

Set the distance filter to [`kCLDistanceFilterNone`](../kcldistancefilternone.md).

## See Also

### Getting deferred location update errors

- [`deferredFailed`](deferredfailed.md) — A constant that indicates the location manager didn’t enter deferred mode for an unknown reason.
- [`deferredCanceled`](deferredcanceled.md) — A constant that indicates your app or the location manager canceled the request for deferred updates.
- [`deferredAccuracyTooLow`](deferredaccuracytoolow.md) — A constant that indicates deferred mode isn’t supported for the requested accuracy.
- [`deferredNotUpdatingLocation`](deferrednotupdatinglocation.md) — A constant that indicates the location manager didn’t enter deferred mode because location updates were already disabled or paused.
