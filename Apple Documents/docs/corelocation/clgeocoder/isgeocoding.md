---
title: "isGeocoding"
path: /documentation/corelocation/clgeocoder/isgeocoding
url: https://developer.apple.com/documentation/corelocation/clgeocoder/isgeocoding
kind: property
module: Core Location
platforms: "iOS 5.0+ (deprecated 26.0), iPadOS 5.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.8+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)"
---

# isGeocoding

*Instance Property*

A Boolean value indicating whether the receiver is in the middle of geocoding its value.

**Availability:** iOS 5.0+ (deprecated 26.0), iPadOS 5.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.8+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)

```swift
var isGeocoding: Bool { get }
```

## Discussion

This property contains the value [`true`](../../swift/true.md) if the process is ongoing or [`false`](../../swift/false.md) if the process is done or has not yet been initiated.

## See Also

### Managing geocoding requests

- [`cancelGeocode()`](cancelgeocode().md) — Cancels a pending geocoding request. *(deprecated)*
