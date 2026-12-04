---
title: "AVMetadataCinematicVideoMetadataObject"
path: /documentation/avfoundation/avmetadatacinematicvideometadataobject
url: https://developer.apple.com/documentation/avfoundation/avmetadatacinematicvideometadataobject
kind: class
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# AVMetadataCinematicVideoMetadataObject

*Class*

A metadata object containing opaque Cinematic video metadata for Cinematic video editing.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
class AVMetadataCinematicVideoMetadataObject
```

## Overview

This object represents Cinematic video metadata captured during a recording session using [`AVCaptureMetadataOutput`](avcapturemetadataoutput.md).

## Topics

### Instance Properties

- [`timedMetadataGroup`](avmetadatacinematicvideometadataobject/timedmetadatagroup.md) — A timed metadata group containing the Cinematic video metadata.

### Type Properties

- [`cinematicVideoMetadataFormatDescription`](avmetadatacinematicvideometadataobject/cinematicvideometadataformatdescription.md) — The format description for Cinematic video timed metadata sample buffers.

## Relationships

### Inherits From

- [`AVMetadataObject`](avmetadataobject.md) — The abstract superclass for objects provided by a metadata capture output.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
