---
title: "AVPlaybackUserInterfaceControllable"
path: /documentation/avkit/avplaybackuserinterfacecontrollable-7ti30
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacecontrollable-7ti30
kind: protocol
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceControllable

*Protocol*

A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```occ
@protocol AVPlaybackUserInterfaceControllable <AVPlaybackUserInterfaceTimeControllable, AVPlaybackUserInterfacePlaybackControllable, AVPlaybackUserInterfaceMediaSelectionControllable, AVPlaybackUserInterfaceVolumeControllable, AVPlaybackUserInterfaceMetadataProviding>
```

## Overview

This protocol consolidates all media source capabilities into a single interface, enabling rich media experiences with full control over playback state, timeline interactions, and content metadata. Implementations should provide key-value observable properties where specified to ensure proper integration with media player controls and UI frameworks.

## Relationships

### Inherits From

- [`AVPlaybackUserInterfaceMediaSelectionControllable`](avplaybackuserinterfacemediaselectioncontrollable-2fftn.md) — Provides audio and subtitle selection capabilities for media content.
- [`AVPlaybackUserInterfaceMetadataProviding`](avplaybackuserinterfacemetadataproviding-1w04z.md) — Provides metadata information about media content including title, artwork, and content type.
- [`AVPlaybackUserInterfacePlaybackControllable`](avplaybackuserinterfaceplaybackcontrollable-81n66.md) — Provides playback control and state management for media content.
- [`AVPlaybackUserInterfaceTimeControllable`](avplaybackuserinterfacetimecontrollable-62fq2.md) — Provides time control and navigation capabilities for media content.
- [`AVPlaybackUserInterfaceVolumeControllable`](avplaybackuserinterfacevolumecontrollable-5ystg.md) — Provides volume and audio muting control for media content.
