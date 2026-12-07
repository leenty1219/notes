---
title: "duration"
path: /documentation/avfoundation/avasset/duration
url: https://developer.apple.com/documentation/avfoundation/avasset/duration
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)"
---

# duration

*Instance Property*

A time value that indicates the asset’s duration.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)

```swift
var duration: CMTime { get }
```

## Discussion

If you initialized the asset by passing the [`AVURLAssetPreferPreciseDurationAndTimingKey`](../avurlassetpreferprecisedurationandtimingkey.md) initialization option, this property value provides the asset’s precise duration; otherwise, it provides a best-available estimate. You can determine the value’s accuracy by querying the asset’s [`providesPreciseDurationAndTiming`](providesprecisedurationandtiming.md) property.
