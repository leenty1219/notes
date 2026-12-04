---
title: "fileManager(_:shouldProceedAfterError:copyingItemAt:to:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:copyingitemat:to:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:copyingitemat:to:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldProceedAfterError:copyingItemAt:to:)

*Instance Method*

Asks the delegate if the move operation should continue after an error occurs while copying the item at the specified URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldProceedAfterError error: any Error, copyingItemAt srcURL: URL, to dstURL: URL) -> Bool
```

## Parameters

- `fileManager`: The file manager object that attempted to copy the item.
- `error`: The error that occurred during the attempt to copy.
- `srcURL`: The URL or a file or directory that `fileManager` is attempting to copy.
- `dstURL`: The URL or a file or directory to which `fileManager` is attempting to copy.

## Return Value

[`true`](../../swift/true.md) if the operation should proceed or [`false`](../../swift/false.md) if it should be aborted. If you do not implement this method, the file manager assumes a response of [`false`](../../swift/false.md).

## Discussion

The file manager calls this method when there is a problem copying the item to the specified location. If you return [`true`](../../swift/true.md), the file manager continues copying any other items and ignores the error.

This method performs the same task as the [`fileManager(_:shouldProceedAfterError:copyingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_copyingitematpath_topath_)~2d858e.md) method and is preferred over that method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`copyItem(atPath:toPath:)`](../filemanager/copyitem(atpath_topath_)~9685e9.md) — Copies the item at the specified path to a new location synchronously.
- [`copyItem(at:to:)`](../filemanager/copyitem(at_to_)~04bff5.md) — Copies the file at the specified URL to a new location synchronously.

### Copying  an Item

- [`fileManager(_:shouldCopyItemAt:to:)`](filemanager(__shouldcopyitemat_to_)~677d41.md) — Asks the delegate if the file manager should copy the specified item to the new URL.
- [`fileManager(_:shouldCopyItemAtPath:toPath:)`](filemanager(__shouldcopyitematpath_topath_)~2e4d8d.md) — Asks the delegate if the file manager should copy the specified item to the new path.
- [`fileManager(_:shouldProceedAfterError:copyingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_copyingitematpath_topath_)~2d858e.md) — Asks the delegate if the move operation should continue after an error occurs while copying the item at the specified path.
