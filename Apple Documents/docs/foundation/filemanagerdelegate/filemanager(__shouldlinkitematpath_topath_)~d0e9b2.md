---
title: "fileManager(_:shouldLinkItemAtPath:toPath:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldlinkitematpath:topath:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldlinkitematpath:topath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldLinkItemAtPath:toPath:)

*Instance Method*

Asks the delegate if a hard link should be created between the items at the two paths.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldLinkItemAtPath srcPath: String, toPath dstPath: String) -> Bool
```

## Parameters

- `fileManager`: The file manager object that is attempting to create the link.
- `srcPath`: The path or a file or directory that `fileManager` is about to attempt to link.
- `dstPath`: The path or a file or directory to which `fileManager` is about to attempt to link.

## Return Value

[`true`](../../swift/true.md) if the operation should proceed, otherwise [`false`](../../swift/false.md).

## Discussion

If the item specified by `destURL` is a directory, returning [`false`](../../swift/false.md) prevents links from being created to both the directory and its children.

This method performs the same task as the [`fileManager(_:shouldLinkItemAt:to:)`](filemanager(__shouldlinkitemat_to_)~221956.md) method, which is preferred over this method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`linkItem(at:to:)`](../filemanager/linkitem(at_to_)~36f196.md) — Creates a hard link between the items at the specified URLs.
- [`linkItem(atPath:toPath:)`](../filemanager/linkitem(atpath_topath_)~da1509.md) — Creates a hard link between the items at the specified paths.

### Linking an Item

- [`fileManager(_:shouldLinkItemAt:to:)`](filemanager(__shouldlinkitemat_to_)~221956.md) — Asks the delegate if a hard link should be created between the items at the two URLs.
- [`fileManager(_:shouldProceedAfterError:linkingItemAt:to:)`](filemanager(__shouldproceedaftererror_linkingitemat_to_)~225b99.md) — Asks the delegate if the operation should continue after an error occurs while linking to the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:linkingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_linkingitematpath_topath_)~28c1d4.md) — Asks the delegate if the operation should continue after an error occurs while linking to the item at the specified path.
