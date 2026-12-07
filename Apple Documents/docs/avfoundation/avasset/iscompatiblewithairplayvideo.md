---
title: "isCompatibleWithAirPlayVideo"
path: /documentation/avfoundation/avasset/iscompatiblewithairplayvideo
url: https://developer.apple.com/documentation/avfoundation/avasset/iscompatiblewithairplayvideo
kind: property
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 16.0), iPadOS 9.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.11+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)"
---

# isCompatibleWithAirPlayVideo

*Instance Property*

A Boolean value that indicates whether the asset is compatible with AirPlay Video.

**Availability:** iOS 9.0+ (deprecated 16.0), iPadOS 9.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.11+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)

```swift
var isCompatibleWithAirPlayVideo: Bool { get }
```

## Discussion

This property value is [`true`](../../swift/true.md) if you can play this asset’s content to an external AirPlay device, like an Apple TV.
