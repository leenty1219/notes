---
title: "fileAnimationImageKey"
path: /documentation/foundation/progressuserinfokey/fileanimationimagekey
url: https://developer.apple.com/documentation/foundation/progressuserinfokey/fileanimationimagekey
kind: property
module: Foundation
platforms: "macOS 10.9+"
---

# fileAnimationImageKey

*Type Property*

A key with a corresponding value that is an image, typically an icon to represent the file.

**Availability:** macOS 10.9+

```swift
static let fileAnimationImageKey: ProgressUserInfoKey
```

## Discussion

This entry is optional, but if present, along with a value for [`fileAnimationImageOriginalRectKey`](fileanimationimageoriginalrectkey.md), the Dock may show an animation. When the Dock has an item for the folder that contains the relevant file (such as the Downloads folder), the Dock uses this key to show an animation of the file flying into the Dock.

## See Also

### Using File Operation Keys

- [`fileAnimationImageOriginalRectKey`](fileanimationimageoriginalrectkey.md) — A key with a corresponding value that indicates the starting location of the image onscreen.
- [`fileCompletedCountKey`](filecompletedcountkey.md) — A key with a corresponding value that represents the number of completed files.
- [`fileIconKey`](fileiconkey.md) — A key with a corresponding value that must be an image, typically an icon to represent the file.
- [`fileOperationKindKey`](fileoperationkindkey.md) — A key with a corresponding value that indicates the kind of file operation a progress object represents.
- [`fileTotalCountKey`](filetotalcountkey.md) — A key with a corresponding value that represents the total number of files within a file operation.
- [`fileURLKey`](fileurlkey.md) — A key with a corresponding value that represents the file URL of a file operation for the progress object.
