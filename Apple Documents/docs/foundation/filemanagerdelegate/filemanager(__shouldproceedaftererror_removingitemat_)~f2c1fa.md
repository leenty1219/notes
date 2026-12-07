---
title: "fileManager(_:shouldProceedAfterError:removingItemAt:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:removingitemat:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:removingitemat:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldProceedAfterError:removingItemAt:)

*Instance Method*

Asks the delegate if the operation should continue after an error occurs while removing the item at the specified URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldProceedAfterError error: any Error, removingItemAt URL: URL) -> Bool
```

## Parameters

- `fileManager`: The file manager object that attempted to remove the item.
- `error`: The error that occurred while attempting to remove the item at `URL`.
- `URL`: The URL for the file or directory that the file manager tried to delete.

## Return Value

[`true`](../../swift/true.md) if the operation should proceed or [`false`](../../swift/false.md) if it should be aborted. If you do not implement this method, the file manager assumes a response of [`false`](../../swift/false.md).

## Discussion

The file manager calls this method when there is a problem deleting the item to the specified location. If you return [`true`](../../swift/true.md), the file manager continues deleting any remaining items and ignores the error.

This method performs the same task as the [`fileManager(_:shouldProceedAfterError:removingItemAtPath:)`](filemanager(__shouldproceedaftererror_removingitematpath_)~de70e2.md) method and is preferred over that method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`removeItem(atPath:)`](../filemanager/removeitem(atpath_)~f71643.md) — Removes the file or directory at the specified path.
- [`removeItem(at:)`](../filemanager/removeitem(at_)~0838bf.md) — Removes the file or directory at the specified URL.

### Removing an Item

- [`fileManager(_:shouldRemoveItemAt:)`](filemanager(__shouldremoveitemat_)~89474a.md) — Asks the delegate whether the item at the specified URL should be deleted.
- [`fileManager(_:shouldRemoveItemAtPath:)`](filemanager(__shouldremoveitematpath_)~80bd72.md) — Asks the delegate whether the item at the specified path should be deleted.
- [`fileManager(_:shouldProceedAfterError:removingItemAtPath:)`](filemanager(__shouldproceedaftererror_removingitematpath_)~de70e2.md) — Asks the delegate if the operation should continue after an error occurs while removing the item at the specified path.
