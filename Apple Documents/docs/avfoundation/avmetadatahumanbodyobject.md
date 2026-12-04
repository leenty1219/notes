---
title: "AVMetadataHumanBodyObject"
path: /documentation/avfoundation/avmetadatahumanbodyobject
url: https://developer.apple.com/documentation/avfoundation/avmetadatahumanbodyobject
kind: class
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# AVMetadataHumanBodyObject

*Class*

An object representing a single detected human body in a picture.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
class AVMetadataHumanBodyObject
```

## Overview

This object is an immutable type that describes the various features found in the human body in a picture.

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
- [`AVMetadataHumanFullBodyObject`](avmetadatahumanfullbodyobject.md) — An object that represents a detected human full body in a picture.
