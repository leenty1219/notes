---
title: "timebase"
path: /documentation/avfoundation/avsamplebufferdisplaylayer/timebase
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayer/timebase
kind: property
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 10.2+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)"
---

# timebase

*Instance Property*

The renderer’s timebase, which determines how the layer interprets time stamps.

**Availability:** iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 10.2+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)

```swift
var timebase: CMTimebase { get }
```

## Discussion

Apple discourages the use of this symbol in iOS 17, tvOS 17, and macOS 14 and later. Use [`timebase`](../avqueuedsamplebufferrendering/timebase.md) on the [`sampleBufferRenderer`](samplebufferrenderer.md) instead.
