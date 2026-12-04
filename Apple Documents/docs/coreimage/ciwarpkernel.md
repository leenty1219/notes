---
title: "CIWarpKernel"
path: /documentation/coreimage/ciwarpkernel
url: https://developer.apple.com/documentation/coreimage/ciwarpkernel
kind: class
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS, visionOS 1.0+"
---

# CIWarpKernel

*Class*

A GPU-based image-processing routine that processes only the geometry information in an image, used to create custom Core Image filters.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS, visionOS 1.0+

```swift
class CIWarpKernel
```

## Overview

The kernel language routine for a warp kernel has the following characteristics:

- It uses exactly one input image.
- Its return type is `vec2` (Core Image Kernel Language) or `float2` (Metal Shading Language), specifying a position in source image coordinates.

A warp kernel routine requires no input parameters (but can use additional custom parameters you declare). Typically, a warp kernel uses the destination coordinate function to look up the coordinates of the destination pixel currently being rendered, then computes a corresponding position in source image coordinates (output using the `return` keyword). Core Image then samples from the source image at the returned coordinates to produce a pixel color for the output image. For example, the Metal Shading Language source below implements a filter that passes through its input image unchanged.

```c
#include <CoreImage/CoreImage.h>
 
extern "C" {
    namespace coreimage {
        float2 do_nothing(destination dest) {
            return dest.coord();
        }
    }
}
```

The equivalent code in Core Image Kernel Language is:

```c
kernel vec2 do_nothing() {
    return destCoord();
}
```

The Core Image Kernel Language is a dialect of the OpenGL Shading Language. See [Core Image Kernel Language Reference](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CIKernelLangRef/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004397) and [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185) for more details.

## Topics

### Creating a Kernel

- [`init(source:)`](ciwarpkernel/init(source_)~329c93.md) — Creates a warp kernel object from the specified kernel source code. *(deprecated)*

### Applying a Kernel to Filter an Image

- [`apply(extent:roiCallback:image:arguments:)`](ciwarpkernel/apply(extent_roicallback_image_arguments_)~5f4a37.md) — Creates a new image using the kernel and the specified input image and arguments.

## Relationships

### Inherits From

- [`CIKernel`](cikernel.md) — A GPU-based image-processing routine used to create custom Core Image filters.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Custom Filters

- [Writing Custom Kernels](writing-custom-kernels.md) — Write your own custom kernels in either the Core Image Kernel Language or the Metal Shading Language.
- [`CIKernel`](cikernel.md) — A GPU-based image-processing routine used to create custom Core Image filters.
- [`CIColorKernel`](cicolorkernel.md) — A GPU-based image-processing routine that processes only the color information in images, used to create custom Core Image filters.
- [`CIBlendKernel`](ciblendkernel.md) — A GPU-based image-processing routine that is optimized for blending two images.
- [`CISampler`](cisampler.md) — An object that retrieves pixel samples for processing by a filter kernel.
- [`CIFilterShape`](cifiltershape.md) — A description of the bounding shape of a filter and the domain of definition for a filter operation.
- [`CIFormat`](ciformat.md) — Pixel data formats for image input, output, and processing.
