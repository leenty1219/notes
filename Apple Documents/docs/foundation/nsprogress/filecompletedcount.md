---
title: "fileCompletedCount"
path: /documentation/foundation/nsprogress/filecompletedcount
url: https://developer.apple.com/documentation/foundation/nsprogress/filecompletedcount
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# fileCompletedCount

*Instance Property*

The number of completed files for a file progress object.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```occ
@property (copy, nullable) NSNumber * fileCompletedCount;
```

## Discussion

If the current progress is operating on a set of files, set this property to the number of completed files in the operation.

If present, [`Progress`](../progress.md) presents additional information in its localized description by setting a value in the `userInfo` dictionary.

## See Also

### Inspecting File Operation Progress Information

- [`fileOperationKind`](../progress/fileoperationkind-swift.property.md) — The kind of file operation for the progress object.
- [`fileURL`](../progress/fileurl.md) — A URL that represents the file for the current progress object.
- [`fileTotalCount`](filetotalcount.md) — The total number of files for a file progress object.
- [`Progress.FileOperationKind`](../progress/fileoperationkind-swift.struct.md) — The kind of file operation.
