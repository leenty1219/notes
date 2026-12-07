---
title: "AudioUnitSampleType"
path: /documentation/coreaudiotypes/audiounitsampletype
url: https://developer.apple.com/documentation/coreaudiotypes/audiounitsampletype
kind: typealias
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioUnitSampleType

*Type Alias*

The canonical audio data sample type for audio processing.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
typealias AudioUnitSampleType = Int32
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
typealias AudioUnitSampleType = Float32
```
*Platforms: Mac Catalyst, macOS*

## Discussion

The canonical audio sample type for audio units and other audio processing in iPhone OS is noninterleaved linear PCM with 8.24-bit fixed-point samples.

## See Also

### Common Types

- [`AVAudioInteger`](avaudiointeger.md) — An integer type for audio operations.
- [`AVAudioUInteger`](avaudiouinteger.md) — An unsigned integer type for audio operations.
- [`AudioSessionID`](audiosessionid.md) — A unique identifier of an audio session.
- [`kAudioUnitSampleFractionBits`](kaudiounitsamplefractionbits.md) — The number of fractional bits in fixed-point samples.
- [`COREAUDIOTYPES_VERSION`](coreaudiotypes_version.md) — A value that represents the Core Audio Types version.
- [`AudioSampleType`](audiosampletype.md) — The canonical audio data sample type for input and output. *(deprecated)*
- [`AudioFormatListItem`](audioformatlistitem.md)
