---
title: "AVPlayerInterstitialEvent.Cue"
path: /documentation/avfoundation/avplayerinterstitialevent/cue-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialevent/cue-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVPlayerInterstitialEvent.Cue

*Structure*

A structure that defines standard cues to play interstitial content.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct Cue
```

## Topics

### Cues

- [`noCue`](cue-swift.struct/nocue.md) — A cue that indicates that playback starts at the interstitial event time or date.
- [`joinCue`](cue-swift.struct/joincue.md) — A cue that indicates that playback occurs before starting primary playback, regardless of initial primary playback position.
- [`leaveCue`](cue-swift.struct/leavecue.md) — A cue that indicates event playback occurs after primary playback ends without error, either at the end of the primary asset or at the client-specified forward playback end time.

### Initializers

- [`init(rawValue:)`](cue-swift.struct/init(rawvalue_)~856649.md) — Creates an interstitial event cue from its raw string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring cues

- [`cue`](cue-swift.property.md) — A cue to schedule interstitial event playback at a predefined position during primary playback.
