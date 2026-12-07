---
title: "AVInterfaceVolumeControllable"
path: /documentation/avkit/avinterfacevolumecontrollable
url: https://developer.apple.com/documentation/avkit/avinterfacevolumecontrollable
kind: protocol
module: AVKit
---

# AVInterfaceVolumeControllable

*Protocol*

Provides volume and audio muting control for media content.

```occ
@protocol AVInterfaceVolumeControllable <NSObject>
```

## Topics

### Instance Properties

- [`hasAudio`](avinterfacevolumecontrollable/hasaudio.md) — Indicates whether the media contains audio tracks and can produce sound output. Returns NO for video-only content, silent content, or when audio tracks are unavailable. Must be key-value observable.
- [`muted`](avinterfacevolumecontrollable/muted.md) — Controls whether audio output is temporarily silenced. When YES, audio is muted regardless of the volume level setting. Must be key-value observable.
- [`volume`](avinterfacevolumecontrollable/volume.md) — The audio output level as a normalized value between 0.0 (completely silent) and 1.0 (maximum system volume). This value is independent of the muted state and represents the user’s volume preference. Must be key-value observable.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`AVInterfaceControllable`](avinterfacecontrollable.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.
