---
title: "init(fromDictionaryRepresentation:)"
path: /documentation/avfoundation/avportraiteffectsmatte/init(fromdictionaryrepresentation:)
url: https://developer.apple.com/documentation/avfoundation/avportraiteffectsmatte/init(fromdictionaryrepresentation:)
kind: init
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# init(fromDictionaryRepresentation:)

*Initializer*

Initializes a portrait effects matte instance from auxiliary image information in an image file.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
convenience init(fromDictionaryRepresentation imageSourceAuxDataInfoDictionary: [AnyHashable : Any]) throws
```

## Parameters

- `imageSourceAuxDataInfoDictionary`: A dictionary of information related to primitive portrait effects matte; obtained from [`CGImageSourceCopyAuxiliaryDataInfoAtIndex(_:_:_:)`](../../imageio/cgimagesourcecopyauxiliarydatainfoatindex(______)~e29dff.md).

## Mentioned in

- [Extracting Portrait Effects matte image data from a photo](../extracting-portrait-effects-matte-image-data-from-a-photo.md)

## Discussion

When using the [`Image I/O`](../../imageio.md) API to read from a HEIF or JPEG file containing a portrait effects matte, you can create an [`AVPortraitEffectsMatte`](../avportraiteffectsmatte.md) object from the result of [`CGImageSourceCopyAuxiliaryDataInfoAtIndex(_:_:_:)`](../../imageio/cgimagesourcecopyauxiliarydatainfoatindex(______)~e29dff.md). This function returns a [`CFDictionary`](../../corefoundation/cfdictionary.md) of primitive map information.

## See Also

### Creating a Portrait Effects matte

- [Configuring camera capture to collect a Portrait Effects matte](../configuring-camera-capture-to-collect-a-portrait-effects-matte.md) — Prepare your app to capture a portrait effects matte when taking photos.
- [`applyingExifOrientation(_:)`](applyingexiforientation(__)~e64369.md) — Returns a derivative portrait effects matte after applying the specified Exif orientation.
- [`replacingPortraitEffectsMatte(with:)`](replacingportraiteffectsmatte(with_)~f70688.md) — Returns a portrait effects matte by wrapping the replacement pixel buffer.
