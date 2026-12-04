---
title: "loadInstrument(at:)"
path: /documentation/avfaudio/avaudiounitsampler/loadinstrument(at:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitsampler/loadinstrument(at:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# loadInstrument(at:)

*Instance Method*

Configures the sampler with the specified instrument file.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func loadInstrument(at instrumentURL: URL) throws
```

## Parameters

- `instrumentURL`: The URL of the file that contains the instrument.

## Discussion

The instrument can be one of the following types: Logic or GarageBand `EXS24`, the sampler’s native `aupreset` file, or an audio file, such as `caf`, `aiff`, `wav`, or `mp3`.

For a single audio file, the framework loads it into a new default instrument and uses any information in the audio file, such as the root key and key range, for its placement in the instrument.

## See Also

### Configuring the sampler Audio Unit

- [`loadAudioFiles(at:)`](loadaudiofiles(at_)~ac22da.md) — Configures the sampler by loading the specified audio files.
- [`loadSoundBankInstrument(at:program:bankMSB:bankLSB:)`](loadsoundbankinstrument(at_program_bankmsb_banklsb_)~022664.md) — Loads a specific instrument from the specified soundbank.
