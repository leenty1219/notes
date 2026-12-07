---
title: "loadSoundBankInstrument(at:program:bankMSB:bankLSB:)"
path: /documentation/avfaudio/avaudiounitsampler/loadsoundbankinstrument(at:program:bankmsb:banklsb:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitsampler/loadsoundbankinstrument(at:program:bankmsb:banklsb:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# loadSoundBankInstrument(at:program:bankMSB:bankLSB:)

*Instance Method*

Loads a specific instrument from the specified soundbank.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func loadSoundBankInstrument(at bankURL: URL, program: UInt8, bankMSB: UInt8, bankLSB: UInt8) throws
```

## Parameters

- `bankURL`: The URL for a soundbank file, either a DLS bank (`.dls`) or a SoundFont bank (`.sf2`).
- `program`: The program number for the instrument to load.
- `bankMSB`: The most significant bit for the bank number for the instrument to load. This is usually `0x79` for melodic instruments and `0x78` for percussion instruments.
- `bankLSB`: The least significant bit for the bank number for the instrument to load. This is often `0` and represents the bank variation.

## Discussion

> **Important**
>
>  This method reads from the file and allocates memory. Don’t call it on a real-time thread.

## See Also

### Configuring the sampler Audio Unit

- [`loadInstrument(at:)`](loadinstrument(at_)~96e763.md) — Configures the sampler with the specified instrument file.
- [`loadAudioFiles(at:)`](loadaudiofiles(at_)~ac22da.md) — Configures the sampler by loading the specified audio files.
