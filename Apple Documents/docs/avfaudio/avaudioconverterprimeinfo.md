---
title: "AVAudioConverterPrimeInfo"
path: /documentation/avfaudio/avaudioconverterprimeinfo
url: https://developer.apple.com/documentation/avfaudio/avaudioconverterprimeinfo
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioConverterPrimeInfo

*Structure*

Priming information for audio conversion.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVAudioConverterPrimeInfo
```

## Topics

### Creating priming information

- [`init()`](avaudioconverterprimeinfo/init().md) — Creates a priming information instance.
- [`init(leadingFrames:trailingFrames:)`](avaudioconverterprimeinfo/init(leadingframes_trailingframes_)~71eee6.md) — Creates a priming information instance with the specified leading and trailing frames.

### Getting frame properties

- [`leadingFrames`](avaudioconverterprimeinfo/leadingframes.md) — The number of leading (previous) input frames the converter requires to perform a high-quality conversion.
- [`trailingFrames`](avaudioconverterprimeinfo/trailingframes.md) — The number of trailing input frames, past the end input frame, the converter requires to perform a high-quality conversion.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Getting priming information

- [`primeInfo`](avaudioconverter/primeinfo.md) — The number of priming frames the converter uses.
- [`primeMethod`](avaudioconverter/primemethod.md) — The priming method the sample rate converter or decoder uses.
- [`AVAudioConverterPrimeMethod`](avaudioconverterprimemethod.md) — Options for the prime method property.
