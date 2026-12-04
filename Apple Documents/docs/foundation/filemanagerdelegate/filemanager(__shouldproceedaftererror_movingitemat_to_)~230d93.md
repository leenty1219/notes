---
title: "fileManager(_:shouldProceedAfterError:movingItemAt:to:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:movingitemat:to:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:movingitemat:to:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldProceedAfterError:movingItemAt:to:)

*Instance Method*

Asks the delegate if the move operation should continue after an error occurs while moving the item at the specified URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldProceedAfterError error: any Error, movingItemAt srcURL: URL, to dstURL: URL) -> Bool
```

## Parameters

- `fileManager`: The file manager object that attempted to move the item.
- `error`: The error that occurred while trying to move the item in `srcURL`.
- `srcURL`: The URL of the file or directory that the file manager tried to move.
- `dstURL`: The URL of the intended destination for the item in `srcURL`.

## Return Value

[`true`](../../swift/true.md) if the operation should proceed or [`false`](../../swift/false.md) if it should be aborted. If you do not implement this method, the file manager assumes a response of [`false`](../../swift/false.md).

## Discussion

The file manager calls this method when there is a problem moving the item to the specified location. If you return [`true`](../../swift/true.md), the file manager proceeds to remove the item from its current location as if the move operation had completed successfully.

This method performs the same task as the [`fileManager(_:shouldProceedAfterError:movingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_movingitematpath_topath_)~e2afae.md) method and is preferred over that method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`moveItem(atPath:toPath:)`](../filemanager/moveitem(atpath_topath_)~436591.md) — Moves the file or directory at the specified path to a new location synchronously.
- [`moveItem(at:to:)`](../filemanager/moveitem(at_to_)~00f9c0.md) — Moves the file or directory at the specified URL to a new location synchronously.

### Moving  an Item

- [`fileManager(_:shouldMoveItemAt:to:)`](filemanager(__shouldmoveitemat_to_)~b59ecd.md) — Asks the delegate if the file manager should move the specified item to the new URL.
- [`fileManager(_:shouldMoveItemAtPath:toPath:)`](filemanager(__shouldmoveitematpath_topath_)~20a937.md) — Asks the delegate if the file manager should move the specified item to the new path.
- [`fileManager(_:shouldProceedAfterError:movingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_movingitematpath_topath_)~e2afae.md) — Asks the delegate if the move operation should continue after an error occurs while moving the item at the specified path.
