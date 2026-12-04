---
title: "loadAudioFiles(at:)"
path: /documentation/avfaudio/avaudiounitsampler/loadaudiofiles(at:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitsampler/loadaudiofiles(at:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# loadAudioFiles(at:)

*Instance Method*

Configures the sampler by loading the specified audio files.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func loadAudioFiles(at audioFiles: [URL]) throws
```

## Parameters

- `audioFiles`: An array of audio file URLs to load.

## Discussion

The framework loads the audio files into a new instrument with each audio file in its own sampler zone. The framework uses any information in the audio file for its placement in the instrument. For example, the root key and key range.

## See Also

### Configuring the sampler Audio Unit

- [`loadInstrument(at:)`](loadinstrument(at_)~96e763.md) — Configures the sampler with the specified instrument file.
- [`loadSoundBankInstrument(at:program:bankMSB:bankLSB:)`](loadsoundbankinstrument(at_program_bankmsb_banklsb_)~022664.md) — Loads a specific instrument from the specified soundbank.
