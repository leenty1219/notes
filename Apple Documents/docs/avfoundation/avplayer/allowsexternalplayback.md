---
title: "allowsExternalPlayback"
path: /documentation/avfoundation/avplayer/allowsexternalplayback
url: https://developer.apple.com/documentation/avfoundation/avplayer/allowsexternalplayback
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+"
---

# allowsExternalPlayback

*Instance Property*

A Boolean value that indicates whether the player allows switching to external playback mode.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+

```swift
nonisolated var allowsExternalPlayback: Bool { get set }
```

## Discussion

The default value of this property is [`true`](../../swift/true.md).

## See Also

### Managing external playback

- [`isExternalPlaybackActive`](isexternalplaybackactive.md) — A Boolean value that indicates whether the player is currently playing video in external playback mode.
- [`usesExternalPlaybackWhileExternalScreenIsActive`](usesexternalplaybackwhileexternalscreenisactive.md) — A Boolean value that indicates whether the player should automatically switch to external playback mode while the external screen mode is active.
- [`externalPlaybackVideoGravity`](externalplaybackvideogravity.md) — The video gravity of the player for external playback mode only.
