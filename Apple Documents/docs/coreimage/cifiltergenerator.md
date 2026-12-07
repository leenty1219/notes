---
title: "CIFilterGenerator"
path: /documentation/coreimage/cifiltergenerator
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator
kind: class
module: Core Image
platforms: "macOS 10.5+"
---

# CIFilterGenerator

*Class*

An object that creates and configures chains of individual image filters.

**Availability:** macOS 10.5+

```swift
class CIFilterGenerator
```

## Overview

The `CIFilterGenerator` class provides methods for creating a [`CIFilter`](cifilter-swift.class.md) object by chaining together existing `CIFilter` objects to create complex effects. (A **filter chain** refers to the `CIFilter` objects that are connected in the `CIFilterGenerator` object.) The complex effect can be encapsulated as a [`CIFilterGenerator`](cifiltergenerator.md) object and saved as a file so that it can be used again. The **filter generator file** contains an archived instance  of all the `CIFilter` objects that are chained together.

Any filter generator files that you copy to `/Library/Graphics/Image Units/` are loaded when any of the loading methods provided by the [`CIPlugIn`](ciplugin.md) class are invoked. A `CIFilterGenerator` object is registered by its filename or, if present, by a class attribute that you supply in its description.

You can create a  `CIFilterGenerator` object  programmatically, using the methods provided by the `CIFilterGenerator` class, or by using the editor view provided by Core Image.

## Topics

### Initializing a Filter Generator Object

- [`init(contentsOf:)`](cifiltergenerator/init(contentsof_)~d53f41.md) — Initializes a filter generator object with the contents of a filter generator file.

### Connecting and Disconnecting Objects

- [`connect(_:withKey:to:withKey:)`](cifiltergenerator/connect(__withkey_to_withkey_)~3f53b2.md) — Adds an object to the filter chain.
- [`disconnectObject(_:withKey:to:withKey:)`](cifiltergenerator/disconnectobject(__withkey_to_withkey_)~c1979c.md) — Removes the connection between two objects in the filter chain.

### Managing Exported Keys

- [`exportedKeys`](cifiltergenerator/exportedkeys.md) — Returns an array of the exported keys.
- [`exportKey(_:from:withName:)`](cifiltergenerator/exportkey(__from_withname_)~813872.md) — Exports an input or output key of an object in the filter chain.
- [`removeExportedKey(_:)`](cifiltergenerator/removeexportedkey(__)~45ade7.md) — Removes a key that was previously exported.
- [`setAttributes(_:forExportedKey:)`](cifiltergenerator/setattributes(__forexportedkey_)~381c59.md) — Sets a dictionary of attributes for an exported key.

### Setting and Getting Class Attributes

- [`classAttributes`](cifiltergenerator/classattributes.md) — The class attributes associated with the filter.

### Archiving a Filter Generator Object

- [`write(to:atomically:)`](cifiltergenerator/write(to_atomically_)~8021e2.md) — Archives a filter generator object to a filter generator file.

### Registering a Filter Chain

- [`registerFilterName(_:)`](cifiltergenerator/registerfiltername(__)~30535f.md) — Registers the name associated with a filter chain.

### Creating a Filter from a Filter Chain

- [`filter()`](cifiltergenerator/filter().md) — Creates a filter object based on the filter chain.

### Constants

- [Exported Keys](exported-keys.md) — Keys for the exported parameters of a filter generator object.

### Initializers

- [`init(coder:)`](cifiltergenerator/init(coder_)~4dd5ba.md)
- [`init(contentsOfURL:)`](cifiltergenerator/init(contentsofurl_)-4nqjf~03c7d2.md)
- [`init(contentsOfURL:)`](cifiltergenerator/init(contentsofurl_)-8q8ic~048cb0.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CIFilterConstructor`](cifilterconstructor.md) — A general interface for objects that produce filters.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Image Units

- [`CIPlugIn`](ciplugin.md) — The mechanism for loading image units in macOS.
- [`CIPlugInRegistration`](cipluginregistration.md) — The interface for loading Core Image image units.
- [`CIFilterConstructor`](cifilterconstructor.md) — A general interface for objects that produce filters.
