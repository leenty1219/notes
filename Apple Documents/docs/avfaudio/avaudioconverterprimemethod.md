---
title: "AVAudioConverterPrimeMethod"
path: /documentation/avfaudio/avaudioconverterprimemethod
url: https://developer.apple.com/documentation/avfaudio/avaudioconverterprimemethod
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioConverterPrimeMethod

*Enumeration*

Options for the prime method property.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum AVAudioConverterPrimeMethod
```

## Overview

For more information, see [`AVAudioConverterPrimeInfo`](avaudioconverterprimeinfo.md).

## Topics

### Creating a priming method

- [`init(rawValue:)`](avaudioconverterprimemethod/init(rawvalue_)~856649.md)

### Choosing a priming method

- [`AVAudioConverterPrimeMethod.pre`](avaudioconverterprimemethod/pre.md) — An option to prime with leading and trailing input frames.
- [`AVAudioConverterPrimeMethod.normal`](avaudioconverterprimemethod/normal.md) — An option to prime with trailing (zero latency) frames where the converter assumes the leading frames are silence.
- [`AVAudioConverterPrimeMethod.none`](avaudioconverterprimemethod/none.md) — An option to prime the converter assumes leading and trailing frames are silence.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting priming information

- [`primeInfo`](avaudioconverter/primeinfo.md) — The number of priming frames the converter uses.
- [`primeMethod`](avaudioconverter/primemethod.md) — The priming method the sample rate converter or decoder uses.
- [`AVAudioConverterPrimeInfo`](avaudioconverterprimeinfo.md) — Priming information for audio conversion.
