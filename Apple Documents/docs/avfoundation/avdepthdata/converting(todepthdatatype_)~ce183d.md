---
title: "converting(toDepthDataType:)"
path: /documentation/avfoundation/avdepthdata/converting(todepthdatatype:)
url: https://developer.apple.com/documentation/avfoundation/avdepthdata/converting(todepthdatatype:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# converting(toDepthDataType:)

*Instance Method*

Returns a derivative depth data object by converting the depth data map to the specified data type.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func converting(toDepthDataType depthDataType: OSType) -> Self
```

## Parameters

- `depthDataType`: The data type to convert to. This value must be one of the formats present in the [`availableDepthDataTypes`](availabledepthdatatypes-472g0.md) array.

## Return Value

A new, converted depth data object.

## Discussion

This method raises an exception if you pass an invalid `depthDataType` value.

## See Also

### Transforming and processing

- [`applyingExifOrientation(_:)`](applyingexiforientation(__)~e64369.md) — Returns a derivative depth data object by mirroring or rotating it to the specified orientation.
- [`availableDepthDataTypes`](availabledepthdatatypes-3ifx1.md) — The list of depth data formats to which you can convert this depth data.
- [`replacingDepthDataMap(with:)`](replacingdepthdatamap(with_)~98f0dc.md) — Returns a derivative depth data object by replacing the depth data map.
