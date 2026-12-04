---
title: "AVAudioSession.CategoryOptions"
path: /documentation/avfaudio/avaudiosession/categoryoptions-swift.struct
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/categoryoptions-swift.struct
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.CategoryOptions

*Structure*

Constants that specify optional audio behaviors.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
struct CategoryOptions
```

## Overview

Each option is valid only for specific audio session categories.

## Topics

### Creating a category option

- [`init(rawValue:)`](categoryoptions-swift.struct/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify.

### Getting standard category options

- [`allowAirPlay`](categoryoptions-swift.struct/allowairplay.md) — An option that determines whether you can stream audio from this session to AirPlay devices.
- [`allowBluetooth`](categoryoptions-swift.struct/allowbluetooth.md) — An option that determines whether Bluetooth hands-free devices appear as available input routes. *(deprecated)*
- [`allowBluetoothA2DP`](categoryoptions-swift.struct/allowbluetootha2dp.md) — An option that determines whether you can stream audio from this session to Bluetooth devices that support the Advanced Audio Distribution Profile (A2DP).
- [`allowBluetoothHFP`](categoryoptions-swift.struct/allowbluetoothhfp.md) — An option that makes Bluetooth Hands-Free Profile (HFP) devices available for audio input.
- [`bluetoothHighQualityRecording`](categoryoptions-swift.struct/bluetoothhighqualityrecording.md) — An option that indicates to enable high-quality audio for input and output routes.
- [`defaultToSpeaker`](categoryoptions-swift.struct/defaulttospeaker.md) — An option that determines whether audio from the session defaults to the built-in speaker instead of the receiver.
- [`duckOthers`](categoryoptions-swift.struct/duckothers.md) — An option that reduces the volume of other audio sessions while audio from this session plays.
- [`farFieldInput`](categoryoptions-swift.struct/farfieldinput.md) — This option should be used if a session prefers to use FarFieldInput when available. This option is only valid with categories that support input - [`playAndRecord`](category-swift.struct/playandrecord.md), [`record`](category-swift.stru...
- [`interruptSpokenAudioAndMixWithOthers`](categoryoptions-swift.struct/interruptspokenaudioandmixwithothers.md) — An option that determines whether to pause spoken audio content from other sessions when your app plays its audio.
- [`mixWithOthers`](categoryoptions-swift.struct/mixwithothers.md) — An option that indicates whether audio from this session mixes with audio from active sessions in other audio apps.
- [`overrideMutedMicrophoneInterruption`](categoryoptions-swift.struct/overridemutedmicrophoneinterruption.md) — An option that indicates whether the system interrupts the audio session when it mutes the built-in microphone.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Inspecting the category configuration

- [`category`](category-swift.property.md) — The current audio session category.
- [`availableCategories`](availablecategories.md) — The audio session categories available on the current device.
- [`AVAudioSession.Category`](category-swift.struct.md) — Audio session category identifiers.
- [`categoryOptions`](categoryoptions-swift.property.md) — The set of options associated with the current audio session category.
