---
title: "AVAudioRoutingArbiter.Category"
path: /documentation/avfaudio/avaudioroutingarbiter/category
url: https://developer.apple.com/documentation/avfaudio/avaudioroutingarbiter/category
kind: enum
module: AVFAudio
platforms: "macOS 11.0+"
---

# AVAudioRoutingArbiter.Category

*Enumeration*

Categories that describe the general nature of your app’s audio use.

**Availability:** macOS 11.0+

```swift
enum Category
```

## Overview

The category provides context that helps the operating system arbitrate between Apple devices that are trying to take ownership of a Bluetooth audio route.

## Topics

### Creating a category

- [`init(rawValue:)`](category/init(rawvalue_)~856649.md)

### Choosing an arbitration category

- [`AVAudioRoutingArbiter.Category.playback`](category/playback.md) — The app plays audio.
- [`AVAudioRoutingArbiter.Category.playAndRecord`](category/playandrecord.md) — The app plays and records audio.
- [`AVAudioRoutingArbiter.Category.playAndRecordVoice`](category/playandrecordvoice.md) — The app uses Voice over IP (VoIP).

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Joining AirPods automatic switching

- [`begin(category:completionHandler:)`](begin(category_completionhandler_)~226b0f.md) — Begins routing arbitration to take ownership of a nearby Bluetooth audio route.
- [`leave()`](leave().md) — Stops an app’s participation in audio routing arbitration.
