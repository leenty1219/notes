---
title: "playbackPosition"
path: /documentation/avkit/avplaybackuserinterfacetimecontrollable-50vcy/playbackposition
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacetimecontrollable-50vcy/playbackposition
kind: property
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# playbackPosition

*Instance Property*

A snapshot of the current playback position. Must be updated — with a fresh `hostTime` — on play, pause, seek, scan, and buffering state changes. Must be observable.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
@MainActor var playbackPosition: AVPlaybackUserInterfacePlaybackPosition { get }
```
