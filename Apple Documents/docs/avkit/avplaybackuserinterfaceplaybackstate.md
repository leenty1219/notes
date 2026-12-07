---
title: "AVPlaybackUserInterfacePlaybackState"
path: /documentation/avkit/avplaybackuserinterfaceplaybackstate
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfaceplaybackstate
kind: enum
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfacePlaybackState

*Enumeration*

Describes possible transport states of the playback source.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
enum AVPlaybackUserInterfacePlaybackState
```

## Topics

### Enumeration Cases

- [`AVPlaybackUserInterfacePlaybackState.normal`](avplaybackuserinterfaceplaybackstate/normal.md) — Indicates the source is in a normal state.
- [`AVPlaybackUserInterfacePlaybackState.scanning`](avplaybackuserinterfaceplaybackstate/scanning.md) — Indicates the source is scanning forward or backward at an accelerated rate.
- [`AVPlaybackUserInterfacePlaybackState.scrubbing`](avplaybackuserinterfaceplaybackstate/scrubbing.md) — Indicates the source is being scrubbed by user interaction with the timeline.

### Initializers

- [`init(rawValue:)`](avplaybackuserinterfaceplaybackstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Playback control

- [`AVPlaybackUserInterfacePlaybackControllable`](avplaybackuserinterfaceplaybackcontrollable-9he54.md) — Provides playback control and state management for media content.
- [`AVPlaybackUserInterfaceSeekCapabilities`](avplaybackuserinterfaceseekcapabilities.md) — Describes navigation capabilities of the media source.
