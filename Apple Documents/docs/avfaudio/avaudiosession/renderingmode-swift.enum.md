---
title: "AVAudioSession.RenderingMode"
path: /documentation/avfaudio/avaudiosession/renderingmode-swift.enum
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/renderingmode-swift.enum
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.RenderingMode

*Enumeration*

Audio session rendering mode identifiers.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
enum RenderingMode
```

## Topics

### Creating a rendering mode

- [`init(rawValue:)`](renderingmode-swift.enum/init(rawvalue_)~856649.md)

### Getting the rendering modes

- [`AVAudioSession.RenderingMode.monoStereo`](renderingmode-swift.enum/monostereo.md) — A mode that represents non multi-channel audio.
- [`AVAudioSession.RenderingMode.surround`](renderingmode-swift.enum/surround.md) — A mode that represents general multi-channel audio.
- [`AVAudioSession.RenderingMode.spatialAudio`](renderingmode-swift.enum/spatialaudio.md) — A mode that represents a fallback for when hardware capabilities don’t support Dolby.
- [`AVAudioSession.RenderingMode.dolbyAudio`](renderingmode-swift.enum/dolbyaudio.md) — A mode that represents Dolby audio.
- [`AVAudioSession.RenderingMode.dolbyAtmos`](renderingmode-swift.enum/dolbyatmos.md) — A mode that represents Dolby Atmos.
- [`AVAudioSession.RenderingMode.notApplicable`](renderingmode-swift.enum/notapplicable.md) — A mode that represents there’s no asset in a loading or playing state.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting rendering capabilities

- [`renderingMode`](renderingmode-swift.property.md) — The current audio session’s rendering mode.
- [`renderingModeChangeNotification`](renderingmodechangenotification.md) — A notification the system posts when the rendering mode changes.
- [`supportedOutputChannelLayouts`](supportedoutputchannellayouts.md) — The array of channel layouts that the current route supports.
- [`renderingCapabilitiesChangeNotification`](renderingcapabilitieschangenotification.md) — A notification the system posts when the rendering capabilities change.
- [`spatialPlaybackCapabilitiesChangedNotification`](spatialplaybackcapabilitieschangednotification.md) — A notification the system posts when its spatial playback capabilities change.
