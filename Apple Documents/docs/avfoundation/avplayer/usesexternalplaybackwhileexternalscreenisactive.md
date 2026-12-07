---
title: "usesExternalPlaybackWhileExternalScreenIsActive"
path: /documentation/avfoundation/avplayer/usesexternalplaybackwhileexternalscreenisactive
url: https://developer.apple.com/documentation/avfoundation/avplayer/usesexternalplaybackwhileexternalscreenisactive
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+"
---

# usesExternalPlaybackWhileExternalScreenIsActive

*Instance Property*

A Boolean value that indicates whether the player should automatically switch to external playback mode while the external screen mode is active.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+

```swift
nonisolated var usesExternalPlaybackWhileExternalScreenIsActive: Bool { get set }
```

## Discussion

The player automatically switches back to the external screen mode once video playback concludes. A brief transition may be visible on the external display when automatically switching between the two modes. The default value of this property is [`false`](../../swift/false.md). The value of this property has no effect if [`allowsExternalPlayback`](allowsexternalplayback.md) is [`false`](../../swift/false.md).

## See Also

### Managing external playback

- [`allowsExternalPlayback`](allowsexternalplayback.md) — A Boolean value that indicates whether the player allows switching to external playback mode.
- [`isExternalPlaybackActive`](isexternalplaybackactive.md) — A Boolean value that indicates whether the player is currently playing video in external playback mode.
- [`externalPlaybackVideoGravity`](externalplaybackvideogravity.md) — The video gravity of the player for external playback mode only.
