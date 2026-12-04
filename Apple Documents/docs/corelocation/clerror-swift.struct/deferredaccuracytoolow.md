---
title: "deferredAccuracyTooLow"
path: /documentation/corelocation/clerror-swift.struct/deferredaccuracytoolow
url: https://developer.apple.com/documentation/corelocation/clerror-swift.struct/deferredaccuracytoolow
kind: property
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# deferredAccuracyTooLow

*Type Property*

A constant that indicates deferred mode isn’t supported for the requested accuracy.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var deferredAccuracyTooLow: CLError.Code { get }
```

## Discussion

The accuracy must be set to [`kCLLocationAccuracyBest`](../kcllocationaccuracybest.md) or [`kCLLocationAccuracyBestForNavigation`](../kcllocationaccuracybestfornavigation.md).

## See Also

### Getting deferred location update errors

- [`deferredFailed`](deferredfailed.md) — A constant that indicates the location manager didn’t enter deferred mode for an unknown reason.
- [`deferredCanceled`](deferredcanceled.md) — A constant that indicates your app or the location manager canceled the request for deferred updates.
- [`deferredDistanceFiltered`](deferreddistancefiltered.md) — A constant that indicates deferred mode doesn’t support distance filters.
- [`deferredNotUpdatingLocation`](deferrednotupdatinglocation.md) — A constant that indicates the location manager didn’t enter deferred mode because location updates were already disabled or paused.
