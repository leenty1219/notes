---
title: "AVPortraitEffectsMatte"
path: /documentation/avfoundation/avportraiteffectsmatte
url: https://developer.apple.com/documentation/avfoundation/avportraiteffectsmatte
kind: class
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# AVPortraitEffectsMatte

*Class*

An auxiliary image used to separate foreground from background with high resolution.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
class AVPortraitEffectsMatte
```

## Mentioned in

- [Extracting Portrait Effects matte image data from a photo](extracting-portrait-effects-matte-image-data-from-a-photo.md)

## Overview

Before iOS 11, the iPhone camera software used depth maps to render a shallow depth of field (the *bokeh* effect) into still images taken in Portrait Mode before discarding the maps. Because the effect was part of the photo, you couldn’t access the maps separately, as metadata, for photos taken by devices running iOS 10 or earlier.

Starting in iOS 11, apps accessing the photo library can use images containing embedded auxiliary depth maps to render creative depth effects, such as forced perspective, or image projection from 2D to 3D space. These depth maps are low-resolution compared to the full-resolution RGB image. As such, the depth effects you can render are limited by the resolution and accuracy of the maps. Fine detail, such as hair, is challenging to preserve faithfully at the resolution of these depth maps.

Starting in iOS 12, the portrait effects matte helps achieve this fine-grain level of detail.

![Zoomed in photo showing the fine detail in a portrait effects matte image](https://developer.apple.com/images/com.apple.avfoundation/media-3030223@2x.png)

| **Camera type** | **RGB image resolution** | **Depth map resolution** | **Portrait effects matte resolution** |
|---|---|---|---|
| Rear dual camera | 4032 x 3024 | 768 x 576 | 2016 x 1512 |
| TrueDepth camera | 3088 x 2320 | 640 x 480 | 1544 x 1160 |

Using the auxiliary matte image, you can improve the quality of rendered portrait effects, such as Natural Light, Studio Light, Contour Light, Stage Light, and Stage Light Mono.

Unlike the depth map, the portrait effects matte isn’t intended to faithfully preserve all gradations of depth in the scene. It’s a depth-guided, people-focused segmentation mask generated from a proprietary Apple neural network trained to detect people. It separates an individual in the foreground from whatever is in the background, with greater detail and clarity than with the depth map alone. It achieves this clarity in part because the matte image has higher resolution than the depth map.

For information about capturing the portrait effects matte, see [Configuring camera capture to collect a Portrait Effects matte](configuring-camera-capture-to-collect-a-portrait-effects-matte.md). To learn how to extract a portrait effects matte from photos previously captured in portrait mode on a device running iOS 12, see [Extracting Portrait Effects matte image data from a photo](extracting-portrait-effects-matte-image-data-from-a-photo.md).

## Topics

### Creating a Portrait Effects matte

- [Configuring camera capture to collect a Portrait Effects matte](configuring-camera-capture-to-collect-a-portrait-effects-matte.md) — Prepare your app to capture a portrait effects matte when taking photos.
- [`init(fromDictionaryRepresentation:)`](avportraiteffectsmatte/init(fromdictionaryrepresentation_)~97c2c1.md) — Initializes a portrait effects matte instance from auxiliary image information in an image file.
- [`applyingExifOrientation(_:)`](avportraiteffectsmatte/applyingexiforientation(__)~e64369.md) — Returns a derivative portrait effects matte after applying the specified Exif orientation.
- [`replacingPortraitEffectsMatte(with:)`](avportraiteffectsmatte/replacingportraiteffectsmatte(with_)~f70688.md) — Returns a portrait effects matte by wrapping the replacement pixel buffer.

### Examining a Portrait Effects matte

- [Extracting Portrait Effects matte image data from a photo](extracting-portrait-effects-matte-image-data-from-a-photo.md) — Check for portrait effects matte metadata in existing images.
- [`mattingImage`](avportraiteffectsmatte/mattingimage.md) — The portrait effects matte’s internal image, formatted as a pixel buffer.
- [`pixelFormatType`](avportraiteffectsmatte/pixelformattype.md) — The pixel format type of this portrait effects matte’s internal image.
- [`dictionaryRepresentation(forAuxiliaryDataType:)`](avportraiteffectsmatte/dictionaryrepresentation(forauxiliarydatatype_)~613e0a.md) — A dictionary of primitive map information used for writing an image file with a portrait effects matte.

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

- [`AVSemanticSegmentationMatte`](avsemanticsegmentationmatte.md) — An object that wraps a matting image for a particular semantic segmentation.
