---
title: "AVSemanticSegmentationMatte"
path: /documentation/avfoundation/avsemanticsegmentationmatte
url: https://developer.apple.com/documentation/avfoundation/avsemanticsegmentationmatte
kind: class
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AVSemanticSegmentationMatte

*Class*

An object that wraps a matting image for a particular semantic segmentation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class AVSemanticSegmentationMatte
```

## Overview

The matting image stores its pixel data as [CVPixelBuffer](../corevideo/cvpixelbuffer-q2e.md) objects in [`kCVPixelFormatType_OneComponent8`](../corevideo/kcvpixelformattype_onecomponent8.md) format. The image file contains the semantic segmentation matte as an auxiliary image, accessible using the ImageIO framework’s [`CGImageSourceCopyAuxiliaryDataInfoAtIndex(_:_:_:)`](../imageio/cgimagesourcecopyauxiliarydatainfoatindex(______)~e29dff.md) function.

## Topics

### Creating a segmentation matte

- [`init(fromImageSourceAuxiliaryDataType:dictionaryRepresentation:)`](avsemanticsegmentationmatte/init(fromimagesourceauxiliarydatatype_dictionaryrepresentation_)~97cb30.md) — Returns a new semantic segmentation matte instance from auxiliary image information in an image file.
- [`replacingSemanticSegmentationMatte(with:)`](avsemanticsegmentationmatte/replacingsemanticsegmentationmatte(with_)~ed8bbc.md) — Returns a semantic segmentation matte instance that wraps the replacement pixel buffer.
- [`applyingExifOrientation(_:)`](avsemanticsegmentationmatte/applyingexiforientation(__)~e64369.md) — Returns a new semantic segmentation matte instance with the specified Exif orientation applied.
- [`dictionaryRepresentation(forAuxiliaryDataType:)`](avsemanticsegmentationmatte/dictionaryrepresentation(forauxiliarydatatype_)~613e0a.md) — Returns a dictionary of primitive map information to use when writing an image file with a semantic segmentation matte.

### Inspecting a segmentation matte

- [`matteType`](avsemanticsegmentationmatte/mattetype-swift.property.md) — The semantic segmentation matte image type.
- [`AVSemanticSegmentationMatte.MatteType`](avsemanticsegmentationmatte/mattetype-swift.struct.md) — A structure that defines the types of segmentation matte images that you can capture along with the primary image.
- [`mattingImage`](avsemanticsegmentationmatte/mattingimage.md) — The semantic segmentation matte’s internal image.
- [`pixelFormatType`](avsemanticsegmentationmatte/pixelformattype.md) — The pixel format type for this object’s internal matting image.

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

### Matte data

- [`AVPortraitEffectsMatte`](avportraiteffectsmatte.md) — An auxiliary image used to separate foreground from background with high resolution.
