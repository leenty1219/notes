---
title: "AVPlaybackUserInterfaceVolumeControllable"
path: /documentation/avkit/avplaybackuserinterfacevolumecontrollable-5ystg
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacevolumecontrollable-5ystg
kind: protocol
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceVolumeControllable

*Protocol*

Provides volume and audio muting control for media content.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```occ
@protocol AVPlaybackUserInterfaceVolumeControllable <NSObject>
```

## Topics

### Instance Properties

- [`hasAudio`](avplaybackuserinterfacevolumecontrollable-5ystg/hasaudio.md) — Indicates whether the media contains audio tracks and can produce sound output. Returns NO for video-only content, silent content, or when audio tracks are unavailable. Must be key-value observable.
- [`muted`](avplaybackuserinterfacevolumecontrollable-5ystg/muted.md) — Controls whether audio output is temporarily silenced. When YES, audio is muted regardless of the volume level setting. Must be key-value observable.
- [`volume`](avplaybackuserinterfacevolumecontrollable-5ystg/volume.md) — The audio output volume as a normalized value between 0.0 and 1.0. Must be key-value observable.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`AVPlaybackUserInterfaceControllable`](avplaybackuserinterfacecontrollable-7ti30.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.
