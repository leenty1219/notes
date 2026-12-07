---
title: "FileManagerDelegate"
path: /documentation/foundation/filemanagerdelegate
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileManagerDelegate

*Protocol*

The interface a file manager’s delegate uses to intervene during operations or if an error occurs.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol FileManagerDelegate : NSObjectProtocol
```

## Overview

The [`FileManagerDelegate`](filemanagerdelegate.md) protocol defines optional methods for managing operations involving the copying, moving, linking, or removal of files and directories. When you use an [`FileManager`](filemanager.md) object to initiate a copy, move, link, or remove operation, the file manager asks its delegate whether the operation should begin at all and whether it should proceed when an error occurs.

The methods of this protocol accept either [`NSURL`](nsurl.md) or [`NSString`](nsstring.md) objects. The file manager always prefers methods that take an [`NSURL`](nsurl.md) object over those that take an [`NSString`](nsstring.md) object.

You should associate your delegate with a unique instance of the [`FileManager`](filemanager.md) class, as opposed to the shared instance.

## Topics

### Moving  an Item

- [`fileManager(_:shouldMoveItemAt:to:)`](filemanagerdelegate/filemanager(__shouldmoveitemat_to_)~b59ecd.md) — Asks the delegate if the file manager should move the specified item to the new URL.
- [`fileManager(_:shouldMoveItemAtPath:toPath:)`](filemanagerdelegate/filemanager(__shouldmoveitematpath_topath_)~20a937.md) — Asks the delegate if the file manager should move the specified item to the new path.
- [`fileManager(_:shouldProceedAfterError:movingItemAt:to:)`](filemanagerdelegate/filemanager(__shouldproceedaftererror_movingitemat_to_)~230d93.md) — Asks the delegate if the move operation should continue after an error occurs while moving the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:movingItemAtPath:toPath:)`](filemanagerdelegate/filemanager(__shouldproceedaftererror_movingitematpath_topath_)~e2afae.md) — Asks the delegate if the move operation should continue after an error occurs while moving the item at the specified path.

### Copying  an Item

- [`fileManager(_:shouldCopyItemAt:to:)`](filemanagerdelegate/filemanager(__shouldcopyitemat_to_)~677d41.md) — Asks the delegate if the file manager should copy the specified item to the new URL.
- [`fileManager(_:shouldCopyItemAtPath:toPath:)`](filemanagerdelegate/filemanager(__shouldcopyitematpath_topath_)~2e4d8d.md) — Asks the delegate if the file manager should copy the specified item to the new path.
- [`fileManager(_:shouldProceedAfterError:copyingItemAt:to:)`](filemanagerdelegate/filemanager(__shouldproceedaftererror_copyingitemat_to_)~c9316f.md) — Asks the delegate if the move operation should continue after an error occurs while copying the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:copyingItemAtPath:toPath:)`](filemanagerdelegate/filemanager(__shouldproceedaftererror_copyingitematpath_topath_)~2d858e.md) — Asks the delegate if the move operation should continue after an error occurs while copying the item at the specified path.

### Removing an Item

- [`fileManager(_:shouldRemoveItemAt:)`](filemanagerdelegate/filemanager(__shouldremoveitemat_)~89474a.md) — Asks the delegate whether the item at the specified URL should be deleted.
- [`fileManager(_:shouldRemoveItemAtPath:)`](filemanagerdelegate/filemanager(__shouldremoveitematpath_)~80bd72.md) — Asks the delegate whether the item at the specified path should be deleted.
- [`fileManager(_:shouldProceedAfterError:removingItemAt:)`](filemanagerdelegate/filemanager(__shouldproceedaftererror_removingitemat_)~f2c1fa.md) — Asks the delegate if the operation should continue after an error occurs while removing the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:removingItemAtPath:)`](filemanagerdelegate/filemanager(__shouldproceedaftererror_removingitematpath_)~de70e2.md) — Asks the delegate if the operation should continue after an error occurs while removing the item at the specified path.

### Linking an Item

- [`fileManager(_:shouldLinkItemAt:to:)`](filemanagerdelegate/filemanager(__shouldlinkitemat_to_)~221956.md) — Asks the delegate if a hard link should be created between the items at the two URLs.
- [`fileManager(_:shouldLinkItemAtPath:toPath:)`](filemanagerdelegate/filemanager(__shouldlinkitematpath_topath_)~d0e9b2.md) — Asks the delegate if a hard link should be created between the items at the two paths.
- [`fileManager(_:shouldProceedAfterError:linkingItemAt:to:)`](filemanagerdelegate/filemanager(__shouldproceedaftererror_linkingitemat_to_)~225b99.md) — Asks the delegate if the operation should continue after an error occurs while linking to the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:linkingItemAtPath:toPath:)`](filemanagerdelegate/filemanager(__shouldproceedaftererror_linkingitematpath_topath_)~28c1d4.md) — Asks the delegate if the operation should continue after an error occurs while linking to the item at the specified path.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### File system operations

- [Improving performance and stability when accessing the file system](improving-performance-and-stability-when-accessing-the-file-system.md) — Prevent data loss and app crashes by interacting with the file system in a coordinated, asynchronous manner and by avoiding unnecessary disk I/O.
- [Using the file system effectively](using-the-file-system-effectively.md) — Gain access to benefits like automatic backup or purging by using purpose-built directories provided by the system.
- [`FileManager`](filemanager.md) — A convenient interface to the contents of the file system, and the primary means of interacting with it.
- [About Apple File System](about-apple-file-system.md) — Use high-level APIs to get the most out of Apple File System.
