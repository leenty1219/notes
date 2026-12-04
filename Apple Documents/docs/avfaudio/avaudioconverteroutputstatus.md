---
title: "AVAudioConverterOutputStatus"
path: /documentation/avfaudio/avaudioconverteroutputstatus
url: https://developer.apple.com/documentation/avfaudio/avaudioconverteroutputstatus
kind: enum
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioConverterOutputStatus

*Enumeration*

An option that indicates the return status of an audio converter method.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum AVAudioConverterOutputStatus
```

## Topics

### Creating an output status

- [`init(rawValue:)`](avaudioconverteroutputstatus/init(rawvalue_)~856649.md)

### Interpreting conversion results

- [`AVAudioConverterOutputStatus.haveData`](avaudioconverteroutputstatus/havedata.md) — A status that indicates that the method returns all of the requested data.
- [`AVAudioConverterOutputStatus.inputRanDry`](avaudioconverteroutputstatus/inputrandry.md) — A status that indicates the method doesn’t have enough input available to satisfy the request.
- [`AVAudioConverterOutputStatus.endOfStream`](avaudioconverteroutputstatus/endofstream.md) — A status that indicates the method reaches the end of the stream, and doesn’t return any data.
- [`AVAudioConverterOutputStatus.error`](avaudioconverteroutputstatus/error.md) — A status that indicates the method encounters an error.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Converting audio formats

- [`convert(to:error:withInputFrom:)`](avaudioconverter/convert(to_error_withinputfrom_)~e17d2c.md) — Performs a conversion between audio formats, if the system supports it.
- [`AVAudioConverterInputBlock`](avaudioconverterinputblock.md) — A block to get input data for conversion, as necessary.
- [`convert(to:from:)`](avaudioconverter/convert(to_from_)~b2ff69.md) — Performs a basic conversion between audio formats that doesn’t involve converting codecs or sample rates.
- [`AVAudioConverterInputStatus`](avaudioconverterinputstatus.md) — An option that indicates the status of an audio converter input block.
