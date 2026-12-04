---
title: "Audio Unit plug-ins"
path: /documentation/avfaudio/audio-units
url: https://developer.apple.com/documentation/avfaudio/audio-units
kind: collectionGroup
module: AVFAudio
---

# Audio Unit plug-ins

*API Collection*

Add built-in and custom Audio Unit plug-ins to an audio engine to process, generate, and play audio.

## Topics

### Audio Unit setup

- [Creating an Audio Unit extension](creating-an-audio-unit-extension.md) — Build an extension by using an Xcode template.
- [`AVAudioUnit`](avaudiounit.md) — A subclass of the audio node class that, processes audio either in real time or nonreal time, depending on the type of the audio unit.

### Component management

- [`AVAudioUnitComponent`](avaudiounitcomponent.md) — An object that provides details about an audio unit.
- [`AVAudioUnitComponentManager`](avaudiounitcomponentmanager.md) — An object that provides a way to search and query audio components that the system registers.

### Audio effects

- [`AVAudioUnitEQ`](avaudiouniteq.md) — An object that implements a multiband equalizer.
- [`AVAudioUnitDistortion`](avaudiounitdistortion.md) — An object that implements a multistage distortion effect.
- [`AVAudioUnitDelay`](avaudiounitdelay.md) — An object that implements a delay effect.
- [`AVAudioUnitReverb`](avaudiounitreverb.md) — An object that implements a reverb effect.
- [`AVAudioUnitEffect`](avaudiouniteffect.md) — An object that processes audio in real time.

### Time effects

- [`AVAudioUnitTimePitch`](avaudiounittimepitch.md) — An object that provides a good-quality playback rate and pitch shifting independently of each other.
- [`AVAudioUnitVarispeed`](avaudiounitvarispeed.md) — An object that allows control of the playback rate.
- [`AVAudioUnitTimeEffect`](avaudiounittimeeffect.md) — An object that processes audio in nonreal time.

### Audio generation

- [`AVAudioUnitGenerator`](avaudiounitgenerator.md) — An object that generates audio output.

### MIDI instruments

- [`AVAudioUnitMIDIInstrument`](avaudiounitmidiinstrument.md) — An object that represents music devices or remote instruments.

## See Also

### Audio Unit plug-ins and effects

- [Creating custom audio effects](creating-custom-audio-effects.md) — Add custom audio-effect processing to apps like Logic Pro X and GarageBand by creating Audio Unit (AU) plug-ins.
