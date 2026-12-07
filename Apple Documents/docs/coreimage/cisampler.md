---
title: "CISampler"
path: /documentation/coreimage/cisampler
url: https://developer.apple.com/documentation/coreimage/cisampler
kind: class
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# CISampler

*Class*

An object that retrieves pixel samples for processing by a filter kernel.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
class CISampler
```

## Overview

The `CISampler` class retrieves samples of images for processing by a [`CIKernel`](cikernel.md) object. A `CISampler` object defines a coordinate transform, and modes for interpolation and wrapping. You use `CISampler` objects in conjunction with other Core Image classes, such as  [`CIFilter`](cifilter-swift.class.md), `CIKernel`, and [`CIFilterShape`](cifiltershape.md), to create custom filters.

## Topics

### Initializing a Sampler

- [`init(image:)`](cisampler/init(image_)~628fef.md) — Initializes a sampler with an image object.
- [`init(image:options:)`](cisampler/init(image_options_)~55c506.md) — Initializes the sampler with an image object using options specified in a dictionary.

### Getting Information About the Sampler Object

- [`definition`](cisampler/definition.md) — The domain of definition (DOD) of the sampler
- [`extent`](cisampler/extent.md) — The rectangle that specifies the extent of the sampler

### Constants

- [Sampler Option Keys](sampler-option-keys.md) — Keys for creating a sampler.
- [Sampler Option Values](sampler-option-values.md) — Values for sampler option keys.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Custom Filters

- [Writing Custom Kernels](writing-custom-kernels.md) — Write your own custom kernels in either the Core Image Kernel Language or the Metal Shading Language.
- [`CIKernel`](cikernel.md) — A GPU-based image-processing routine used to create custom Core Image filters.
- [`CIColorKernel`](cicolorkernel.md) — A GPU-based image-processing routine that processes only the color information in images, used to create custom Core Image filters.
- [`CIWarpKernel`](ciwarpkernel.md) — A GPU-based image-processing routine that processes only the geometry information in an image, used to create custom Core Image filters.
- [`CIBlendKernel`](ciblendkernel.md) — A GPU-based image-processing routine that is optimized for blending two images.
- [`CIFilterShape`](cifiltershape.md) — A description of the bounding shape of a filter and the domain of definition for a filter operation.
- [`CIFormat`](ciformat.md) — Pixel data formats for image input, output, and processing.
