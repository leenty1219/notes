---
title: "fileManager(_:shouldMoveItemAt:to:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldmoveitemat:to:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldmoveitemat:to:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldMoveItemAt:to:)

*Instance Method*

Asks the delegate if the file manager should move the specified item to the new URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldMoveItemAt srcURL: URL, to dstURL: URL) -> Bool
```

## Parameters

- `fileManager`: The file manager object that is attempting to move the file or directory.
- `srcURL`: The URL of the file or directory that the file manager wants to move.
- `dstURL`: The URL specifying the new location for the file or directory.

## Return Value

[`true`](../../swift/true.md) if the item should be moved or [`false`](../../swift/false.md) if it should not be moved. If you do not implement this method, the file manager assumes a response of [`true`](../../swift/true.md).

## Discussion

This method is called only once for the item being moved, regardless of whether the item is a file, directory, or symbolic link.

This method performs the same task as the [`fileManager(_:shouldMoveItemAtPath:toPath:)`](filemanager(__shouldmoveitematpath_topath_)~20a937.md) method and is preferred over that method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`moveItem(atPath:toPath:)`](../filemanager/moveitem(atpath_topath_)~436591.md) — Moves the file or directory at the specified path to a new location synchronously.
- [`moveItem(at:to:)`](../filemanager/moveitem(at_to_)~00f9c0.md) — Moves the file or directory at the specified URL to a new location synchronously.

### Moving  an Item

- [`fileManager(_:shouldMoveItemAtPath:toPath:)`](filemanager(__shouldmoveitematpath_topath_)~20a937.md) — Asks the delegate if the file manager should move the specified item to the new path.
- [`fileManager(_:shouldProceedAfterError:movingItemAt:to:)`](filemanager(__shouldproceedaftererror_movingitemat_to_)~230d93.md) — Asks the delegate if the move operation should continue after an error occurs while moving the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:movingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_movingitematpath_topath_)~e2afae.md) — Asks the delegate if the move operation should continue after an error occurs while moving the item at the specified path.
