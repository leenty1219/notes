---
title: "fileManager(_:shouldRemoveItemAtPath:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldremoveitematpath:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldremoveitematpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldRemoveItemAtPath:)

*Instance Method*

Asks the delegate whether the item at the specified path should be deleted.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldRemoveItemAtPath path: String) -> Bool
```

## Parameters

- `fileManager`: The file manager object that is attempting to remove the file or directory.
- `path`: The path to the file or directory that the file manager is attempting to delete.

## Return Value

[`true`](../../swift/true.md) if the specified item should be deleted or [`false`](../../swift/false.md) if it should not be deleted.

## Discussion

Removed items are deleted immediately and not placed in the Trash. If the specified item is a directory, returning [`false`](../../swift/false.md) prevents both the directory and its children from being deleted.

This method performs the same task as the [`fileManager(_:shouldRemoveItemAt:)`](filemanager(__shouldremoveitemat_)~89474a.md) method, which is preferred over this method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`removeItem(atPath:)`](../filemanager/removeitem(atpath_)~f71643.md) — Removes the file or directory at the specified path.
- [`removeItem(at:)`](../filemanager/removeitem(at_)~0838bf.md) — Removes the file or directory at the specified URL.

### Removing an Item

- [`fileManager(_:shouldRemoveItemAt:)`](filemanager(__shouldremoveitemat_)~89474a.md) — Asks the delegate whether the item at the specified URL should be deleted.
- [`fileManager(_:shouldProceedAfterError:removingItemAt:)`](filemanager(__shouldproceedaftererror_removingitemat_)~f2c1fa.md) — Asks the delegate if the operation should continue after an error occurs while removing the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:removingItemAtPath:)`](filemanager(__shouldproceedaftererror_removingitematpath_)~de70e2.md) — Asks the delegate if the operation should continue after an error occurs while removing the item at the specified path.
