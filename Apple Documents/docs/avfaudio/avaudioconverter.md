---
title: "AVAudioConverter"
path: /documentation/avfaudio/avaudioconverter
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter
kind: class
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioConverter

*Class*

An object that converts streams of audio between formats.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioConverter
```

## Overview

The audio converter class transforms audio between file formats and audio encodings.

Supported transformations include:

- PCM float, integer, or bit depth conversions
- PCM sample rate conversion
- PCM interleaving and deinterleaving
- Encoding PCM to compressed formats
- Decoding compressed formats to PCM

A single audio converter instance may perform more than one of the above transformations.

## Topics

### Creating an audio converter

- [`init(from:to:)`](avaudioconverter/init(from_to_)~1d2833.md) — Creates an audio converter object from the specified input and output formats.

### Converting audio formats

- [`convert(to:error:withInputFrom:)`](avaudioconverter/convert(to_error_withinputfrom_)~e17d2c.md) — Performs a conversion between audio formats, if the system supports it.
- [`AVAudioConverterInputBlock`](avaudioconverterinputblock.md) — A block to get input data for conversion, as necessary.
- [`convert(to:from:)`](avaudioconverter/convert(to_from_)~b2ff69.md) — Performs a basic conversion between audio formats that doesn’t involve converting codecs or sample rates.
- [`AVAudioConverterInputStatus`](avaudioconverterinputstatus.md) — An option that indicates the status of an audio converter input block.
- [`AVAudioConverterOutputStatus`](avaudioconverteroutputstatus.md) — An option that indicates the return status of an audio converter method.

### Resetting an audio converter

- [`reset()`](avaudioconverter/reset().md) — Resets the converter so you can convert a new audio stream.

### Getting audio converter properties

- [`channelMap`](avaudioconverter/channelmap.md) — An array of integers that indicates which input to derive each output from.
- [`dither`](avaudioconverter/dither.md) — A Boolean value that indicates whether dither is on.
- [`downmix`](avaudioconverter/downmix.md) — A Boolean value that indicates whether the framework mixes the channels instead of remapping.
- [`inputFormat`](avaudioconverter/inputformat.md) — The format of the input audio stream.
- [`outputFormat`](avaudioconverter/outputformat.md) — The format of the output audio stream.
- [`magicCookie`](avaudioconverter/magiccookie.md) — An object that contains metadata for encoders and decoders.
- [`maximumOutputPacketSize`](avaudioconverter/maximumoutputpacketsize.md) — The maximum size of an output packet, in bytes.

### Getting bit rate properties

- [`applicableEncodeBitRates`](avaudioconverter/applicableencodebitrates.md) — An array of bit rates the framework applies during encoding according to the current formats and settings.
- [`availableEncodeBitRates`](avaudioconverter/availableencodebitrates.md) — An array of all bit rates the codec provides when encoding.
- [`availableEncodeChannelLayoutTags`](avaudioconverter/availableencodechannellayouttags.md) — An array of all output channel layout tags the codec provides when encoding.
- [`bitRate`](avaudioconverter/bitrate.md) — The bit rate, in bits per second.
- [`bitRateStrategy`](avaudioconverter/bitratestrategy.md) — A key value constant the framework uses during encoding.

### Getting sample rate properties

- [`sampleRateConverterQuality`](avaudioconverter/samplerateconverterquality.md) — A sample rate converter algorithm key value.
- [`sampleRateConverterAlgorithm`](avaudioconverter/samplerateconverteralgorithm.md) — The priming method the sample rate converter or decoder uses.
- [`applicableEncodeSampleRates`](avaudioconverter/applicableencodesamplerates.md) — An array of output sample rates that the converter applies according to the current formats and settings, when encoding.
- [`availableEncodeSampleRates`](avaudioconverter/availableencodesamplerates.md) — An array of all output sample rates the codec provides when encoding.

### Getting priming information

- [`primeInfo`](avaudioconverter/primeinfo.md) — The number of priming frames the converter uses.
- [`primeMethod`](avaudioconverter/primemethod.md) — The priming method the sample rate converter or decoder uses.
- [`AVAudioConverterPrimeInfo`](avaudioconverterprimeinfo.md) — Priming information for audio conversion.
- [`AVAudioConverterPrimeMethod`](avaudioconverterprimemethod.md) — Options for the prime method property.

### Managing packet dependencies

- [`audioSyncPacketFrequency`](avaudioconverter/audiosyncpacketfrequency.md)
- [`contentSource`](avaudioconverter/contentsource.md)
- [`AVAudioContentSource`](avaudiocontentsource.md)
- [`dynamicRangeControlConfiguration`](avaudioconverter/dynamicrangecontrolconfiguration.md)
- [`AVAudioDynamicRangeControlConfiguration`](avaudiodynamicrangecontrolconfiguration.md)

### Initializers

- [`init(fromFormat:toFormat:)`](avaudioconverter/init(fromformat_toformat_)~2f702a.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Audio data

- [`AVAudioFile`](avaudiofile.md) — An object that represents an audio file that the system can open for reading or writing.
- [`AVAudioPCMBuffer`](avaudiopcmbuffer.md) — An object that represents an audio buffer you use with PCM audio formats.
- [`AVAudioCompressedBuffer`](avaudiocompressedbuffer.md) — An object that represents an audio buffer that you use for compressed audio formats.
- [`AVReadOnlyAudioPCMBuffer`](avreadonlyaudiopcmbuffer.md) — A read-only, Sendable audio buffer for safe concurrent access.
- [`AVAudioBuffer`](avaudiobuffer.md) — An object that represents a buffer of audio data with a format.
- [`AVAudioFormat`](avaudioformat.md) — An object that describes the representation of an audio format.
- [`AVAudioChannelLayout`](avaudiochannellayout.md) — An object that describes the roles of a set of audio channels.
- [`AVAudioTime`](avaudiotime.md) — An object you use to represent a moment in time.
- [Audio settings](audio-settings.md) — Configure audio processing settings using standard key and value constants.
