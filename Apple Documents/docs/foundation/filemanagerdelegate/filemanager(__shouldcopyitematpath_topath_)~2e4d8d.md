---
title: "fileManager(_:shouldCopyItemAtPath:toPath:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldcopyitematpath:topath:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldcopyitematpath:topath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldCopyItemAtPath:toPath:)

*Instance Method*

Asks the delegate if the file manager should copy the specified item to the new path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldCopyItemAtPath srcPath: String, toPath dstPath: String) -> Bool
```

## Parameters

- `fileManager`: The file manager object that is attempting to copy the file or directory.
- `srcPath`: The path to the file or directory that the file manager wants to copy.
- `dstPath`: The new path for the copied file or directory.

## Return Value

[`true`](../../swift/true.md) if the item should be copied or [`false`](../../swift/false.md) if the file manager should stop copying items associated with the current operation. If you do not implement this method, the file manager assumes a response of [`true`](../../swift/true.md).

## Discussion

This method is called once for each item that needs to be copied. Thus, for a directory, this method is called once for the directory and once for each item in the directory.

This method performs the same task as the [`fileManager(_:shouldCopyItemAt:to:)`](filemanager(__shouldcopyitemat_to_)~677d41.md) method, which is preferred over this method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`copyItem(atPath:toPath:)`](../filemanager/copyitem(atpath_topath_)~9685e9.md) — Copies the item at the specified path to a new location synchronously.
- [`copyItem(at:to:)`](../filemanager/copyitem(at_to_)~04bff5.md) — Copies the file at the specified URL to a new location synchronously.

### Copying  an Item

- [`fileManager(_:shouldCopyItemAt:to:)`](filemanager(__shouldcopyitemat_to_)~677d41.md) — Asks the delegate if the file manager should copy the specified item to the new URL.
- [`fileManager(_:shouldProceedAfterError:copyingItemAt:to:)`](filemanager(__shouldproceedaftererror_copyingitemat_to_)~c9316f.md) — Asks the delegate if the move operation should continue after an error occurs while copying the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:copyingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_copyingitematpath_topath_)~2d858e.md) — Asks the delegate if the move operation should continue after an error occurs while copying the item at the specified path.
