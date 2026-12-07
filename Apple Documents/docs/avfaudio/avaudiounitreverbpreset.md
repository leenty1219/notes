---
title: "AVAudioUnitReverbPreset"
path: /documentation/avfaudio/avaudiounitreverbpreset
url: https://developer.apple.com/documentation/avfaudio/avaudiounitreverbpreset
kind: enum
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioUnitReverbPreset

*Enumeration*

Constants that represent preset reverbs.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum AVAudioUnitReverbPreset
```

## Topics

### Creating a reverb preset

- [`init(rawValue:)`](avaudiounitreverbpreset/init(rawvalue_)~856649.md)

### Choosing a room preset

- [`AVAudioUnitReverbPreset.smallRoom`](avaudiounitreverbpreset/smallroom.md) — A preset that represents a reverb with the acoustic characteristics of a small-sized room environment.
- [`AVAudioUnitReverbPreset.mediumRoom`](avaudiounitreverbpreset/mediumroom.md) — A preset that represents a reverb with the acoustic characteristics of a medium-sized room environment.
- [`AVAudioUnitReverbPreset.largeRoom`](avaudiounitreverbpreset/largeroom.md) — A preset that represents a reverb with the acoustic characteristics of a large-sized room environment.
- [`AVAudioUnitReverbPreset.largeRoom2`](avaudiounitreverbpreset/largeroom2.md) — A preset that represents a reverb with the acoustic characteristics of an alternative large-sized room environment.

### Choosing a hall preset

- [`AVAudioUnitReverbPreset.mediumHall`](avaudiounitreverbpreset/mediumhall.md) — A preset that represents a reverb with the acoustic characteristics of a medium-sized hall environment.
- [`AVAudioUnitReverbPreset.largeHall`](avaudiounitreverbpreset/largehall.md) — A preset that represents a reverb with the acoustic characteristics of a large-sized hall environment.
- [`AVAudioUnitReverbPreset.mediumHall2`](avaudiounitreverbpreset/mediumhall2.md) — A preset that represents a reverb with the acoustic characteristics of an alternative medium-sized hall environment.
- [`AVAudioUnitReverbPreset.mediumHall3`](avaudiounitreverbpreset/mediumhall3.md) — A preset that represents a reverb with the acoustic characteristics of an alternative medium-sized hall environment.
- [`AVAudioUnitReverbPreset.largeHall2`](avaudiounitreverbpreset/largehall2.md) — A preset that represents a reverb with the acoustic characteristics of an alternative large-sized hall environment.

### Choosing other presets

- [`AVAudioUnitReverbPreset.plate`](avaudiounitreverbpreset/plate.md) — A preset that represents a reverb with the acoustic characteristics of a plate environment.
- [`AVAudioUnitReverbPreset.mediumChamber`](avaudiounitreverbpreset/mediumchamber.md) — A preset that represents a reverb with the acoustic characteristics of a medium-sized chamber environment.
- [`AVAudioUnitReverbPreset.largeChamber`](avaudiounitreverbpreset/largechamber.md) — A preset that represents a reverb with the acoustic characteristics of a large-sized chamber environment.
- [`AVAudioUnitReverbPreset.cathedral`](avaudiounitreverbpreset/cathedral.md) — A preset that represents a reverb with the acoustic characteristics of a cathedral environment.
- [`AVAudioUnitReverbPreset.outdoorGeneral`](avaudiounitreverbpreset/outdoorgeneral.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Loading a reverb preset

- [`loadFactoryPreset(_:)`](avaudiounitreverb/loadfactorypreset(__)~ce4db9.md) — Configures the audio unit as a reverb preset.
