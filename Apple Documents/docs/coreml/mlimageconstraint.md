---
title: "MLImageConstraint"
path: /documentation/coreml/mlimageconstraint
url: https://developer.apple.com/documentation/coreml/mlimageconstraint
kind: class
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLImageConstraint

*Class*

The width, height, and pixel format constraints of an image feature.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class MLImageConstraint
```

## Overview

In CoreML, an *image* is a collection of pixels represented by [CVPixelBuffer](../corevideo/cvpixelbuffer-q2e.md) (Swift) or [`CVPixelBuffer`](../corevideo/cvpixelbuffer.md) (Objective-C). An *image feature* is a model input or output that accepts or produces, respectively, an image bundled in an [`MLFeatureValue`](mlfeaturevalue.md). `MLImageConstraint` defines the image feature’s limitations for the images within an `MLFeatureValue`.

If a model has an image feature for an input or output, the model author uses an *image feature description* by creating an [`MLFeatureDescription`](mlfeaturedescription.md). The feature description for an image input or output has:

- Its [`type`](mlfeaturedescription/type.md) property set to [`MLFeatureType.image`](mlfeaturetype/image.md)
- Its [`imageConstraint`](mlfeaturedescription/imageconstraint.md) property set to an [`MLImageConstraint`](mlimageconstraint.md) instance configured to the image feature’s size and format

Image features that support additional image sizes provide a range of sizes, or a list of discrete sizes, in their image constraint’s [`sizeConstraint`](mlimageconstraint/sizeconstraint.md) property.

## Topics

### Accessing the constraints

- [`pixelsWide`](mlimageconstraint/pixelswide.md) — The model’s default width for an image feature.
- [`pixelsHigh`](mlimageconstraint/pixelshigh.md) — The model’s default height for an image feature.
- [`pixelFormatType`](mlimageconstraint/pixelformattype.md) — The model’s pixel format for an image feature.

### Inspecting acceptable sizes

- [`sizeConstraint`](mlimageconstraint/sizeconstraint.md) — Additional sizes this image feature supports.
- [`MLImageSizeConstraint`](mlimagesizeconstraint.md) — A list or range of sizes that augment an image constraint’s default size.

### Initializers

- [`init(coder:)`](mlimageconstraint/init(coder_)~4dd5ba.md)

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
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Creating image feature values

- [`init(pixelBuffer:)`](mlfeaturevalue/init(pixelbuffer_)~baad67.md) — Creates a feature value that contains an image from a pixel buffer.
- [`init(CGImage:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(cgimage_pixelswide_pixelshigh_pixelformattype_options_)-2zg43~1e1c4a.md) — Creates a feature value that contains an image defined by a core graphics image and its size and pixel format.
- [`init(CGImage:orientation:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(cgimage_orientation_pixelswide_pixelshigh_pixelformattype_options_)-4nme0~cb7e97.md) — Creates a feature value that contains an image defined by a core graphics image and its orientation, size, and pixel format.
- [`init(CGImage:constraint:options:)`](mlfeaturevalue/init(cgimage_constraint_options_)-1j00l~b616fd.md) — Creates a feature value that contains an image defined by a core graphics image and a constraint.
- [`init(CGImage:orientation:constraint:options:)`](mlfeaturevalue/init(cgimage_orientation_constraint_options_)-87vk0~b992a3.md) — Creates a feature value that contains an image defined by a core graphics image, an orientation, and a constraint.
- [`init(imageAtURL:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(imageaturl_pixelswide_pixelshigh_pixelformattype_options_)~c10a7d.md) — Creates a feature value that contains an image defined by an image URL and the image’s size and pixel format.
- [`init(imageAtURL:orientation:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(imageaturl_orientation_pixelswide_pixelshigh_pixelformattype_options_)~70d478.md) — Creates a feature value that contains an image defined by an image URL and the image’s orientation, size, and pixel format.
- [`init(imageAtURL:constraint:options:)`](mlfeaturevalue/init(imageaturl_constraint_options_)~3924ed.md) — Creates a feature value that contains an image defined by an image URL and a constraint.
- [`init(imageAtURL:orientation:constraint:options:)`](mlfeaturevalue/init(imageaturl_orientation_constraint_options_)~078300.md) — Creates a feature value that contains an image defined by an image URL, an orientation, and a constraint.
- [`MLFeatureValue.ImageOption`](mlfeaturevalue/imageoption.md) — The initializer options you use to crop and scale an image when creating an image feature value.
