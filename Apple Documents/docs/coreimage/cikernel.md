---
title: "CIKernel"
path: /documentation/coreimage/cikernel
url: https://developer.apple.com/documentation/coreimage/cikernel
kind: class
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# CIKernel

*Class*

A GPU-based image-processing routine used to create custom Core Image filters.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
class CIKernel
```

## Mentioned in

- [Writing Custom Kernels](writing-custom-kernels.md)

## Overview

> **Note**
>
>  If your custom filter uses both color and geometry information, but does not require processing both at the same time, you can improve performance by separating your image processing code: use a [`CIColorKernel`](cicolorkernel.md) object for the color processing step and a [`CIWarpKernel`](ciwarpkernel.md) object for the geometry processing step.

The kernel language routine for a general-purpose filter kernel has the following characteristics:

- Its return type is `vec4` (Core Image Kernel Language) or `float4` (Metal Shading Language); that is, it returns a pixel color for the output image.
- It may use zero or more input images. Each input image is represented by a parameter of type `sampler`.

A kernel routine typically produces its output by calculating source image coordinates (using the `destCoord` and `samplerTransform` functions or the `samplerTransform` function), samples from the source images (using the `sample` function), and computes a final pixel color (output using the `return` keyword). For example, the Metal Shading Language source below implements a filter that passes through its input image unchanged.

```c
#include <CoreImage/CoreImage.h>
 
extern "C" {
    namespace coreimage {
        float4 do_nothing(sampler src) {
            return src.sample(src.coord());
        }
    }
}
```

The equivalent code in Core Image Kernel Language is:

```c
kernel vec4 do_nothing(sampler image) {
    vec2 dc = destCoord();
    return sample(image, samplerTransform(image, dc));
}
```

The Core Image Kernel Language is a dialect of the OpenGL Shading Language. See [Core Image Kernel Language Reference](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CIKernelLangRef/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004397) and [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185) for more details.

## Topics

### Creating a Kernel Using Metal Shading Language

- [`init(functionName:fromMetalLibraryData:)`](cikernel/init(functionname_frommetallibrarydata_)~2a7bfb.md) — Creates a single kernel object using a Metal Shading Language (MSL) kernel function.
- [`init(functionName:fromMetalLibraryData:outputPixelFormat:)`](cikernel/init(functionname_frommetallibrarydata_outputpixelformat_)~c9064f.md) — Creates a single kernel object using a Metal Shading Language kernel function with optional pixel format.
- [`kernelNames(fromMetalLibraryData:)`](cikernel/kernelnames(frommetallibrarydata_)~05bc8c.md) — Return an array of strings containing the names of all of the kernels contained in the Metal library.
- [`kernels(withMetalString:)`](cikernel/kernels(withmetalstring_)~3274e4.md) — Load kernels from a Metal language string.

### Getting a Kernel Name

- [`name`](cikernel/name.md) — The name of the kernel routine.

### Identifying the Region of Interest for the Kernel

- [`setROISelector(_:)`](cikernel/setroiselector(__)~a4e456.md) — Sets the selector Core Image uses to query the region of interest for image processing with the kernel.

### Applying a Kernel to Filter an Image

- [`apply(extent:roiCallback:arguments:)`](cikernel/apply(extent_roicallback_arguments_)~32f359.md) — Creates a new image using the kernel and specified arguments.
- [`CIKernelROICallback`](cikernelroicallback.md) — The signature for a block that computes the region of interest (ROI) for a given area of destination image pixels. Core Image calls this block when applying the kernel. You specify this block when using the [`apply(extent:roiCallback:arg...

### Deprecated

- [`init(source:)`](cikernel/init(source_)~329c93.md) — Creates a single kernel object. *(deprecated)*
- [`makeKernels(source:)`](cikernel/makekernels(source_)~f62bc0.md) — Creates and returns and array of  `CIKernel` objects. *(deprecated)*

### Initializers

- [`init(string:)`](cikernel/init(string_)~61b880.md) *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CIColorKernel`](cicolorkernel.md) — A GPU-based image-processing routine that processes only the color information in images, used to create custom Core Image filters.
- [`CIWarpKernel`](ciwarpkernel.md) — A GPU-based image-processing routine that processes only the geometry information in an image, used to create custom Core Image filters.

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
- [`CIColorKernel`](cicolorkernel.md) — A GPU-based image-processing routine that processes only the color information in images, used to create custom Core Image filters.
- [`CIWarpKernel`](ciwarpkernel.md) — A GPU-based image-processing routine that processes only the geometry information in an image, used to create custom Core Image filters.
- [`CIBlendKernel`](ciblendkernel.md) — A GPU-based image-processing routine that is optimized for blending two images.
- [`CISampler`](cisampler.md) — An object that retrieves pixel samples for processing by a filter kernel.
- [`CIFilterShape`](cifiltershape.md) — A description of the bounding shape of a filter and the domain of definition for a filter operation.
- [`CIFormat`](ciformat.md) — Pixel data formats for image input, output, and processing.
