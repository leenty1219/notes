---
title: "CAEDRMetadata"
path: /documentation/quartzcore/caedrmetadata
url: https://developer.apple.com/documentation/quartzcore/caedrmetadata
kind: class
module: Core Animation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.15+, visionOS 1.0+"
---

# CAEDRMetadata

*Class*

Metadata describing how extended dynamic range (EDR) values should be tone mapped.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.15+, visionOS 1.0+

```swift
class CAEDRMetadata
```

## Overview

If you need specific tone-mapping behavior, set the [`edrMetadata`](cametallayer/edrmetadata.md) property of a [`CAMetalLayer`](cametallayer.md) to point to an instance of this class.

## Topics

### Retrieving Hybrid-Log Gamma Metadata

- [`hlg`](caedrmetadata/hlg.md) — Extended dynamic range (EDR) metadata for the Hybrid Log-Gamma (HLG) transfer function.

### Retrieving HDR10 Metadata

- [`hdr10(displayInfo:contentInfo:opticalOutputScale:)`](caedrmetadata/hdr10(displayinfo_contentinfo_opticaloutputscale_)~77644e.md) — Creates EDR metadata for HDR10 content based on mastering display color information and content light levels.
- [`hdr10(minLuminance:maxLuminance:opticalOutputScale:)`](caedrmetadata/hdr10(minluminance_maxluminance_opticaloutputscale_)~db6a5d.md) — Creates EDR metadata for HDR10 content based on the luminance characteristics of a mastering display.

### Type Properties

- [`isAvailable`](caedrmetadata/isavailable.md)

### Type Methods

- [`hlg(ambientViewingEnvironment:)`](caedrmetadata/hlg(ambientviewingenvironment_)~34c5c6.md)

### Initializers

- [`init(coder:)`](caedrmetadata/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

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

### Metal and OpenGL

- [`CAMetalLayer`](cametallayer.md) — A Core Animation layer that Metal can render into, typically displayed onscreen.
- [`CAMetalDrawable`](cametaldrawable.md) — A Metal drawable associated with a Core Animation layer.
- [`CAEAGLLayer`](caeagllayer.md) — A layer that supports drawing OpenGL content in iOS and tvOS applications. *(deprecated)*
- [`CAOpenGLLayer`](caopengllayer.md) — A layer that provides a layer suitable for rendering OpenGL content. *(deprecated)*
- [`CARenderer`](carenderer.md) — A layer that allows an application to render a layer tree into a Core OpenGL context.
