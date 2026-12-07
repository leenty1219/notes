---
title: "AVMetadataBodyObject"
path: /documentation/avfoundation/avmetadatabodyobject
url: https://developer.apple.com/documentation/avfoundation/avmetadatabodyobject
kind: class
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# AVMetadataBodyObject

*Class*

An abstract class that defines the interface for a metadata body object.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
class AVMetadataBodyObject
```

## Overview

A metadata body object represents a single detected body in a picture. It’s the base object used to represent bodies, for example [`AVMetadataHumanBodyObject`](avmetadatahumanbodyobject.md), [`AVMetadataDogBodyObject`](avmetadatadogbodyobject.md), and [`AVMetadataCatBodyObject`](avmetadatacatbodyobject.md).

## Topics

### Inspecting metadata

- [`bodyID`](avmetadatabodyobject/bodyid.md) — An integer value that defines the unique identifier of an object in a picture.

## Relationships

### Inherits From

- [`AVMetadataObject`](avmetadataobject.md) — The abstract superclass for objects provided by a metadata capture output.

### Inherited By

- [`AVMetadataCatBodyObject`](avmetadatacatbodyobject.md) — An object representing a single detected cat body in a picture.
- [`AVMetadataDogBodyObject`](avmetadatadogbodyobject.md) — An object representing a single detected dog body in a picture.
- [`AVMetadataHumanBodyObject`](avmetadatahumanbodyobject.md) — An object representing a single detected human body in a picture.
- [`AVMetadataHumanFullBodyObject`](avmetadatahumanfullbodyobject.md) — An object that represents a detected human full body in a picture.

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

- [`AVMetadataCatBodyObject`](avmetadatacatbodyobject.md) — An object representing a single detected cat body in a picture.
- [`AVMetadataDogBodyObject`](avmetadatadogbodyobject.md) — An object representing a single detected dog body in a picture.
- [`AVMetadataHumanBodyObject`](avmetadatahumanbodyobject.md) — An object representing a single detected human body in a picture.
- [`AVMetadataHumanFullBodyObject`](avmetadatahumanfullbodyobject.md) — An object that represents a detected human full body in a picture.
