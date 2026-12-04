---
title: "AVAudioSession.StereoOrientation"
path: /documentation/avfaudio/avaudiosession/stereoorientation
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/stereoorientation
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.StereoOrientation

*Enumeration*

Constants that define the supported stereo orientations.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
enum StereoOrientation
```

## Topics

### Creating a stereo orientation

- [`init(rawValue:)`](stereoorientation/init(rawvalue_)~856649.md)

### Choosing a stereo orientation

- [`AVAudioSession.StereoOrientation.none`](stereoorientation/none.md) — The audio session isn’t configured for stereo recording.
- [`AVAudioSession.StereoOrientation.portrait`](stereoorientation/portrait.md) — Audio capture should be vertically oriented, with the USB-C or Lightning connector on the bottom.
- [`AVAudioSession.StereoOrientation.portraitUpsideDown`](stereoorientation/portraitupsidedown.md) — Audio capture should be vertically oriented, with the USB-C or Lightning connector on the top.
- [`AVAudioSession.StereoOrientation.landscapeRight`](stereoorientation/landscaperight.md) — Audio capture should be horizontally oriented, with the USB-C or Lightning connector on the right.
- [`AVAudioSession.StereoOrientation.landscapeLeft`](stereoorientation/landscapeleft.md) — Audio capture should be horizontally oriented, with the USB-C or Lightning connector on the left.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enabling stereo recording

- [`inputOrientation`](inputorientation.md) — An orientation value that dictates which directions represent left and right when capturing audio from a built-in microphone configured for stereo recording.
- [`preferredInputOrientation`](preferredinputorientation.md) — The audio session’s preferred stereo input orientation.
- [`setPreferredInputOrientation(_:)`](setpreferredinputorientation(__)~bd2920.md) — Sets the audio session’s preferred stereo input orientation.
