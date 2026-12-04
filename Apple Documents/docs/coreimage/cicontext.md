---
title: "CIContext"
path: /documentation/coreimage/cicontext
url: https://developer.apple.com/documentation/coreimage/cicontext
kind: class
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# CIContext

*Class*

The Core Image context class provides an evaluation context for Core Image processing with Metal, OpenGL, or OpenCL.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
class CIContext
```

## Mentioned in

- [Processing an Image Using Built-in Filters](processing-an-image-using-built-in-filters.md)

## Overview

You use a `CIContext` instance to render a [`CIImage`](ciimage.md) instance which represents a graph of image processing operations which are built using other Core Image classes, such as [`CIFilter`](cifilter-swift.class.md), [`CIKernel`](cikernel.md), [`CIColor`](cicolor.md) and [`CIImage`](ciimage.md). You can also use a `CIContext` with the [`CIDetector`](cidetector.md) class to analyze images — for example, to detect faces or barcodes.

Contexts support automatic color management by performing all processing operations in a working color space. This means that unless told otherwise:

- All input images are color matched from the input’s color space to the working space.
- All renders are color matched from the working space to the destination space. (For more information on `CGColorSpace` see [`CGColorSpace`](../coregraphics/cgcolorspace.md))

`CIContext` and [`CIImage`](ciimage.md) instances are immutable, so multiple threads can use the same [`CIContext`](cicontext.md) instance to render [`CIImage`](ciimage.md) instances. However, [`CIFilter`](cifilter-swift.class.md) instances are mutable and thus cannot be shared safely among threads. Each thread must take case not to access or modify a [`CIFilter`](cifilter-swift.class.md) instance while it is being used by another thread.

The `CIContext` manages various internal state such as `MTLCommandQueue` and caches for compiled kernels and intermediate buffers.  For this reason it is not recommended to create many `CIContext` instances.  As a rule, it recommended that you create one `CIContext` instance for each view that renders [`CIImage`](ciimage.md) or each background task.

## Topics

### Creating a Context Without Specifying a Destination

- [`init()`](cicontext/init().md) — Initializes a context without a specific rendering destination, using default options.

### Creating a Context for CPU-Based Rendering

- [`init(cgContext:options:)`](cicontext/init(cgcontext_options_)-6p78w~ef66b8.md) — Creates a Core Image context from a Quartz context, using the specified options.

### Creating a Context for GPU-Based Rendering

- [`init(mtlDevice:)`](cicontext/init(mtldevice_)-swey~0c4f96.md) — Creates a Core Image context using the specified Metal device.
- [`init(mtlDevice:options:)`](cicontext/init(mtldevice_options_)-26usb~dd438a.md) — Creates a Core Image context using the specified Metal device and options.
- [`init(mtlCommandQueue:)`](cicontext/init(mtlcommandqueue_)-7dtqk~7e6746.md)
- [`init(mtlCommandQueue:options:)`](cicontext/init(mtlcommandqueue_options_)-6i3me~7ff77f.md)

### Rendering Images

- [`createCGImage(_:from:)`](cicontext/createcgimage(__from_)~39c198.md) — Creates a Core Graphics image from a region of a Core Image image instance.
- [`createCGImage(_:from:format:colorSpace:)`](cicontext/createcgimage(__from_format_colorspace_)~c7699e.md) — Creates a Core Graphics image from a region of a Core Image image instance with an option for controlling the pixel format and color space of the `CGImage`.
- [`createCGImage(_:from:format:colorSpace:deferred:)`](cicontext/createcgimage(__from_format_colorspace_deferred_)~b55f38.md) — Creates a Core Graphics image from a region of a Core Image image instance with an option for controlling when the image is rendered.
- [`render(_:toBitmap:rowBytes:bounds:format:colorSpace:)`](cicontext/render(__tobitmap_rowbytes_bounds_format_colorspace_)~101421.md) — Renders to the given bitmap.
- [`render(_:to:)`](cicontext/render(__to_)~d42def.md) — Renders an image into a pixel buffer.
- [`render(_:to:bounds:colorSpace:)`](cicontext/render(__to_bounds_colorspace_)-2k8l2~d3c221.md) — Renders a region of an image into a pixel buffer.
- [`render(_:to:bounds:colorSpace:)`](cicontext/render(__to_bounds_colorspace_)-54b9l~099fa5.md) — Renders a region of an image into an IOSurface object.
- [`render(_:to:commandBuffer:bounds:colorSpace:)`](cicontext/render(__to_commandbuffer_bounds_colorspace_)~e9428a.md) — Renders a region of an image to a Metal texture.

### Drawing Images

- [`draw(_:in:from:)`](cicontext/draw(__in_from_)~e1e2d9.md) — Renders a region of an image to a rectangle in the context destination.

### Determining the Allowed Extents for Images Used by a Context

- [`inputImageMaximumSize()`](cicontext/inputimagemaximumsize().md) — Returns the maximum size allowed for any image rendered into the context.
- [`outputImageMaximumSize()`](cicontext/outputimagemaximumsize().md) — Returns the maximum size allowed for any image created by the context.

### Managing Resources

- [`clearCaches()`](cicontext/clearcaches().md) — Frees any cached data, such as temporary images, associated with the context and runs the garbage collector.
- [`reclaimResources()`](cicontext/reclaimresources().md) — Runs the garbage collector to reclaim any resources that the context no longer requires.
- [`offlineGPUCount()`](cicontext/offlinegpucount().md) — Returns the number of GPUs not currently driving a display.
- [`workingColorSpace`](cicontext/workingcolorspace.md) — The working color space of the Core Image context.
- [`workingFormat`](cicontext/workingformat.md) — The working pixel format of the Core Image context.

### Rendering Images for Data or File Export

- [`tiffRepresentation(of:format:colorSpace:options:)`](cicontext/tiffrepresentation(of_format_colorspace_options_)~122722.md) — Renders the image and exports the resulting image data in TIFF format.
- [`jpegRepresentation(of:colorSpace:options:)`](cicontext/jpegrepresentation(of_colorspace_options_)~ef13e4.md) — Renders the image and exports the resulting image data in JPEG format.
- [`pngRepresentation(of:format:colorSpace:options:)`](cicontext/pngrepresentation(of_format_colorspace_options_)~ce96c3.md) — Renders the image and exports the resulting image data in PNG format.
- [`heifRepresentation(of:format:colorSpace:options:)`](cicontext/heifrepresentation(of_format_colorspace_options_)~152823.md) — Renders the image and exports the resulting image data in HEIF format.
- [`heif10Representation(of:colorSpace:options:)`](cicontext/heif10representation(of_colorspace_options_)~fc6b27.md) — Renders the image and exports the resulting image data in HEIF10 format.
- [`openEXRRepresentation(of:options:)`](cicontext/openexrrepresentation(of_options_)~633e00.md) — Renders the image and exports the resulting image data in open EXR format.
- [`writeTIFFRepresentation(of:to:format:colorSpace:options:)`](cicontext/writetiffrepresentation(of_to_format_colorspace_options_)~6e45f9.md) — Renders the image and exports the resulting image data as a file in TIFF format.
- [`writeJPEGRepresentation(of:to:colorSpace:options:)`](cicontext/writejpegrepresentation(of_to_colorspace_options_)~085795.md) — Renders the image and exports the resulting image data as a file in JPEG format.
- [`writePNGRepresentation(of:to:format:colorSpace:options:)`](cicontext/writepngrepresentation(of_to_format_colorspace_options_)~0ce644.md) — Renders the image and exports the resulting image data as a file in PNG format.
- [`writeHEIFRepresentation(of:to:format:colorSpace:options:)`](cicontext/writeheifrepresentation(of_to_format_colorspace_options_)~87be97.md) — Renders the image and exports the resulting image data as a file in HEIF format.
- [`writeHEIF10Representation(of:to:colorSpace:options:)`](cicontext/writeheif10representation(of_to_colorspace_options_)~99cffd.md) — Renders the image and exports the resulting image data as a file in HEIF10 format.
- [`writeOpenEXRRepresentation(of:to:options:)`](cicontext/writeopenexrrepresentation(of_to_options_)~1eecc1.md) — Renders the image and exports the resulting image data as a file in open EXR format.
- [`CIImageRepresentationOption`](ciimagerepresentationoption.md)

### Creating Depth Blur Filters

- [`depthBlurEffectFilter(for:disparityImage:portraitEffectsMatte:hairSemanticSegmentation:glassesMatte:gainMap:orientation:options:)`](cicontext/depthblureffectfilter(for_disparityimage_portraiteffectsmatte_hairsemanticsegmentation_glassesmatte_gainmap_orientation_~58701d.md) — Create a [`CIFilter`](cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect created with the supplied auxiliary images.
- [`depthBlurEffectFilter(for:disparityImage:portraitEffectsMatte:hairSemanticSegmentation:orientation:options:)`](cicontext/depthblureffectfilter(for_disparityimage_portraiteffectsmatte_hairsemanticsegmentation_orientation_options_)~5ad847.md) — Create a [`CIFilter`](cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect created with the supplied auxiliary images.
- [`depthBlurEffectFilter(for:disparityImage:portraitEffectsMatte:orientation:options:)`](cicontext/depthblureffectfilter(for_disparityimage_portraiteffectsmatte_orientation_options_)~27a314.md) — Create a [`CIFilter`](cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect created with the supplied auxiliary images.
- [`depthBlurEffectFilter(forImageData:options:)`](cicontext/depthblureffectfilter(forimagedata_options_)~0a3d57.md) — Create a [`CIFilter`](cifilter-swift.class.md) instance for the supplied image data that can be used to apply a depth blur effect.
- [`depthBlurEffectFilter(forImageURL:options:)`](cicontext/depthblureffectfilter(forimageurl_options_)~318ff5.md) — Create a [`CIFilter`](cifilter-swift.class.md) instance for the supplied image URL that can be used to apply a depth blur effect.

### Constants

- [`CIContextOption`](cicontextoption.md) — An enum string type that your code can use to select different options when creating a Core Image context.

### Customizing Render Destination

- [`prepareRender(_:from:to:at:)`](cicontext/preparerender(__from_to_at_)~166788.md) — An optional call to warm up a [`CIContext`](cicontext.md) so that subsequent calls to render with the same arguments run more efficiently.
- [`startTask(toClear:)`](cicontext/starttask(toclear_)~a67f7b.md) — Fills the entire destination with black or clear depending on its [`alphaMode`](cirenderdestination/alphamode.md).
- [`startTask(toRender:from:to:at:)`](cicontext/starttask(torender_from_to_at_)~2d92bc.md) — Renders a portion of an image to a point in the destination.
- [`startTask(toRender:to:)`](cicontext/starttask(torender_to_)~758001.md) — Renders an image to a destination so that point (0, 0) of the image maps to point (0, 0) of the destination.

### Deprecated

- [`init(cglContext:pixelFormat:colorSpace:options:)`](cicontext/init(cglcontext_pixelformat_colorspace_options_)-6rp6d~b97ac6.md) — Creates a Core Image context from a CGL context, using the specified options, color space, and pixel format object. *(deprecated)*
- [`init(eaglContext:)`](cicontext/init(eaglcontext_)-8ajef~af0875.md) — Creates a Core Image context from an EAGL context. *(deprecated)*
- [`init(eaglContext:options:)`](cicontext/init(eaglcontext_options_)-6uyqj~a8d920.md) — Creates a Core Image context from an EAGL context using the specified options. *(deprecated)*
- [`init(forOfflineGPUAtIndex:)`](cicontext/init(forofflinegpuatindex_)~871020.md) — Creates an OpenGL-based Core Image context using a GPU that is not currently driving a display. *(deprecated)*
- [`init(forOfflineGPUAtIndex:colorSpace:options:sharedContext:)`](cicontext/init(forofflinegpuatindex_colorspace_options_sharedcontext_)~51bb2c.md) — Creates an OpenGL-based Core Image context using a GPU that is not currently driving a display, with the specified options. *(deprecated)*
- [`createCGLayer(with:info:)`](cicontext/createcglayer(with_info_)~06d8b1.md) — Creates a CGLayer object from the provided parameters. *(deprecated)*
- [`draw(_:at:from:)`](cicontext/draw(__at_from_)~e5d15d.md) — Renders a region of an image to a point in the context destination. *(deprecated)*

### Initializers

- [`init(CGContext:options:)`](cicontext/init(cgcontext_options_)-1yzwi~4afcc8.md)
- [`init(CGLContext:pixelFormat:colorSpace:options:)`](cicontext/init(cglcontext_pixelformat_colorspace_options_)-3t25h~b496a5.md) *(deprecated)*
- [`init(EAGLContext:)`](cicontext/init(eaglcontext_)-293h1~ebfe4a.md) *(deprecated)*
- [`init(EAGLContext:options:)`](cicontext/init(eaglcontext_options_)-2853a~d1c60d.md) *(deprecated)*
- [`init(MTLCommandQueue:)`](cicontext/init(mtlcommandqueue_)-2pgxu~079c86.md)
- [`init(MTLCommandQueue:options:)`](cicontext/init(mtlcommandqueue_options_)-q929~76ba8a.md)
- [`init(MTLDevice:)`](cicontext/init(mtldevice_)-8ksdj~e765e0.md)
- [`init(MTLDevice:options:)`](cicontext/init(mtldevice_options_)-15xqo~54a977.md)
- [`init(forOfflineGPUAt:)`](cicontext/init(forofflinegpuat_)~c86b52.md) *(deprecated)*
- [`init(forOfflineGPUAt:colorSpace:options:sharedContext:)`](cicontext/init(forofflinegpuat_colorspace_options_sharedcontext_)~8ac7e8.md) *(deprecated)*
- [`init(options:)`](cicontext/init(options_)~c06e43.md) — Initializes a context without a specific rendering destination, using the specified options.

### Instance Methods

- [`calculateHDRStats(for:)`](cicontext/calculatehdrstats(for_)-3ia7r~ef8e2f.md) — Given a Core Graphics image, use the receiving Core Image context to calculate its HDR statistics (content headroom and content average light level) and then return a new Core Graphics image that has the calculated values.
- [`calculateHDRStats(for:)`](cicontext/calculatehdrstats(for_)-6lwmz~bc4d70.md) — Given an IOSurface, use the receiving Core Image context to calculate its HDR statistics (content headroom and content average light level) and then update the surface’s attachments to store the values.
- [`calculateHDRStats(for:)`](cicontext/calculatehdrstats(for_)-7bcki~356da6.md) — Given a CVPixelBuffer, use the receiving Core Image context to calculate its HDR statistics (content headroom and content average light level) and then update the buffer’s attachments to store the values.
- [`calculateHDRStats(for:)`](cicontext/calculatehdrstats(for_)-l1rj~d8bbb4.md) — Given a Core Image image, use the receiving Core Image context to calculate its HDR statistics (content headroom and content average light level) and then return a new Core Image image that has the calculated values.
- [`createCGImage(_:from:format:colorSpace:deferred:calculateHDRStats:)`](cicontext/createcgimage(__from_format_colorspace_deferred_calculatehdrstats_)~14ddaf.md) — Creates a Core Graphics image from a region of a Core Image image instance with an option for calculating HDR statistics.
- [`estimateRender(_:from:to:at:)`](cicontext/estimaterender(__from_to_at_)~25c94d.md) — Returns a task with estimated resource statistics for a render, without executing the render.

### Default Implementations

- [CIContext Implementations](cicontext/cicontext-implementations.md)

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Essentials

- [Processing an Image Using Built-in Filters](processing-an-image-using-built-in-filters.md) — Apply effects such as sepia tint, highlight strengthening, and scaling to images.
- [`CIImage`](ciimage.md) — A representation of an image to be processed or produced by Core Image filters.
