---
title: "AVPlaybackUserInterfaceVolumeControllable"
path: /documentation/avkit/avplaybackuserinterfacevolumecontrollable-4vgi1
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacevolumecontrollable-4vgi1
kind: protocol
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceVolumeControllable

*Protocol*

Provides volume and audio muting control for media content.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
@MainActor protocol AVPlaybackUserInterfaceVolumeControllable : AnyObject, Observable
```

## Topics

### Instance Properties

- [`hasAudio`](avplaybackuserinterfacevolumecontrollable-4vgi1/hasaudio.md) — Indicates whether the media contains audio tracks.
- [`isMuted`](avplaybackuserinterfacevolumecontrollable-4vgi1/ismuted.md) — Controls whether audio output is temporarily silenced.
- [`volume`](avplaybackuserinterfacevolumecontrollable-4vgi1/volume.md) — The audio output volume as a normalized value between 0.0 and 1.0.

## Relationships

### Inherits From

- [`Observable`](../observation/observable.md) — A type that emits notifications to observers when underlying data changes.

### Inherited By

- [`AVPlaybackUserInterfaceControllable`](avplaybackuserinterfacecontrollable-92fri.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.
