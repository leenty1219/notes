---
title: "convert(to:from:)"
path: /documentation/avfaudio/avaudioconverter/convert(to:from:)
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/convert(to:from:)
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# convert(to:from:)

*Instance Method*

Performs a basic conversion between audio formats that doesn’t involve converting codecs or sample rates.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func convert(to outputBuffer: AVAudioPCMBuffer, from inputBuffer: AVAudioPCMBuffer) throws
```

## Parameters

- `outputBuffer`: The output audio buffer.
- `inputBuffer`: The input audio buffer.

## Discussion

The output buffer’s [`frameCapacity`](../avaudiopcmbuffer/framecapacity.md) value needs to be at least at large as the [`frameLength`](../avaudiopcmbuffer/framelength.md) value of the `inputBuffer`.

## See Also

### Converting audio formats

- [`convert(to:error:withInputFrom:)`](convert(to_error_withinputfrom_)~e17d2c.md) — Performs a conversion between audio formats, if the system supports it.
- [`AVAudioConverterInputBlock`](../avaudioconverterinputblock.md) — A block to get input data for conversion, as necessary.
- [`AVAudioConverterInputStatus`](../avaudioconverterinputstatus.md) — An option that indicates the status of an audio converter input block.
- [`AVAudioConverterOutputStatus`](../avaudioconverteroutputstatus.md) — An option that indicates the return status of an audio converter method.
