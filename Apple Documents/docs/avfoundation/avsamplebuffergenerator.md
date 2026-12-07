---
title: "AVSampleBufferGenerator"
path: /documentation/avfoundation/avsamplebuffergenerator
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffergenerator
kind: class
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVSampleBufferGenerator

*Class*

An object that creates sample buffers.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class AVSampleBufferGenerator
```

## Overview

Each request for `CMSampleBuffer` creation is described in an `AVSampleBufferRequest` object. The [`CMSampleBuffer`](../coremedia/cmsamplebuffer.md) opaque objects are returned synchronously. If requested, sample data may be loaded asynchronously (depending on file format support).

## Topics

### Creating sample buffer generators

- [`init(asset:timebase:)`](avsamplebuffergenerator/init(asset_timebase_)~054d58.md) — Creates a new sample buffer generator.

### Creating a sample buffer

- [`makeSampleBuffer(for:)`](avsamplebuffergenerator/makesamplebuffer(for_)~53ab0c.md) — Creates a sample buffer, and attempts to load its data asynchronously if requested.
- [`makeBatch()`](avsamplebuffergenerator/makebatch().md) — Creates a batch object to handle generating multiple sample buffers.
- [`makeSampleBuffer(for:addTo:)`](avsamplebuffergenerator/makesamplebuffer(for_addto_)~388803.md) — Creates a sample buffer and attempts to defer I/O for its data.
- [`createSampleBuffer(for:)`](avsamplebuffergenerator/createsamplebuffer(for_)~a7762d.md) — Creates a new sample buffer reference for the specified buffer request. *(deprecated)*

### Retrieving sample buffer data

- [`notifyOfDataReady(for:completionHandler:)`](avsamplebuffergenerator/notifyofdataready(for_completionhandler_)~0b841a.md) — Notifies the sample buffer generator when data is ready for the sample buffer reference or an error has occurred.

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

### Sample buffer generation

- [Playing custom audio with your own player](../avfaudio/playing-custom-audio-with-your-own-player.md) — Construct an audio player to play your custom audio data, and optionally take advantage of the advanced features of AirPlay 2.
- [`AVSampleBufferRequest`](avsamplebufferrequest.md) — An object that describes a sample buffer creation request.
- [`AVSampleBufferGeneratorBatch`](avsamplebuffergeneratorbatch.md) — An object that generates sample buffers in a batch.
