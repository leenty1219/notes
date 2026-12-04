---
title: "minimumTimeOffsetFromLive"
path: /documentation/avfoundation/avasset/minimumtimeoffsetfromlive
url: https://developer.apple.com/documentation/avfoundation/avasset/minimumtimeoffsetfromlive
kind: property
module: AVFoundation
platforms: "iOS 13.0+ (deprecated 16.0), iPadOS 13.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.15+ (deprecated 13.0), tvOS 13.0+ (deprecated 16.0), watchOS 6.0+ (deprecated 9.0)"
---

# minimumTimeOffsetFromLive

*Instance Property*

A time value that indicates how closely playback follows the latest live stream content.

**Availability:** iOS 13.0+ (deprecated 16.0), iPadOS 13.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.15+ (deprecated 13.0), tvOS 13.0+ (deprecated 16.0), watchOS 6.0+ (deprecated 9.0)

```swift
var minimumTimeOffsetFromLive: CMTime { get }
```

## Discussion

This property value is only valid when working with live streaming content. For non-live assets, this property value is [`invalid`](../../coremedia/cmtime/invalid.md).
