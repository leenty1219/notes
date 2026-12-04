---
title: "AVInterfaceMediaSelectionControllable"
path: /documentation/avkit/avinterfacemediaselectioncontrollable
url: https://developer.apple.com/documentation/avkit/avinterfacemediaselectioncontrollable
kind: protocol
module: AVKit
---

# AVInterfaceMediaSelectionControllable

*Protocol*

Provides audio and subtitle selection capabilities for media content.

```occ
@protocol AVInterfaceMediaSelectionControllable <NSObject>
```

## Topics

### Instance Properties

- [`audioOptions`](avinterfacemediaselectioncontrollable/audiooptions.md) — Array of available audio track options for selection. This includes all audio streams provided by the media source such as different languages, audio descriptions, director’s commentary, and alternative audio mixes. Options are ordered b...
- [`currentAudioOption`](avinterfacemediaselectioncontrollable/currentaudiooption.md) — Currently selected audio track for playback. Setting this property changes the active audio stream. This includes language variants, audio descriptions, director’s commentary, and other audio content. Must be key-value observable.
- [`currentLegibleOption`](avinterfacemediaselectioncontrollable/currentlegibleoption.md) — Currently selected subtitle or caption track. Setting this property controls text overlay presentation. This includes subtitles in different languages, closed captions, and forced narrative text. Set to nil to disable text display. Must ...
- [`legibleOptions`](avinterfacemediaselectioncontrollable/legibleoptions.md) — Array of available subtitle and caption track options for selection. This includes text overlays in different languages, closed captions for accessibility, forced narrative subtitles, and sign language interpretation tracks. May be empty...

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`AVInterfaceControllable`](avinterfacecontrollable.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.
