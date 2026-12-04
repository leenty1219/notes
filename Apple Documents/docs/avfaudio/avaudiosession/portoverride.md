---
title: "AVAudioSession.PortOverride"
path: /documentation/avfaudio/avaudiosession/portoverride
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/portoverride
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.PortOverride

*Enumeration*

Constants for use with the [`overrideOutputAudioPort(_:)`](overrideoutputaudioport(__)~b7e163.md) method.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
enum PortOverride
```

## Topics

### Creating a port override

- [`init(rawValue:)`](portoverride/init(rawvalue_)~856649.md)

### Choosing a port override

- [`AVAudioSession.PortOverride.none`](portoverride/none.md) — A value that indicates not to override the output audio port.
- [`AVAudioSession.PortOverride.speaker`](portoverride/speaker.md) — A value that indicates to override the current inputs and outputs, and route audio to the built-in speaker and microphone.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
