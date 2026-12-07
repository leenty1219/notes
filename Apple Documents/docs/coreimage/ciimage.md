---
title: "CIImage"
path: /documentation/coreimage/ciimage
url: https://developer.apple.com/documentation/coreimage/ciimage
kind: class
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# CIImage

*Class*

A representation of an image to be processed or produced by Core Image filters.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
class CIImage
```

## Mentioned in

- [Processing an Image Using Built-in Filters](processing-an-image-using-built-in-filters.md)
- [Selectively Focusing on an Image](selectively-focusing-on-an-image.md)
- [Customizing Image Transitions](customizing-image-transitions.md)

## Overview

You use `CIImage` objects in conjunction with other Core Image classes—such as [`CIFilter`](cifilter-swift.class.md), [`CIContext`](cicontext.md), [`CIVector`](civector.md), and [`CIColor`](cicolor.md)—to take advantage of the built-in Core Image filters when processing images. You can create `CIImage` objects with data supplied from a variety of sources, including Quartz 2D images, Core Video image buffers ([`CVImageBuffer`](../corevideo/cvimagebuffer.md)), URL-based objects, and `NSData` objects.

Although a `CIImage` object has image data associated with it, it is not an image. You can think of a `CIImage` object as an image “recipe.” A `CIImage` object has all the information necessary to produce an image, but Core Image doesn’t actually render an image until it is told to do so. This lazy evaluation allows Core Image to operate as efficiently as possible. To show a `CIImage` object as an on-screen image, you can display it as a [`UIImage`](../uikit/uiimage.md) in [`UIImageView`](../uikit/uiimageview.md):

**Swift**

```swift
guard let imageURL = Bundle.main.url(forResource: "YourJPEGName", withExtension: "JPG") else {
    print("Could not find image")
    return
}
guard let let ciImage = CIImage(contentsOf: imageURL) else {
    print("Could not create CIImage")
    return
}
let uiImage = UIImage(ciImage: ciImage)
let imageView = UIImageView(image: uiImage)    
self.view.addSubview(imageView)
```

**Objective-C**

```objc
NSURL* imageURL = [[NSBundle mainBundle] URLForResource:@"YourJPEGName" withExtension:@"JPG"];
CIImage* ciImage = [CIImage imageWithContentsOfURL:imageURL];
UIImage* uiImage = [UIImage imageWithCIImage:ciImage];
UIImageView* imageView = [[UIImageView alloc] initWithImage:uiImage];
[self.view addSubview:imageView];
```

`CIContext`  and `CIImage` objects are immutable, which means each can be shared safely among threads. Multiple threads can use the same GPU or CPU `CIContext` object to render `CIImage` objects.  However, this is not the case for `CIFilter` objects, which are mutable. A `CIFilter` object cannot be shared safely among threads.  If you app is multithreaded, each thread must create its own `CIFilter` objects. Otherwise, your app could behave unexpectedly.

Core Image also provides auto-adjustment methods. These methods analyze an image for common deficiencies and return a set of filters to correct those deficiencies. The filters are preset with values for improving image quality by altering values for skin tones, saturation, contrast, and shadows and for removing red-eye or other artifacts caused by flash. (See Getting Autoadjustment Filters.)

For a discussion of all the methods you can use to create `CIImage` objects on iOS and macOS, see [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185).

## Topics

### Creating an Image

- [`empty()`](ciimage/empty().md) — Creates and returns an empty image object.
- [`init(image:)`](ciimage/init(image_)~628fef.md) — Initializes an image object with the specified UIKit image object.
- [`init(image:options:)`](ciimage/init(image_options_)~55c506.md) — Initializes an image object with the specified UIKit image object, using the specified options.
- [`init(contentsOf:)`](ciimage/init(contentsof_)~d53f41.md) — Initializes an image object by reading an image from a URL.
- [`init(contentsOf:options:)`](ciimage/init(contentsof_options_)~d45eaa.md) — Initializes an image object by reading an image from a URL, using the specified options.
- [`init(cgImage:)`](ciimage/init(cgimage_)-2kvvb~2fb332.md) — Initializes an image object with a Quartz 2D image.
- [`init(cgImage:options:)`](ciimage/init(cgimage_options_)-8663h~c6e47a.md) — Initializes an image object with a Quartz 2D image, using the specified options.
- [`init(cgImageSource:index:options:)`](ciimage/init(cgimagesource_index_options_)-e2bz~9f046c.md)
- [`init(data:)`](ciimage/init(data_)~bd64cf.md) — Initializes an image object with the supplied image data.
- [`init(data:options:)`](ciimage/init(data_options_)~d4c873.md) — Initializes an image object with the supplied image data, using the specified options.
- [`init(bitmapData:bytesPerRow:size:format:colorSpace:)`](ciimage/init(bitmapdata_bytesperrow_size_format_colorspace_)~ccc9db.md) — Initializes an image object with bitmap data.
- [`init(bitmapImageRep:)`](ciimage/init(bitmapimagerep_)~a1d888.md) — Initializes an image object with the specified bitmap image representation.
- [`init(imageProvider:size:_:format:colorSpace:options:)`](ciimage/init(imageprovider_size___format_colorspace_options_)~855b21.md) — Initializes an image object based on pixels from an image provider object.
- [`init(depthData:)`](ciimage/init(depthdata_)~161e72.md)
- [`init(depthData:options:)`](ciimage/init(depthdata_options_)~003736.md)
- [`init(portaitEffectsMatte:)`](ciimage/init(portaiteffectsmatte_)~0a0ebe.md)
- [`init(portaitEffectsMatte:options:)`](ciimage/init(portaiteffectsmatte_options_)~7a1306.md)
- [`init(semanticSegmentationMatte:)`](ciimage/init(semanticsegmentationmatte_)~a355f0.md)
- [`init(semanticSegmentationMatte:options:)`](ciimage/init(semanticsegmentationmatte_options_)~7d7764.md)
- [`init(cvImageBuffer:)`](ciimage/init(cvimagebuffer_)-7wmzq~b0e433.md) — Initializes an image object from the contents of a Core Video image buffer.
- [`init(cvImageBuffer:options:)`](ciimage/init(cvimagebuffer_options_)-8upim~3f2b2b.md) — Initializes an image object from the contents of a Core Video image buffer, using the specified options.
- [`init(cvPixelBuffer:)`](ciimage/init(cvpixelbuffer_)-3wng7~c52dc0.md) — Initializes an image object from the contents of a Core Video pixel buffer.
- [`init(cvPixelBuffer:options:)`](ciimage/init(cvpixelbuffer_options_)-9x2pz~ddddb4.md) — Initializes an image object from the contents of a Core Video pixel buffer using the specified options.
- [`init(mtlTexture:options:)`](ciimage/init(mtltexture_options_)-67uvj~ab7ddc.md) — Initializes an image object with data supplied by a Metal texture.
- [`init(ioSurface:)`](ciimage/init(iosurface_)-5e9yc~0a5ea9.md) — Initializes an image with the contents of an IOSurface.
- [`init(ioSurface:options:)`](ciimage/init(iosurface_options_)-48cta~5a38b4.md) — Initializes, using the specified options, an image with the contents of an IOSurface.

### Creating an Image by Modifying an Existing Image

- [`applyingFilter(_:parameters:)`](ciimage/applyingfilter(__parameters_)~9a6447.md) — Returns a new image created by applying a filter to the original image with the specified name and parameters.
- [`applyingFilter(_:)`](ciimage/applyingfilter(__)~1d432a.md) — Applies the filter to an image and returns the output.
- [`transformed(by:)`](ciimage/transformed(by_)~579fe2.md) — Returns a new image that represents the original image after applying an affine transform.
- [`transformed(by:highQualityDownsample:)`](ciimage/transformed(by_highqualitydownsample_)~7e750c.md)
- [`cropped(to:)`](ciimage/cropped(to_)~ea93f1.md) — Returns a new image with a cropped portion of the original image.
- [`oriented(forExifOrientation:)`](ciimage/oriented(forexiforientation_)~f78506.md) — Returns a new image created by transforming the original image to the specified EXIF orientation.
- [`clampedToExtent()`](ciimage/clampedtoextent().md) — Returns a new image created by making the pixel colors along its edges extend infinitely in all directions.
- [`clamped(to:)`](ciimage/clamped(to_)~7ee3ec.md) — Returns a new image created by cropping to a specified area, then making the pixel colors along the edges of the cropped image extend infinitely in all directions.
- [`composited(over:)`](ciimage/composited(over_)~2d13e5.md) — Returns a new image created by compositing the original image over the specified destination image.
- [`convertingWorkingSpaceToLab()`](ciimage/convertingworkingspacetolab().md)
- [`convertingLabToWorkingSpace()`](ciimage/convertinglabtoworkingspace().md)
- [`matchedToWorkingSpace(from:)`](ciimage/matchedtoworkingspace(from_)~985918.md) — Returns a new image created by color matching from the specified color space to the context’s working color space.
- [`matchedFromWorkingSpace(to:)`](ciimage/matchedfromworkingspace(to_)~983cdb.md) — Returns a new image created by color matching from the context’s working color space to the specified color space.
- [`premultiplyingAlpha()`](ciimage/premultiplyingalpha().md) — Returns a new image created by multiplying the image’s RGB values by its alpha values.
- [`unpremultiplyingAlpha()`](ciimage/unpremultiplyingalpha().md) — Returns a new image created by dividing the image’s RGB values by its alpha values.
- [`settingAlphaOne(in:)`](ciimage/settingalphaone(in_)~ce3b95.md) — Returns a new image created by setting all alpha values to 1.0 within the specified rectangle and to 0.0 outside of that area.
- [`applyingGaussianBlur(sigma:)`](ciimage/applyinggaussianblur(sigma_)~c9c6ad.md) — Create an image by applying a gaussian blur to the receiver.
- [`settingProperties(_:)`](ciimage/settingproperties(__)~4e5c80.md) — Return a new image by changing the receiver’s metadata properties.
- [`insertingIntermediate()`](ciimage/insertingintermediate().md) — Create an image that inserts a intermediate that is cacheable
- [`insertingIntermediate(cache:)`](ciimage/insertingintermediate(cache_)~53a750.md) — Create an image that inserts a intermediate that is cacheable.

### Creating Solid Colors

- [`init(color:)`](ciimage/init(color_)~2a42aa.md) — Initializes an image of infinite extent whose entire content is the specified color.
- [`black`](ciimage/black.md)
- [`blue`](ciimage/blue.md)
- [`clear`](ciimage/clear.md)
- [`cyan`](ciimage/cyan.md)
- [`gray`](ciimage/gray.md)
- [`green`](ciimage/green.md)
- [`magenta`](ciimage/magenta.md)
- [`red`](ciimage/red.md)
- [`white`](ciimage/white.md)
- [`yellow`](ciimage/yellow.md)

### Getting Image Information

- [`definition`](ciimage/definition.md) — Returns a filter shape object that represents the domain of definition of the image.
- [`extent`](ciimage/extent.md) — A rectangle that specifies the extent of the image.
- [`properties`](ciimage/properties.md) — Returns the metadata properties dictionary of the image.
- [`url`](ciimage/url.md) — The URL from which the image was loaded.
- [`colorSpace`](ciimage/colorspace.md) — The color space of the image.
- [`orientationTransform(forExifOrientation:)`](ciimage/orientationtransform(forexiforientation_)~508ca6.md) — Returns the transformation needed to reorient the image to the specified orientation.

### Drawing Images

- [`draw(at:from:operation:fraction:)`](ciimage/draw(at_from_operation_fraction_)~bec3ce.md) — Draws all or part of the image at the specified point in the current coordinate system.
- [`draw(in:from:operation:fraction:)`](ciimage/draw(in_from_operation_fraction_)~07d2d7.md) — Draws all or part of the image in the specified rectangle in the current coordinate system

### Getting Autoadjustment Filters

- [`autoAdjustmentFilters()`](ciimage/autoadjustmentfilters().md) — Returns all possible automatically selected and configured filters for adjusting the image.
- [`autoAdjustmentFilters(options:)`](ciimage/autoadjustmentfilters(options_)~5080ce.md) — Returns a subset of automatically selected and configured filters for adjusting the image.
- [Autoadjustment Keys](autoadjustment-keys.md) — Constants used as keys in the options dictionary for the [`autoAdjustmentFilters(options:)`](ciimage/autoadjustmentfilters(options_)~5080ce.md) method.

### Working with Filter Regions of Interest

- [`regionOfInterest(for:in:)`](ciimage/regionofinterest(for_in_)~30b55b.md) — Returns the region of interest for the filter chain that generates the image.

### Working with Orientation

- [`oriented(_:)`](ciimage/oriented(__)~7cca5c.md) — Transforms the original image by a given orientation.
- [`orientationTransform(for:)`](ciimage/orientationtransform(for_)~d1f08e.md) — The affine transform for changing the image to the given orientation.

### Sampling the Image

- [`samplingNearest()`](ciimage/samplingnearest().md) — Create an image by changing the receiver’s sample mode to nearest neighbor.
- [`samplingLinear()`](ciimage/samplinglinear().md) — Create an image by changing the receiver’s sample mode to bilinear interpolation.

### Accessing Original Image Content

- [`cgImage`](ciimage/cgimage.md) — The CoreGraphics image object this image was created from, if applicable.
- [`pixelBuffer`](ciimage/pixelbuffer.md) — The CoreVideo pixel buffer this image was created from, if applicable.
- [`depthData`](ciimage/depthdata.md) — Depth data associated with the image.
- [`portraitEffectsMatte`](ciimage/portraiteffectsmatte.md) — The portrait effects matte associated with the image.
- [`semanticSegmentationMatte`](ciimage/semanticsegmentationmatte.md)

### Image Dictionary Keys

- [`CIImageOption`](ciimageoption.md)

### AutoAdjustment Keys

- [`CIImageAutoAdjustmentOption`](ciimageautoadjustmentoption.md)

### Deprecated

- [`init(cgLayer:)`](ciimage/init(cglayer_)-2lgo6~58d0b5.md) — Initializes an image object  from the contents supplied by a CGLayer object. *(deprecated)*
- [`init(cgLayer:options:)`](ciimage/init(cglayer_options_)-3p3l3~2bef5e.md) — Initializes an image object  from the contents supplied by a CGLayer object, using the  specified options. *(deprecated)*
- [`init(texture:size:flipped:colorSpace:)`](ciimage/init(texture_size_flipped_colorspace_)~fb3223.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(texture:size:flipped:options:)`](ciimage/init(texture_size_flipped_options_)~862132.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(ioSurface:plane:format:options:)`](ciimage/init(iosurface_plane_format_options_)-93isn~ffa555.md) — Initializes, using the specified format and options, an image with the contents of a specific data plane in an IOSurface. *(deprecated)*
- [`textureTarget`](ciimageoption/texturetarget.md) — The key for an OpenGL texture target. *(deprecated)*
- [`textureFormat`](ciimageoption/textureformat.md) — The key for an OpenGL texture format. *(deprecated)*

### Instance Properties

- [`contentHeadroom`](ciimage/contentheadroom.md) — Returns the content headroom of the image.
- [`isOpaque`](ciimage/isopaque.md) — Returns YES if the image is known to have and alpha value of `1.0` over the entire image extent.
- [`metalTexture`](ciimage/metaltexture.md)
- [`contentAverageLightLevel`](ciimage/contentaveragelightlevel.md) — Returns the content average light level of the image.

### Instance Methods

- [`applyingGainMap(_:)`](ciimage/applyinggainmap(__)~4a9071.md) — Create an image that applies a gain map Core Image image to the received Core Image image.
- [`applyingGainMap(_:headroom:)`](ciimage/applyinggainmap(__headroom_)~0da236.md) — Create an image that applies a gain map Core Image image with a specified headroom to the received Core Image image.
- [`insertingTiledIntermediate()`](ciimage/insertingtiledintermediate().md) — Create an image that inserts a intermediate that is cached in tiles
- [`settingContentAverageLightLevel(_:)`](ciimage/settingcontentaveragelightlevel(__)~479200.md) — Create an image by changing the receiver’s contentAverageLightLevel property.
- [`settingContentHeadroom(_:)`](ciimage/settingcontentheadroom(__)~fdca3a.md) — Create an image by changing the receiver’s contentHeadroom property.

### Initializers

- [`init(CGImage:)`](ciimage/init(cgimage_)-5vlch~3c5c09.md)
- [`init(CGImage:)`](ciimage/init(cgimage_)-8cm8a~9ba6af.md)
- [`init(CGImage:options:)`](ciimage/init(cgimage_options_)-1ksqh~a02525.md)
- [`init(CGImage:options:)`](ciimage/init(cgimage_options_)-28wtj~df59ad.md)
- [`init(CGImageSource:index:options:)`](ciimage/init(cgimagesource_index_options_)-2dium~320472.md)
- [`init(CGImageSource:index:options:)`](ciimage/init(cgimagesource_index_options_)-4b3fz~bf7209.md)
- [`init(CGLayer:)`](ciimage/init(cglayer_)-3wseb~997d82.md) *(deprecated)*
- [`init(CGLayer:)`](ciimage/init(cglayer_)-8o853~ff36ce.md) *(deprecated)*
- [`init(CGLayer:options:)`](ciimage/init(cglayer_options_)-34jjk~7bec0d.md) *(deprecated)*
- [`init(CGLayer:options:)`](ciimage/init(cglayer_options_)-8su8t~3dcc1a.md) *(deprecated)*
- [`init(CVImageBuffer:)`](ciimage/init(cvimagebuffer_)-6k44w~e62c69.md)
- [`init(CVImageBuffer:)`](ciimage/init(cvimagebuffer_)-9fq4l~74c85f.md)
- [`init(CVImageBuffer:options:)`](ciimage/init(cvimagebuffer_options_)-79c2d~74c9e1.md)
- [`init(CVImageBuffer:options:)`](ciimage/init(cvimagebuffer_options_)-7g0yo~409a25.md)
- [`init(CVPixelBuffer:)`](ciimage/init(cvpixelbuffer_)-1z0mw~96496f.md)
- [`init(CVPixelBuffer:)`](ciimage/init(cvpixelbuffer_)-5p2mz~b6ae9a.md)
- [`init(CVPixelBuffer:options:)`](ciimage/init(cvpixelbuffer_options_)-6rkzb~483987.md)
- [`init(CVPixelBuffer:options:)`](ciimage/init(cvpixelbuffer_options_)-8i44g~6126b7.md)
- [`init(IOSurface:)`](ciimage/init(iosurface_)-72me3~58acf2.md)
- [`init(IOSurface:)`](ciimage/init(iosurface_)-7dwj8~3fd6dd.md)
- [`init(IOSurface:options:)`](ciimage/init(iosurface_options_)-4dwl5~363340.md)
- [`init(IOSurface:options:)`](ciimage/init(iosurface_options_)-7qdsg~db13fe.md)
- [`init(IOSurface:plane:format:options:)`](ciimage/init(iosurface_plane_format_options_)-7k35r~1db988.md) *(deprecated)*
- [`init(MTLTexture:options:)`](ciimage/init(mtltexture_options_)-510vm~929f53.md)
- [`init(MTLTexture:options:)`](ciimage/init(mtltexture_options_)-5ou1j~879a0a.md)
- [`init(coder:)`](ciimage/init(coder_)~4dd5ba.md)
- [`init(contentsOfURL:)`](ciimage/init(contentsofurl_)-1e9r3~3f75ab.md)
- [`init(contentsOfURL:)`](ciimage/init(contentsofurl_)-9vlbb~7f37b9.md)
- [`init(contentsOfURL:options:)`](ciimage/init(contentsofurl_options_)-7g3lx~9d9f58.md)
- [`init(contentsOfURL:options:)`](ciimage/init(contentsofurl_options_)-93guu~1b3f79.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`AttachableAsImage`](../testing/attachableasimage.md) — A protocol describing images that can be converted to instances of [Attachment](https://developer.apple.com/documentation/testing/attachment).
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Essentials

- [Processing an Image Using Built-in Filters](processing-an-image-using-built-in-filters.md) — Apply effects such as sepia tint, highlight strengthening, and scaling to images.
- [`CIContext`](cicontext.md) — The Core Image context class provides an evaluation context for Core Image processing with Metal, OpenGL, or OpenCL.
