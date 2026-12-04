---
title: "fileTotalCount"
path: /documentation/foundation/progress/filetotalcount
url: https://developer.apple.com/documentation/foundation/progress/filetotalcount
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 11.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# fileTotalCount

*Instance Property*

The total number of files for a file progress object.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 11.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var fileTotalCount: Int? { get set }
```

## Discussion

If the current progress is operating on a set of files, set this property to the total number of files in the operation.

If present, [`Progress`](../progress.md) presents additional information in its localized description by setting a value in the `userInfo` dictionary.

## See Also

### Inspecting File Operation Progress Information

- [`fileOperationKind`](fileoperationkind-swift.property.md) — The kind of file operation for the progress object.
- [`fileURL`](fileurl.md) — A URL that represents the file for the current progress object.
- [`fileCompletedCount`](filecompletedcount.md) — The number of completed files for a file progress object.
- [`Progress.FileOperationKind`](fileoperationkind-swift.struct.md) — The kind of file operation.
