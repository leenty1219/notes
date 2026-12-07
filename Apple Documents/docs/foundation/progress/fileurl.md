---
title: "fileURL"
path: /documentation/foundation/progress/fileurl
url: https://developer.apple.com/documentation/foundation/progress/fileurl
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# fileURL

*Instance Property*

A URL that represents the file for the current progress object.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var fileURL: URL? { get set }
```

## Discussion

Set this value for a progress that you [`publish()`](publish().md) to subscribers that register for updates using [`addSubscriber(forFileURL:withPublishingHandler:)`](addsubscriber(forfileurl_withpublishinghandler_)~108d94.md).

If present, [`Progress`](../progress.md) presents additional information in its localized description by setting a value in the `userInfo` dictionary.

## See Also

### Inspecting File Operation Progress Information

- [`fileOperationKind`](fileoperationkind-swift.property.md) — The kind of file operation for the progress object.
- [`fileTotalCount`](filetotalcount.md) — The total number of files for a file progress object.
- [`fileCompletedCount`](filecompletedcount.md) — The number of completed files for a file progress object.
- [`Progress.FileOperationKind`](fileoperationkind-swift.struct.md) — The kind of file operation.
