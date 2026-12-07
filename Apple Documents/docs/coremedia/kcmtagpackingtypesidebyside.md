---
title: "kCMTagPackingTypeSideBySide"
path: /documentation/coremedia/kcmtagpackingtypesidebyside
url: https://developer.apple.com/documentation/coremedia/kcmtagpackingtypesidebyside
kind: var
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# kCMTagPackingTypeSideBySide

*Global Variable*

A tag stating that associated video has packed frames with a left eye image on the left and right eye image on the right.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern const CMTag kCMTagPackingTypeSideBySide;
```

## Discussion

This value is for use in tags with the [`kCMTagCategory_PackingType`](cmtagcategory/kcmtagcategory_packingtype.md) category. For side-by-side packed frames, the width of a frame in video data is twice as wide as the video displayed.

## See Also

### Frame Arrangements

- [`kCMTagPackingTypeNone`](kcmtagpackingtypenone.md) — A frame-packing tag value for video without packed frames.
- [`kCMTagPackingTypeOverUnder`](kcmtagpackingtypeoverunder.md) — A tag stating that associated video has packed frames with a left eye image on the top and right eye image on the bottom.
