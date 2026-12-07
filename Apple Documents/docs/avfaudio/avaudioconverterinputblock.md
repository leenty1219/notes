---
title: "AVAudioConverterInputBlock"
path: /documentation/avfaudio/avaudioconverterinputblock
url: https://developer.apple.com/documentation/avfaudio/avaudioconverterinputblock
kind: typealias
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioConverterInputBlock

*Type Alias*

A block to get input data for conversion, as necessary.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias AVAudioConverterInputBlock = (AVAudioPacketCount, UnsafeMutablePointer<AVAudioConverterInputStatus>) -> AVAudioBuffer?
```

## See Also

### Converting audio formats

- [`convert(to:error:withInputFrom:)`](avaudioconverter/convert(to_error_withinputfrom_)~e17d2c.md) — Performs a conversion between audio formats, if the system supports it.
- [`convert(to:from:)`](avaudioconverter/convert(to_from_)~b2ff69.md) — Performs a basic conversion between audio formats that doesn’t involve converting codecs or sample rates.
- [`AVAudioConverterInputStatus`](avaudioconverterinputstatus.md) — An option that indicates the status of an audio converter input block.
- [`AVAudioConverterOutputStatus`](avaudioconverteroutputstatus.md) — An option that indicates the return status of an audio converter method.
