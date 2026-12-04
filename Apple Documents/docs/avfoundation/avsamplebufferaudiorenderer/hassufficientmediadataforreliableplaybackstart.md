---
title: "hasSufficientMediaDataForReliablePlaybackStart"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/hassufficientmediadataforreliableplaybackstart
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/hassufficientmediadataforreliableplaybackstart
kind: property
module: AVFoundation
platforms: "iOS 14.5+ (deprecated 27.0), iPadOS 14.5+ (deprecated 27.0), Mac Catalyst 14.5+ (deprecated 27.0), macOS 11.3+ (deprecated 27.0), tvOS 14.5+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 7.4+ (deprecated 27.0)"
---

# hasSufficientMediaDataForReliablePlaybackStart

*Instance Property*

Indicates whether the enqueued media data meets the renderer’s preroll level.

**Availability:** iOS 14.5+ (deprecated 27.0), iPadOS 14.5+ (deprecated 27.0), Mac Catalyst 14.5+ (deprecated 27.0), macOS 11.3+ (deprecated 27.0), tvOS 14.5+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 7.4+ (deprecated 27.0)

```swift
var hasSufficientMediaDataForReliablePlaybackStart: Bool { get }
```

## Discussion

Clients should fetch the value of this property to learn if the renderer has had enough media data enqueued to start playback reliably. Starting playback when this property is NO may prevent smooth playback following an immediate start.
