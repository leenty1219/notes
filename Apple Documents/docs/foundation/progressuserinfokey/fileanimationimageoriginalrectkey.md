---
title: "fileAnimationImageOriginalRectKey"
path: /documentation/foundation/progressuserinfokey/fileanimationimageoriginalrectkey
url: https://developer.apple.com/documentation/foundation/progressuserinfokey/fileanimationimageoriginalrectkey
kind: property
module: Foundation
platforms: "macOS 10.9+"
---

# fileAnimationImageOriginalRectKey

*Type Property*

A key with a corresponding value that indicates the starting location of the image onscreen.

**Availability:** macOS 10.9+

```swift
static let fileAnimationImageOriginalRectKey: ProgressUserInfoKey
```

## Discussion

The associated value is an [`NSValue`](../nsvalue.md) that contains an [`NSRect`](../nsrect.md), in screen coordinates. This entry is optional, but if present, along with a value for [`fileAnimationImageKey`](fileanimationimagekey.md), the Dock may show an animation. When the Dock has an item for the folder that contains the relevant file (such as the Downloads folder), the Dock uses this key to show an animation of the file flying into the Dock.

## See Also

### Using File Operation Keys

- [`fileAnimationImageKey`](fileanimationimagekey.md) — A key with a corresponding value that is an image, typically an icon to represent the file.
- [`fileCompletedCountKey`](filecompletedcountkey.md) — A key with a corresponding value that represents the number of completed files.
- [`fileIconKey`](fileiconkey.md) — A key with a corresponding value that must be an image, typically an icon to represent the file.
- [`fileOperationKindKey`](fileoperationkindkey.md) — A key with a corresponding value that indicates the kind of file operation a progress object represents.
- [`fileTotalCountKey`](filetotalcountkey.md) — A key with a corresponding value that represents the total number of files within a file operation.
- [`fileURLKey`](fileurlkey.md) — A key with a corresponding value that represents the file URL of a file operation for the progress object.
