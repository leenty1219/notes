---
title: "externalPlaybackVideoGravity"
path: /documentation/avfoundation/avplayer/externalplaybackvideogravity
url: https://developer.apple.com/documentation/avfoundation/avplayer/externalplaybackvideogravity
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+"
---

# externalPlaybackVideoGravity

*Instance Property*

The video gravity of the player for external playback mode only.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+

```swift
nonisolated var externalPlaybackVideoGravity: AVLayerVideoGravity { get set }
```

## Discussion

Valid values are [`resize`](../avlayervideogravity/resize.md), [`resizeAspectFill`](../avlayervideogravity/resizeaspectfill.md), or [`resizeAspect`](../avlayervideogravity/resizeaspect.md).

## See Also

### Managing external playback

- [`allowsExternalPlayback`](allowsexternalplayback.md) — A Boolean value that indicates whether the player allows switching to external playback mode.
- [`isExternalPlaybackActive`](isexternalplaybackactive.md) — A Boolean value that indicates whether the player is currently playing video in external playback mode.
- [`usesExternalPlaybackWhileExternalScreenIsActive`](usesexternalplaybackwhileexternalscreenisactive.md) — A Boolean value that indicates whether the player should automatically switch to external playback mode while the external screen mode is active.
