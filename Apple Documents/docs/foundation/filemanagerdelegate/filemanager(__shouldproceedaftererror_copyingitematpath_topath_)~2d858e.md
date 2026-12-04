---
title: "fileManager(_:shouldProceedAfterError:copyingItemAtPath:toPath:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:copyingitematpath:topath:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:copyingitematpath:topath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldProceedAfterError:copyingItemAtPath:toPath:)

*Instance Method*

Asks the delegate if the move operation should continue after an error occurs while copying the item at the specified path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldProceedAfterError error: any Error, copyingItemAtPath srcPath: String, toPath dstPath: String) -> Bool
```

## Parameters

- `fileManager`: The `NSFileManager` object that sent this message.
- `error`: The error that occurred during the attempt to copy.
- `srcPath`: The path or a file or directory that `fileManager` is attempting to copy.
- `dstPath`: The path or a file or directory to which `fileManager` is attempting to copy.

## Return Value

[`true`](../../swift/true.md) if the operation should proceed or [`false`](../../swift/false.md) if it should be aborted. If you do not implement this method, the file manager assumes a response of [`false`](../../swift/false.md).

## Discussion

The file manager calls this method when there is a problem copying the item to the specified location. If you return [`true`](../../swift/true.md), the file manager continues copying any other items and ignores the error.

This method performs the same task as the [`fileManager(_:shouldProceedAfterError:copyingItemAt:to:)`](filemanager(__shouldproceedaftererror_copyingitemat_to_)~c9316f.md) method, which is preferred over this method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`copyItem(atPath:toPath:)`](../filemanager/copyitem(atpath_topath_)~9685e9.md) — Copies the item at the specified path to a new location synchronously.
- [`copyItem(at:to:)`](../filemanager/copyitem(at_to_)~04bff5.md) — Copies the file at the specified URL to a new location synchronously.

### Copying  an Item

- [`fileManager(_:shouldCopyItemAt:to:)`](filemanager(__shouldcopyitemat_to_)~677d41.md) — Asks the delegate if the file manager should copy the specified item to the new URL.
- [`fileManager(_:shouldCopyItemAtPath:toPath:)`](filemanager(__shouldcopyitematpath_topath_)~2e4d8d.md) — Asks the delegate if the file manager should copy the specified item to the new path.
- [`fileManager(_:shouldProceedAfterError:copyingItemAt:to:)`](filemanager(__shouldproceedaftererror_copyingitemat_to_)~c9316f.md) — Asks the delegate if the move operation should continue after an error occurs while copying the item at the specified URL.
