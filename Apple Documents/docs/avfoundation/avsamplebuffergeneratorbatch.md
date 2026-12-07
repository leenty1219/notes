---
title: "AVSampleBufferGeneratorBatch"
path: /documentation/avfoundation/avsamplebuffergeneratorbatch
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffergeneratorbatch
kind: class
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVSampleBufferGeneratorBatch

*Class*

An object that generates sample buffers in a batch.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class AVSampleBufferGeneratorBatch
```

## Overview

The benefit of batching is it aggregates adjacent I/O requests and overlaps them when possible for all sample buffers within the batch.

## Topics

### Preparing a batch

- [`makeDataReady(completionHandler:)`](avsamplebuffergeneratorbatch/makedataready(completionhandler_)~86512c.md) — Loads sample data asynchronously for all sample buffers within a batch.

### Canceling a batch

- [`cancel()`](avsamplebuffergeneratorbatch/cancel().md) — Cancels any I/O for this batch.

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
- [`AVSampleBufferGenerator`](avsamplebuffergenerator.md) — An object that creates sample buffers.
