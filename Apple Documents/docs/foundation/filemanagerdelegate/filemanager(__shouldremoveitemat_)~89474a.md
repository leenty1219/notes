---
title: "fileManager(_:shouldRemoveItemAt:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldremoveitemat:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldremoveitemat:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldRemoveItemAt:)

*Instance Method*

Asks the delegate whether the item at the specified URL should be deleted.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldRemoveItemAt URL: URL) -> Bool
```

## Parameters

- `fileManager`: The file manager object that is attempting to remove the file or directory.
- `URL`: The URL indicating the file or directory that the file manager is attempting to delete.

## Return Value

[`true`](../../swift/true.md) if the specified item should be removed or [`false`](../../swift/false.md) if it should not be removed.

## Discussion

Removed items are deleted immediately and not placed in the Trash. If the specified item is a directory, returning [`false`](../../swift/false.md) prevents both the directory and its children from being deleted.

This method performs the same task as the [`fileManager(_:shouldRemoveItemAtPath:)`](filemanager(__shouldremoveitematpath_)~80bd72.md) method and is preferred over that method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`removeItem(atPath:)`](../filemanager/removeitem(atpath_)~f71643.md) — Removes the file or directory at the specified path.
- [`removeItem(at:)`](../filemanager/removeitem(at_)~0838bf.md) — Removes the file or directory at the specified URL.

### Removing an Item

- [`fileManager(_:shouldRemoveItemAtPath:)`](filemanager(__shouldremoveitematpath_)~80bd72.md) — Asks the delegate whether the item at the specified path should be deleted.
- [`fileManager(_:shouldProceedAfterError:removingItemAt:)`](filemanager(__shouldproceedaftererror_removingitemat_)~f2c1fa.md) — Asks the delegate if the operation should continue after an error occurs while removing the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:removingItemAtPath:)`](filemanager(__shouldproceedaftererror_removingitematpath_)~de70e2.md) — Asks the delegate if the operation should continue after an error occurs while removing the item at the specified path.
