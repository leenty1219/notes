---
title: "AVPlaybackUserInterfaceSeekCapabilities"
path: /documentation/avkit/avplaybackuserinterfaceseekcapabilities
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfaceseekcapabilities
kind: struct
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceSeekCapabilities

*Structure*

Describes navigation capabilities of the media source.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
struct AVPlaybackUserInterfaceSeekCapabilities
```

## Overview

This option set defines timeline navigation operations. Different content types and sources may have varying levels of navigation support based on technical limitations, licensing restrictions, or content type.

## Topics

### Initializers

- [`init(rawValue:)`](avplaybackuserinterfaceseekcapabilities/init(rawvalue_)~856649.md)

### Type Properties

- [`scanBackward`](avplaybackuserinterfaceseekcapabilities/scanbackward.md) — The source supports backward scanning at accelerated rates for rewind operations. Enables rapid reverse progression through content at speeds greater than normal playback.
- [`scanForward`](avplaybackuserinterfaceseekcapabilities/scanforward.md) — The source supports forward scanning at accelerated rates for fast-forward operations. Enables rapid progression through content at speeds greater than normal playback.
- [`seek`](avplaybackuserinterfaceseekcapabilities/seek.md) — The source supports seeking to specific time positions for precise navigation. Enables jumping directly to any arbitrary point within the seekable time ranges.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Playback control

- [`AVPlaybackUserInterfacePlaybackControllable`](avplaybackuserinterfaceplaybackcontrollable-9he54.md) — Provides playback control and state management for media content.
- [`AVPlaybackUserInterfacePlaybackState`](avplaybackuserinterfaceplaybackstate.md) — Describes possible transport states of the playback source.
