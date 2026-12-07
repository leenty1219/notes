---
title: "AVPlayerAudiovisualBackgroundPlaybackPolicy"
path: /documentation/avfoundation/avplayeraudiovisualbackgroundplaybackpolicy
url: https://developer.apple.com/documentation/avfoundation/avplayeraudiovisualbackgroundplaybackpolicy
kind: enum
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVPlayerAudiovisualBackgroundPlaybackPolicy

*Enumeration*

Policies that describe playback behavior when an app transitions to the background while playing video.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum AVPlayerAudiovisualBackgroundPlaybackPolicy
```

## Topics

### Policies

- [`AVPlayerAudiovisualBackgroundPlaybackPolicy.automatic`](avplayeraudiovisualbackgroundplaybackpolicy/automatic.md) — The system decides whether playback continues.
- [`AVPlayerAudiovisualBackgroundPlaybackPolicy.continuesIfPossible`](avplayeraudiovisualbackgroundplaybackpolicy/continuesifpossible.md) — The app continues playback, if possible.
- [`AVPlayerAudiovisualBackgroundPlaybackPolicy.pauses`](avplayeraudiovisualbackgroundplaybackpolicy/pauses.md) — The app pauses playback.

### Initializers

- [`init(rawValue:)`](avplayeraudiovisualbackgroundplaybackpolicy/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring background playback

- [`audiovisualBackgroundPlaybackPolicy`](avplayer/audiovisualbackgroundplaybackpolicy.md) — A policy that determines how playback of audiovisual media continues when the app transitions to the background.
