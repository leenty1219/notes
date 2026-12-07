---
title: "applyingExifOrientation(_:)"
path: /documentation/avfoundation/avdepthdata/applyingexiforientation(_:)
url: https://developer.apple.com/documentation/avfoundation/avdepthdata/applyingexiforientation(_:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# applyingExifOrientation(_:)

*Instance Method*

Returns a derivative depth data object by mirroring or rotating it to the specified orientation.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func applyingExifOrientation(_ exifOrientation: CGImagePropertyOrientation) -> Self
```

## Parameters

- `exifOrientation`: The image orientation to apply to the depth data map.

## Return Value

A new, transformed depth data object.

## Discussion

When applying simple 90-degree rotation or mirroring edits to media containing depth data, you may use this method to create a derivative copy of the depth in which the specified orientation is applied to both the underlying pixel map data and the camera calibration data. This method throws an exception if you pass an unrecognized `exifOrientation` value.

A depth data object does not contain orientation metadata; this method assumes the data is in the default [`CGImagePropertyOrientation.up`](../../imageio/cgimagepropertyorientation/up.md) orientation and applies the transformation necessary to produce the orientation you specify.

## See Also

### Transforming and processing

- [`converting(toDepthDataType:)`](converting(todepthdatatype_)~ce183d.md) — Returns a derivative depth data object by converting the depth data map to the specified data type.
- [`availableDepthDataTypes`](availabledepthdatatypes-3ifx1.md) — The list of depth data formats to which you can convert this depth data.
- [`replacingDepthDataMap(with:)`](replacingdepthdatamap(with_)~98f0dc.md) — Returns a derivative depth data object by replacing the depth data map.
