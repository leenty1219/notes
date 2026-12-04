---
title: "fileManager(_:shouldCopyItemAt:to:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldcopyitemat:to:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldcopyitemat:to:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldCopyItemAt:to:)

*Instance Method*

Asks the delegate if the file manager should copy the specified item to the new URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldCopyItemAt srcURL: URL, to dstURL: URL) -> Bool
```

## Parameters

- `fileManager`: The file manager object that is attempting to copy the file or directory.
- `srcURL`: The URL of the file or directory that the file manager wants to copy.
- `dstURL`: The URL specifying the location for the copied file or directory.

## Return Value

[`true`](../../swift/true.md) if the item should be copied or [`false`](../../swift/false.md) if the file manager should stop copying items associated with the current operation. If you do not implement this method, the file manager assumes a response of [`true`](../../swift/true.md).

## Discussion

This method is called once for each item that needs to be copied. Thus, for a directory, this method is called once for the directory and once for each item in the directory.

This method performs the same task as the [`fileManager(_:shouldCopyItemAtPath:toPath:)`](filemanager(__shouldcopyitematpath_topath_)~2e4d8d.md) method and is preferred over that method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`copyItem(atPath:toPath:)`](../filemanager/copyitem(atpath_topath_)~9685e9.md) — Copies the item at the specified path to a new location synchronously.
- [`copyItem(at:to:)`](../filemanager/copyitem(at_to_)~04bff5.md) — Copies the file at the specified URL to a new location synchronously.

### Copying  an Item

- [`fileManager(_:shouldCopyItemAtPath:toPath:)`](filemanager(__shouldcopyitematpath_topath_)~2e4d8d.md) — Asks the delegate if the file manager should copy the specified item to the new path.
- [`fileManager(_:shouldProceedAfterError:copyingItemAt:to:)`](filemanager(__shouldproceedaftererror_copyingitemat_to_)~c9316f.md) — Asks the delegate if the move operation should continue after an error occurs while copying the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:copyingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_copyingitematpath_topath_)~2d858e.md) — Asks the delegate if the move operation should continue after an error occurs while copying the item at the specified path.
