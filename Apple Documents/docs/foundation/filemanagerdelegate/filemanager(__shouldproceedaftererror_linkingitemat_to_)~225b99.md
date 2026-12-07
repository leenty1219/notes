---
title: "fileManager(_:shouldProceedAfterError:linkingItemAt:to:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:linkingitemat:to:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldproceedaftererror:linkingitemat:to:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldProceedAfterError:linkingItemAt:to:)

*Instance Method*

Asks the delegate if the operation should continue after an error occurs while linking to the item at the specified URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldProceedAfterError error: any Error, linkingItemAt srcURL: URL, to dstURL: URL) -> Bool
```

## Parameters

- `fileManager`: The file manager object that attempted to create the link.
- `error`: The error that occurred during the link attempt.
- `srcURL`: The URL of the attempted link location.
- `dstURL`: The URL of the file or directory that was the destination of the hard link.

## Return Value

[`true`](../../swift/true.md) if the operation should proceed or [`false`](../../swift/false.md) if it should be aborted. If you do not implement this method, the file manager assumes a response of [`false`](../../swift/false.md).

## Discussion

The file manager calls this method when there is a problem creating a hard link to the item at the specified location. If you return [`true`](../../swift/true.md), the file manager continues creating any other links associated with the current operation and ignores the error.

This method performs the same task as the [`fileManager(_:shouldProceedAfterError:linkingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_linkingitematpath_topath_)~28c1d4.md) method and is preferred over that method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`linkItem(at:to:)`](../filemanager/linkitem(at_to_)~36f196.md) — Creates a hard link between the items at the specified URLs.
- [`linkItem(atPath:toPath:)`](../filemanager/linkitem(atpath_topath_)~da1509.md) — Creates a hard link between the items at the specified paths.

### Linking an Item

- [`fileManager(_:shouldLinkItemAt:to:)`](filemanager(__shouldlinkitemat_to_)~221956.md) — Asks the delegate if a hard link should be created between the items at the two URLs.
- [`fileManager(_:shouldLinkItemAtPath:toPath:)`](filemanager(__shouldlinkitematpath_topath_)~d0e9b2.md) — Asks the delegate if a hard link should be created between the items at the two paths.
- [`fileManager(_:shouldProceedAfterError:linkingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_linkingitematpath_topath_)~28c1d4.md) — Asks the delegate if the operation should continue after an error occurs while linking to the item at the specified path.
