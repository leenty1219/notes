---
title: "fileManager(_:shouldMoveItemAtPath:toPath:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldmoveitematpath:topath:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldmoveitematpath:topath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldMoveItemAtPath:toPath:)

*Instance Method*

Asks the delegate if the file manager should move the specified item to the new path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldMoveItemAtPath srcPath: String, toPath dstPath: String) -> Bool
```

## Parameters

- `fileManager`: The file manager object that is attempting to move the file or directory.
- `srcPath`: The path to the file or directory that the file manager wants to move.
- `dstPath`: The new path for the file or directory.

## Return Value

[`true`](../../swift/true.md) if the operation should proceed, otherwise [`false`](../../swift/false.md). If you do not implement this method, the file manager assumes a response of [`true`](../../swift/true.md).

## Discussion

This method is called only once for the item being moved, regardless of whether the item is a file, directory, or symbolic link.

This method performs the same task as the [`fileManager(_:shouldMoveItemAt:to:)`](filemanager(__shouldmoveitemat_to_)~b59ecd.md) method, which is preferred over this method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`moveItem(atPath:toPath:)`](../filemanager/moveitem(atpath_topath_)~436591.md) — Moves the file or directory at the specified path to a new location synchronously.
- [`moveItem(at:to:)`](../filemanager/moveitem(at_to_)~00f9c0.md) — Moves the file or directory at the specified URL to a new location synchronously.

### Moving  an Item

- [`fileManager(_:shouldMoveItemAt:to:)`](filemanager(__shouldmoveitemat_to_)~b59ecd.md) — Asks the delegate if the file manager should move the specified item to the new URL.
- [`fileManager(_:shouldProceedAfterError:movingItemAt:to:)`](filemanager(__shouldproceedaftererror_movingitemat_to_)~230d93.md) — Asks the delegate if the move operation should continue after an error occurs while moving the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:movingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_movingitematpath_topath_)~e2afae.md) — Asks the delegate if the move operation should continue after an error occurs while moving the item at the specified path.
