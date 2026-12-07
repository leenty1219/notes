---
title: "AVInterfaceControllable"
path: /documentation/avkit/avinterfacecontrollable
url: https://developer.apple.com/documentation/avkit/avinterfacecontrollable
kind: protocol
module: AVKit
---

# AVInterfaceControllable

*Protocol*

A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.

```occ
@protocol AVInterfaceControllable <AVInterfaceTimeControllable, AVInterfacePlaybackControllable, AVInterfaceMediaSelectionControllable, AVInterfaceVolumeControllable, AVInterfaceMetadataProviding>
```

## Overview

This protocol consolidates all media source capabilities into a single interface, enabling rich media experiences with full control over playback state, timeline interactions, and content metadata. Implementations should provide key-value observable properties where specified to ensure proper integration with media player controls and UI frameworks.

## Relationships

### Inherits From

- [`AVInterfaceMediaSelectionControllable`](avinterfacemediaselectioncontrollable.md) — Provides audio and subtitle selection capabilities for media content.
- [`AVInterfaceMetadataProviding`](avinterfacemetadataproviding.md) — Provides metadata information about media content including title, artwork, and content type.
- [`AVInterfacePlaybackControllable`](avinterfaceplaybackcontrollable.md) — Provides playback control and state management for media content.
- [`AVInterfaceTimeControllable`](avinterfacetimecontrollable.md) — Provides time control and navigation capabilities for media content.
- [`AVInterfaceVolumeControllable`](avinterfacevolumecontrollable.md) — Provides volume and audio muting control for media content.
