---
title: "preferredVolume"
path: /documentation/avfoundation/avassettrack/preferredvolume
url: https://developer.apple.com/documentation/avfoundation/avassettrack/preferredvolume
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)"
---

# preferredVolume

*Instance Property*

The track’s volume preference for playing its audible media.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)

```swift
var preferredVolume: Float { get }
```

## Discussion

The preferred volume for an audio track is typically, but not always, `1.0`. For non-audible tracks, the value is `0.0`.
