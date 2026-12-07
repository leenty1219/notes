---
title: "availableDepthDataTypes"
path: /documentation/avfoundation/avdepthdata/availabledepthdatatypes-472g0
url: https://developer.apple.com/documentation/avfoundation/avdepthdata/availabledepthdatatypes-472g0
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# availableDepthDataTypes

*Instance Property*

The list of depth data formats to which you can convert this depth data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```occ
@property (readonly) NSArray<NSNumber *> * availableDepthDataTypes;
```

## Discussion

Use the [`converting(toDepthDataType:)`](converting(todepthdatatype_)~ce183d.md) method to obtain a converted depth data object using one of the types in this list.

## See Also

### Transforming and processing

- [`applyingExifOrientation(_:)`](applyingexiforientation(__)~e64369.md) — Returns a derivative depth data object by mirroring or rotating it to the specified orientation.
- [`converting(toDepthDataType:)`](converting(todepthdatatype_)~ce183d.md) — Returns a derivative depth data object by converting the depth data map to the specified data type.
- [`replacingDepthDataMap(with:)`](replacingdepthdatamap(with_)~98f0dc.md) — Returns a derivative depth data object by replacing the depth data map.
