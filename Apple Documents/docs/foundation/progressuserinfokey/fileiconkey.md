---
title: "fileIconKey"
path: /documentation/foundation/progressuserinfokey/fileiconkey
url: https://developer.apple.com/documentation/foundation/progressuserinfokey/fileiconkey
kind: property
module: Foundation
platforms: "macOS 10.9+"
---

# fileIconKey

*Type Property*

A key with a corresponding value that must be an image, typically an icon to represent the file.

**Availability:** macOS 10.9+

```swift
static let fileIconKey: ProgressUserInfoKey
```

## Discussion

If present, the Finder uses this corresponding value to show the icon of a file that a progress object is tracking.

## See Also

### Using File Operation Keys

- [`fileAnimationImageKey`](fileanimationimagekey.md) — A key with a corresponding value that is an image, typically an icon to represent the file.
- [`fileAnimationImageOriginalRectKey`](fileanimationimageoriginalrectkey.md) — A key with a corresponding value that indicates the starting location of the image onscreen.
- [`fileCompletedCountKey`](filecompletedcountkey.md) — A key with a corresponding value that represents the number of completed files.
- [`fileOperationKindKey`](fileoperationkindkey.md) — A key with a corresponding value that indicates the kind of file operation a progress object represents.
- [`fileTotalCountKey`](filetotalcountkey.md) — A key with a corresponding value that represents the total number of files within a file operation.
- [`fileURLKey`](fileurlkey.md) — A key with a corresponding value that represents the file URL of a file operation for the progress object.
