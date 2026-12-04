---
title: "tracks"
path: /documentation/avfoundation/avplayeritem/tracks
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/tracks
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# tracks

*Instance Property*

An array of player item track objects.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated var tracks: [AVPlayerItemTrack] { get }
```

## Discussion

The value is an empty array before the player loads the underlying tracks. Key-value observe this property value to access valid tracks as soon as they’re available.
