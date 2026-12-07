---
title: "AVSampleBufferRequest"
path: /documentation/avfoundation/avsamplebufferrequest
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrequest
kind: class
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVSampleBufferRequest

*Class*

An object that describes a sample buffer creation request.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class AVSampleBufferRequest
```

## Topics

### Creating a request

- [`init(start:)`](avsamplebufferrequest/init(start_)~72327d.md) — Creates a newly allocated sample buffer request with the specified sample cursor.

### Configuring sample buffer request parameters

- [`direction`](avsamplebufferrequest/direction-swift.property.md) — The buffer sample direction.
- [`AVSampleBufferRequest.Direction`](avsamplebufferrequest/direction-swift.enum.md) — The modes that describe the buffer request direction.
- [`limitCursor`](avsamplebufferrequest/limitcursor.md) — The limiting position for sample loading.
- [`maxSampleCount`](avsamplebufferrequest/maxsamplecount.md) — The maximum number of samples to load.
- [`mode`](avsamplebufferrequest/mode-swift.property.md) — The sample buffer request mode.
- [`AVSampleBufferRequest.Mode`](avsamplebufferrequest/mode-swift.enum.md) — The modes in which a sample buffer generator processes a request.
- [`overrideTime`](avsamplebufferrequest/overridetime.md) — The deadline for sample data and output PTS for the sample buffer.
- [`preferredMinSampleCount`](avsamplebufferrequest/preferredminsamplecount.md) — The preferred minimum number of samples to load.
- [`startCursor`](avsamplebufferrequest/startcursor.md) — The starting cursor position.

### Initializers

- [`init(startCursor:)`](avsamplebufferrequest/init(startcursor_)~8f1a80.md)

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

## See Also

### Sample buffer generation

- [Playing custom audio with your own player](../avfaudio/playing-custom-audio-with-your-own-player.md) — Construct an audio player to play your custom audio data, and optionally take advantage of the advanced features of AirPlay 2.
- [`AVSampleBufferGenerator`](avsamplebuffergenerator.md) — An object that creates sample buffers.
- [`AVSampleBufferGeneratorBatch`](avsamplebuffergeneratorbatch.md) — An object that generates sample buffers in a batch.
