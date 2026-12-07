---
title: "timebase"
path: /documentation/avfoundation/avqueuedsamplebufferrendering/timebase
url: https://developer.apple.com/documentation/avfoundation/avqueuedsamplebufferrendering/timebase
kind: property
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# timebase

*Instance Property*

The timebase for a renderer.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
var timebase: CMTimebase { get }
```

## Discussion

The timebase governs how time stamps are interpreted by the renderer.
