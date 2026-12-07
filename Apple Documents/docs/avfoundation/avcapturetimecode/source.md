---
title: "AVCaptureTimecode.Source"
path: /documentation/avfoundation/avcapturetimecode/source
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecode/source
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureTimecode.Source

*Class*

Describes a timecode source that a timecode generator can synchronize to.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
class Source
```

## Overview

`AVCaptureTimecodeSource` provides information about a specific timecode source available for synchronization in `AVCaptureTimecodeGenerator`. It includes metadata such as the source’s name, type, and unique identifier.

## Topics

### Inspecting the source

- [`displayName`](source/displayname.md) — The name of the timecode source.
- [`type`](source/type.md) — The type of timecode source.
- [`uuid`](source/uuid.md) — A unique identifier for the timecode source.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Timecode generation

- [`AVCaptureTimecodeGenerator`](../avcapturetimecodegenerator.md) — Generates and synchronizes timecode data from various sources for precise video and audio synchronization.
- [`AVCaptureTimecodeGeneratorDelegate`](../avcapturetimecodegeneratordelegate.md) — A protocol for receiving real-time timecode updates and error notifications from a timecode generator.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus`](../avcapturetimecodegenerator/synchronizationstatus.md) — Constants defining the synchronization status of a timecode generator .
- [`AVCaptureTimecode.SourceType`](sourcetype-swift.enum.md) — Defines possible sources for generating timecode in using a timecode generator.
- [`AVCaptureTimecode`](../avcapturetimecode.md) — This structure represents a timecode, adhering to SMPTE standards, which define precise time information and associated timestamps for video or audio synchronization.
- [`advanced(_:by:)`](advanced(__by_)~0c2132.md) — Generates a new timecode by adding a specified number of frames to the given timecode, handling overflow for seconds, minutes, and hours.
- [`createMetadataSampleBuffer(from:associatedWithPresentationTimeStamp:)`](createmetadatasamplebuffer(from_associatedwithpresentationtimestamp_)~28f5c7.md) — Creates a sample buffer containing Timecode Media Description metadata for integration with a video track.
- [`createMetadataSampleBuffer(from:forDuration:)`](createmetadatasamplebuffer(from_forduration_)~e18609.md) — Creates a sample buffer containing Timecode Media Description metadata for a specified duration.
