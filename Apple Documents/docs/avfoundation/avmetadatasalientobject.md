---
title: "AVMetadataSalientObject"
path: /documentation/avfoundation/avmetadatasalientobject
url: https://developer.apple.com/documentation/avfoundation/avmetadatasalientobject
kind: class
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# AVMetadataSalientObject

*Class*

An object representing a single salient area in a picture.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
class AVMetadataSalientObject
```

## Overview

This object is an immutable type that describes the various features of the salient object in a picture.

## Topics

### Inspecting metadata

- [`objectID`](avmetadatasalientobject/objectid.md) — An integer value that defines the unique identifier of an object in a picture.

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
