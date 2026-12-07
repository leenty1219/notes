---
title: "AVMetadataHumanFullBodyObject"
path: /documentation/avfoundation/avmetadatahumanfullbodyobject
url: https://developer.apple.com/documentation/avfoundation/avmetadatahumanfullbodyobject
kind: class
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# AVMetadataHumanFullBodyObject

*Class*

An object that represents a detected human full body in a picture.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
class AVMetadataHumanFullBodyObject
```

## Overview

On supported platforms, [`AVCaptureMetadataOutput`](avcapturemetadataoutput.md) outputs arrays of detected human full body objects.

## Relationships

### Inherits From

- [`AVMetadataBodyObject`](avmetadatabodyobject.md) — An abstract class that defines the interface for a metadata body object.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Bodies

- [`AVMetadataBodyObject`](avmetadatabodyobject.md) — An abstract class that defines the interface for a metadata body object.
- [`AVMetadataCatBodyObject`](avmetadatacatbodyobject.md) — An object representing a single detected cat body in a picture.
- [`AVMetadataDogBodyObject`](avmetadatadogbodyobject.md) — An object representing a single detected dog body in a picture.
- [`AVMetadataHumanBodyObject`](avmetadatahumanbodyobject.md) — An object representing a single detected human body in a picture.
