---
title: "hasSufficientMediaDataForReliablePlaybackStart"
path: /documentation/avfoundation/avqueuedsamplebufferrendering/hassufficientmediadataforreliableplaybackstart
url: https://developer.apple.com/documentation/avfoundation/avqueuedsamplebufferrendering/hassufficientmediadataforreliableplaybackstart
kind: property
module: AVFoundation
platforms: "iOS 14.5+ (deprecated 27.0), iPadOS 14.5+ (deprecated 27.0), Mac Catalyst 14.5+ (deprecated 27.0), macOS 11.3+ (deprecated 27.0), tvOS 14.5+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 7.4+ (deprecated 27.0)"
---

# hasSufficientMediaDataForReliablePlaybackStart

*Instance Property*

A Boolean value that indicates whether the enqued media meets the required preroll level for reliable playback.

**Availability:** iOS 14.5+ (deprecated 27.0), iPadOS 14.5+ (deprecated 27.0), Mac Catalyst 14.5+ (deprecated 27.0), macOS 11.3+ (deprecated 27.0), tvOS 14.5+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 7.4+ (deprecated 27.0)

```swift
var hasSufficientMediaDataForReliablePlaybackStart: Bool { get }
```

## Discussion

Starting playback when this property is [`false`](../../swift/false.md) may prevent smooth playback following an immediate start.
