---
title: "AVPlaybackUserInterfaceControllable"
path: /documentation/avkit/avplaybackuserinterfacecontrollable-92fri
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacecontrollable-92fri
kind: protocol
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceControllable

*Protocol*

A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
@MainActor protocol AVPlaybackUserInterfaceControllable : AVPlaybackUserInterfaceMediaSelectionControllable, AVPlaybackUserInterfaceMetadataProviding, AVPlaybackUserInterfacePlaybackControllable, AVPlaybackUserInterfaceTimeControllable, AVPlaybackUserInterfaceVolumeControllable
```

## Overview

This protocol consolidates all media source capabilities into a single interface, enabling rich media experiences with full control over playback state, timeline interactions, and content metadata.

## Relationships

### Inherits From

- [`AVPlaybackUserInterfaceMediaSelectionControllable`](avplaybackuserinterfacemediaselectioncontrollable-8ee5z.md) — Provides audio and subtitle selection capabilities for media content.
- [`AVPlaybackUserInterfaceMetadataProviding`](avplaybackuserinterfacemetadataproviding-814y4.md) — Provides metadata information about media content including title, artwork, and content type.
- [`AVPlaybackUserInterfacePlaybackControllable`](avplaybackuserinterfaceplaybackcontrollable-9he54.md) — Provides playback control and state management for media content.
- [`AVPlaybackUserInterfaceTimeControllable`](avplaybackuserinterfacetimecontrollable-50vcy.md) — Provides time control and navigation capabilities for media content.
- [`AVPlaybackUserInterfaceVolumeControllable`](avplaybackuserinterfacevolumecontrollable-4vgi1.md) — Provides volume and audio muting control for media content.
- [`Observable`](../observation/observable.md) — A type that emits notifications to observers when underlying data changes.
