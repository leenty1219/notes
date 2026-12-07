---
title: "CIColorKernel"
path: /documentation/coreimage/cicolorkernel
url: https://developer.apple.com/documentation/coreimage/cicolorkernel
kind: class
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS, visionOS 1.0+"
---

# CIColorKernel

*Class*

A GPU-based image-processing routine that processes only the color information in images, used to create custom Core Image filters.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS, visionOS 1.0+

```swift
class CIColorKernel
```

## Overview

The kernel language routine for a color kernel has the following characteristics:

- Its return type is `vec4` (Core Image Kernel Language) or `float4` (Metal Shading Language); that is, it returns a pixel color for the output image.
- It may use zero or more input images. Each input image is represented by a parameter of type `__sample` (Core Image Kernel Language) or `sample_t` (Metal Shading Language), which can be treated as a single pixel color of type `vec4` (Core Image Kernel Language) or `float4` (Metal Shading Language);.

A color kernel routine receives as input single-pixel colors (one sampled from each input image) and computes a final pixel color (output using the `return` keyword). For example, the Metal Shading Language source below implements a filter that passes through its input image unchanged.

```c
#include <CoreImage/CoreImage.h>
 
extern "C" {
    namespace coreimage {
        float4 do_nothing(sample_t s) {
            return s;
        }
    }
}
```

The equivalent code in Core Image Kernel Language is:

```c
kernel vec4 do_nothing(__sample s) {
    return s.rgba;
}
```

The Core Image Kernel Language is a dialect of the OpenGL Shading Language. See [Core Image Kernel Language Reference](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CIKernelLangRef/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004397) and [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185) for more details.

## Topics

### Creating a Kernel

- [`init(source:)`](cicolorkernel/init(source_)~329c93.md) — Creates a color kernel object from the specified kernel source code. *(deprecated)*

### Applying a Kernel to Filter an Image

- [`apply(extent:arguments:)`](cicolorkernel/apply(extent_arguments_)~a0848c.md) — Creates a new image using the kernel and specified arguments.

## Relationships

### Inherits From

- [`CIKernel`](cikernel.md) — A GPU-based image-processing routine used to create custom Core Image filters.

### Inherited By

- [`CIBlendKernel`](ciblendkernel.md) — A GPU-based image-processing routine that is optimized for blending two images.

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
- [`CIWarpKernel`](ciwarpkernel.md) — A GPU-based image-processing routine that processes only the geometry information in an image, used to create custom Core Image filters.
- [`CIBlendKernel`](ciblendkernel.md) — A GPU-based image-processing routine that is optimized for blending two images.
- [`CISampler`](cisampler.md) — An object that retrieves pixel samples for processing by a filter kernel.
- [`CIFilterShape`](cifiltershape.md) — A description of the bounding shape of a filter and the domain of definition for a filter operation.
- [`CIFormat`](ciformat.md) — Pixel data formats for image input, output, and processing.
