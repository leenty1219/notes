---
title: "AVAudioUnitDistortionPreset"
path: /documentation/avfaudio/avaudiounitdistortionpreset
url: https://developer.apple.com/documentation/avfaudio/avaudiounitdistortionpreset
kind: enum
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioUnitDistortionPreset

*Enumeration*

Constants that represent preset audio distortions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum AVAudioUnitDistortionPreset
```

## Topics

### Creating a distortion preset

- [`init(rawValue:)`](avaudiounitdistortionpreset/init(rawvalue_)~856649.md)

### Choosing a drum preset

- [`AVAudioUnitDistortionPreset.drumsBitBrush`](avaudiounitdistortionpreset/drumsbitbrush.md) — A preset that represents a bit brush drums distortion.
- [`AVAudioUnitDistortionPreset.drumsBufferBeats`](avaudiounitdistortionpreset/drumsbufferbeats.md) — A preset that represents a buffer beat drums distortion.
- [`AVAudioUnitDistortionPreset.drumsLoFi`](avaudiounitdistortionpreset/drumslofi.md) — A preset that represents a low fidelity drums distortion.

### Choosing a multi-effect preset

- [`AVAudioUnitDistortionPreset.multiBrokenSpeaker`](avaudiounitdistortionpreset/multibrokenspeaker.md) — A preset that represents a broken speaker distortion.
- [`AVAudioUnitDistortionPreset.multiCellphoneConcert`](avaudiounitdistortionpreset/multicellphoneconcert.md) — A preset that represents a cellphone concert distortion.
- [`AVAudioUnitDistortionPreset.multiDecimated1`](avaudiounitdistortionpreset/multidecimated1.md) — A preset that represents a variant of the decimated distortion.
- [`AVAudioUnitDistortionPreset.multiDecimated2`](avaudiounitdistortionpreset/multidecimated2.md) — A preset that represents a variant of the decimated distortion.
- [`AVAudioUnitDistortionPreset.multiDecimated3`](avaudiounitdistortionpreset/multidecimated3.md) — A preset that represents a variant of the decimated distortion.
- [`AVAudioUnitDistortionPreset.multiDecimated4`](avaudiounitdistortionpreset/multidecimated4.md) — A preset that represents a variant of the decimated distortion.
- [`AVAudioUnitDistortionPreset.multiDistortedFunk`](avaudiounitdistortionpreset/multidistortedfunk.md) — A preset that represents a distorted funk distortion.
- [`AVAudioUnitDistortionPreset.multiDistortedCubed`](avaudiounitdistortionpreset/multidistortedcubed.md) — A preset that represents a distorted cubed distortion.
- [`AVAudioUnitDistortionPreset.multiDistortedSquared`](avaudiounitdistortionpreset/multidistortedsquared.md) — A preset that represents a distorted squared distortion.
- [`AVAudioUnitDistortionPreset.multiEcho1`](avaudiounitdistortionpreset/multiecho1.md) — A preset that represents a variant of an echo distortion.
- [`AVAudioUnitDistortionPreset.multiEcho2`](avaudiounitdistortionpreset/multiecho2.md) — A preset that represents a variant of an echo distortion.
- [`AVAudioUnitDistortionPreset.multiEchoTight1`](avaudiounitdistortionpreset/multiechotight1.md) — A preset that represents a variant of a tight echo distortion.
- [`AVAudioUnitDistortionPreset.multiEchoTight2`](avaudiounitdistortionpreset/multiechotight2.md) — A preset that represents a variant of a tight echo distortion.
- [`AVAudioUnitDistortionPreset.multiEverythingIsBroken`](avaudiounitdistortionpreset/multieverythingisbroken.md) — A preset that represents an everything-is-broken distortion.

### Choosing a speech preset

- [`AVAudioUnitDistortionPreset.speechAlienChatter`](avaudiounitdistortionpreset/speechalienchatter.md) — A preset that represents an alien chatter distortion.
- [`AVAudioUnitDistortionPreset.speechCosmicInterference`](avaudiounitdistortionpreset/speechcosmicinterference.md) — A preset that represents a cosmic interference distortion.
- [`AVAudioUnitDistortionPreset.speechGoldenPi`](avaudiounitdistortionpreset/speechgoldenpi.md) — A preset that represents a golden pi distortion.
- [`AVAudioUnitDistortionPreset.speechRadioTower`](avaudiounitdistortionpreset/speechradiotower.md) — A preset that represents a radio tower distortion.
- [`AVAudioUnitDistortionPreset.speechWaves`](avaudiounitdistortionpreset/speechwaves.md) — A preset that represents a speech wave distortion.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the distortion

- [`loadFactoryPreset(_:)`](avaudiounitdistortion/loadfactorypreset(__)~ce4db9.md) — Configures the audio distortion unit by loading a distortion preset.
