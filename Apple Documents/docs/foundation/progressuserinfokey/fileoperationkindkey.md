---
title: "fileOperationKindKey"
path: /documentation/foundation/progressuserinfokey/fileoperationkindkey
url: https://developer.apple.com/documentation/foundation/progressuserinfokey/fileoperationkindkey
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileOperationKindKey

*Type Property*

A key with a corresponding value that indicates the kind of file operation a progress object represents.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let fileOperationKindKey: ProgressUserInfoKey
```

## Discussion

When you set the property [`kind`](../progress/kind.md) on a progress to [`file`](../progresskind/file.md), set the corresponding value to one of the entries in Recognizing Kinds of File Operations.

## See Also

### Using File Operation Keys

- [`fileAnimationImageKey`](fileanimationimagekey.md) — A key with a corresponding value that is an image, typically an icon to represent the file.
- [`fileAnimationImageOriginalRectKey`](fileanimationimageoriginalrectkey.md) — A key with a corresponding value that indicates the starting location of the image onscreen.
- [`fileCompletedCountKey`](filecompletedcountkey.md) — A key with a corresponding value that represents the number of completed files.
- [`fileIconKey`](fileiconkey.md) — A key with a corresponding value that must be an image, typically an icon to represent the file.
- [`fileTotalCountKey`](filetotalcountkey.md) — A key with a corresponding value that represents the total number of files within a file operation.
- [`fileURLKey`](fileurlkey.md) — A key with a corresponding value that represents the file URL of a file operation for the progress object.
