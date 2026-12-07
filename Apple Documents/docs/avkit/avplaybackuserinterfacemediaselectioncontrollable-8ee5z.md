---
title: "AVPlaybackUserInterfaceMediaSelectionControllable"
path: /documentation/avkit/avplaybackuserinterfacemediaselectioncontrollable-8ee5z
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacemediaselectioncontrollable-8ee5z
kind: protocol
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceMediaSelectionControllable

*Protocol*

Provides audio and subtitle selection capabilities for media content.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
@MainActor protocol AVPlaybackUserInterfaceMediaSelectionControllable : AnyObject, Observable
```

## Topics

### Instance Properties

- [`audioDescriptionOptions`](avplaybackuserinterfacemediaselectioncontrollable-8ee5z/audiodescriptionoptions.md) — Array of available audio description track options.
- [`audioOptions`](avplaybackuserinterfacemediaselectioncontrollable-8ee5z/audiooptions.md) — Array of available audio track options.
- [`currentAudioDescriptionOption`](avplaybackuserinterfacemediaselectioncontrollable-8ee5z/currentaudiodescriptionoption.md) — The currently selected audio description track.
- [`currentAudioOption`](avplaybackuserinterfacemediaselectioncontrollable-8ee5z/currentaudiooption.md) — The currently selected audio track.
- [`currentLegibleOption`](avplaybackuserinterfacemediaselectioncontrollable-8ee5z/currentlegibleoption.md) — The currently selected subtitle or caption track.
- [`legibleOptions`](avplaybackuserinterfacemediaselectioncontrollable-8ee5z/legibleoptions.md) — Array of available subtitle and caption track options.

## Relationships

### Inherits From

- [`Observable`](../observation/observable.md) — A type that emits notifications to observers when underlying data changes.

### Inherited By

- [`AVPlaybackUserInterfaceControllable`](avplaybackuserinterfacecontrollable-92fri.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.

## See Also

### Media selection

- [`AVPlaybackUserInterfaceMediaSelectionOption`](avplaybackuserinterfacemediaselectionoption.md) — Represents a media selection option for audio tracks or subtitle tracks.
