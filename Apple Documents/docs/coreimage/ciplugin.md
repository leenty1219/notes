---
title: "CIPlugIn"
path: /documentation/coreimage/ciplugin
url: https://developer.apple.com/documentation/coreimage/ciplugin
kind: class
module: Core Image
platforms: "macOS 10.4+"
---

# CIPlugIn

*Class*

The mechanism for loading image units in macOS.

**Availability:** macOS 10.4+

```swift
class CIPlugIn
```

## Overview

An image unit is an image processing bundle that contains one or more Core Image filters. Th`e.plugin` extension indicates one or more filters packaged as an image unit.

> **Note**
>
>  Starting in macOS 10.15, loading executable CIFilter plugins is deprecated.

## Topics

### Loading Plug-ins

- [`loadNonExecutablePlugIns()`](ciplugin/loadnonexecutableplugins().md) — Scans directories for plugins.
- [`loadNonExecutablePlugIn(_:)`](ciplugin/loadnonexecutableplugin(__)~e6c63c.md) — Loads a non-executable plug-in specified by its URL.

### Deprecated

- [`loadAllPlugIns()`](ciplugin/loadallplugins().md) — Scans directories for files that have the `.plugin` extension and then loads the image units. *(deprecated)*
- [`load(_:allowExecutableCode:)`](ciplugin/load(__allowexecutablecode_)~132db1.md) — Loads filters from an image unit that have the appropriate executable status. *(deprecated)*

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

### Image Units

- [`CIFilterGenerator`](cifiltergenerator.md) — An object that creates and configures chains of individual image filters.
- [`CIPlugInRegistration`](cipluginregistration.md) — The interface for loading Core Image image units.
- [`CIFilterConstructor`](cifilterconstructor.md) — A general interface for objects that produce filters.
