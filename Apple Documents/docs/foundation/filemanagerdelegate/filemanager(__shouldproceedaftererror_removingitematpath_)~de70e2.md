---
title: "fileManager(_:shouldProceedAfterError:removingItemAtPath:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:removingitematpath:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:removingitematpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldProceedAfterError:removingItemAtPath:)

*Instance Method*

Asks the delegate if the operation should continue after an error occurs while removing the item at the specified path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldProceedAfterError error: any Error, removingItemAtPath path: String) -> Bool
```

## Parameters

- `fileManager`: The file manager object that attempted to remove the item.
- `error`: The error that occurred during the attempt to copy.
- `path`: The path for the file or directory that the file manager tried to delete.

## Return Value

[`true`](../../swift/true.md) if the operation should proceed or [`false`](../../swift/false.md) if it should be aborted. If you do not implement this method, the file manager assumes a response of [`false`](../../swift/false.md).

## Discussion

The file manager calls this method when there is a problem deleting the item to the specified location. If you return [`true`](../../swift/true.md), the file manager continues deleting any remaining items and ignores the error.

This method performs the same task as the [`fileManager(_:shouldProceedAfterError:removingItemAt:)`](filemanager(__shouldproceedaftererror_removingitemat_)~f2c1fa.md) method, which is preferred over this method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`removeItem(atPath:)`](../filemanager/removeitem(atpath_)~f71643.md) — Removes the file or directory at the specified path.
- [`removeItem(at:)`](../filemanager/removeitem(at_)~0838bf.md) — Removes the file or directory at the specified URL.

### Removing an Item

- [`fileManager(_:shouldRemoveItemAt:)`](filemanager(__shouldremoveitemat_)~89474a.md) — Asks the delegate whether the item at the specified URL should be deleted.
- [`fileManager(_:shouldRemoveItemAtPath:)`](filemanager(__shouldremoveitematpath_)~80bd72.md) — Asks the delegate whether the item at the specified path should be deleted.
- [`fileManager(_:shouldProceedAfterError:removingItemAt:)`](filemanager(__shouldproceedaftererror_removingitemat_)~f2c1fa.md) — Asks the delegate if the operation should continue after an error occurs while removing the item at the specified URL.
