---
title: "AVAudioUnitSampler"
path: /documentation/avfaudio/avaudiounitsampler
url: https://developer.apple.com/documentation/avfaudio/avaudiounitsampler
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitSampler

*Class*

An object that you configure with one or more instrument samples, based on Apple’s Sampler audio unit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnitSampler
```

## Overview

An `AVAudioUnitSampler` is an [`AVAudioUnit`](avaudiounit.md) for Apple’s Sampler audio unit.

You configure the sampler by loading instruments from different types of files. These include an `aupreset` file, DLS, or SF2 sound bank; an EXS24 instrument; a single audio file; or an array of audio files.

The output of a `AVAudioUnitSampler` is a single stereo bus.

## Topics

### Configuring the sampler Audio Unit

- [`loadInstrument(at:)`](avaudiounitsampler/loadinstrument(at_)~96e763.md) — Configures the sampler with the specified instrument file.
- [`loadAudioFiles(at:)`](avaudiounitsampler/loadaudiofiles(at_)~ac22da.md) — Configures the sampler by loading the specified audio files.
- [`loadSoundBankInstrument(at:program:bankMSB:bankLSB:)`](avaudiounitsampler/loadsoundbankinstrument(at_program_bankmsb_banklsb_)~022664.md) — Loads a specific instrument from the specified soundbank.

### Getting and setting sampler values

- [`globalTuning`](avaudiounitsampler/globaltuning.md) — An adjustment for the tuning of all the played notes.
- [`overallGain`](avaudiounitsampler/overallgain.md) — An adjustment for the gain of all the played notes, in decibels.
- [`stereoPan`](avaudiounitsampler/stereopan.md) — An adjustment for the stereo panning of all the played notes.
- [`masterGain`](avaudiounitsampler/mastergain.md) — An adjustment for the gain of all the played notes, in decibels. *(deprecated)*

## Relationships

### Inherits From

- [`AVAudioUnitMIDIInstrument`](avaudiounitmidiinstrument.md) — An object that represents music devices or remote instruments.

### Conforms To

- [`AVAudio3DMixing`](avaudio3dmixing.md) — A collection of properties that define 3D mixing properties.
- [`AVAudioMixing`](avaudiomixing.md) — A collection of properties that are applicable to the input bus of a mixer node.
- [`AVAudioStereoMixing`](avaudiostereomixing.md) — A protocol that defines stereo mixing properties a mixer uses.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### MIDI sequencing and instruments

- [`AVAudioSequencer`](avaudiosequencer.md) — An object that plays audio from a collection of MIDI events the system organizes into music tracks.
- [`AVMIDIEventListBlock`](avmidieventlistblock.md)
