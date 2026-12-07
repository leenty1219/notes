---
title: "AudioSampleType"
path: /documentation/coreaudiotypes/audiosampletype
url: https://developer.apple.com/documentation/coreaudiotypes/audiosampletype
kind: typealias
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioSampleType

*Type Alias*

The canonical audio data sample type for input and output.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
typealias AudioSampleType = Int16
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
typealias AudioSampleType = Float32
```
*Platforms: Mac Catalyst, macOS*

## Discussion

The canonical audio sample type for input and output in iPhone OS is linear PCM with 16-bit integer samples.

## See Also

### Common Types

- [`AVAudioInteger`](avaudiointeger.md) — An integer type for audio operations.
- [`AVAudioUInteger`](avaudiouinteger.md) — An unsigned integer type for audio operations.
- [`AudioSessionID`](audiosessionid.md) — A unique identifier of an audio session.
- [`kAudioUnitSampleFractionBits`](kaudiounitsamplefractionbits.md) — The number of fractional bits in fixed-point samples.
- [`COREAUDIOTYPES_VERSION`](coreaudiotypes_version.md) — A value that represents the Core Audio Types version.
- [`AudioUnitSampleType`](audiounitsampletype.md) — The canonical audio data sample type for audio processing. *(deprecated)*
- [`AudioFormatListItem`](audioformatlistitem.md)
