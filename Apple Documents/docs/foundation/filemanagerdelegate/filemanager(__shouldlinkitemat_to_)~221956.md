---
title: "fileManager(_:shouldLinkItemAt:to:)"
path: /documentation/foundation/filemanagerdelegate/filemanager(_:shouldlinkitemat:to:)
url: https://developer.apple.com/documentation/foundation/filemanagerdelegate/filemanager(_:shouldlinkitemat:to:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileManager(_:shouldLinkItemAt:to:)

*Instance Method*

Asks the delegate if a hard link should be created between the items at the two URLs.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func fileManager(_ fileManager: FileManager, shouldLinkItemAt srcURL: URL, to dstURL: URL) -> Bool
```

## Parameters

- `fileManager`: The file manager object that is attempting to create the link.
- `srcURL`: The URL identifying the new hard link to be created.
- `dstURL`: The URL identifying the destination of the link.

## Return Value

[`true`](../../swift/true.md) if the link should be created or [`false`](../../swift/false.md) if it should not be created.

## Discussion

If the item specified by `destURL` is a directory, returning [`false`](../../swift/false.md) prevents links from being created to both the directory and its children.

This method performs the same task as the [`fileManager(_:shouldLinkItemAtPath:toPath:)`](filemanager(__shouldlinkitematpath_topath_)~d0e9b2.md) method and is preferred over that method in macOS 10.6 and later.

## See Also

### Related Documentation

- [`linkItem(at:to:)`](../filemanager/linkitem(at_to_)~36f196.md) — Creates a hard link between the items at the specified URLs.
- [`linkItem(atPath:toPath:)`](../filemanager/linkitem(atpath_topath_)~da1509.md) — Creates a hard link between the items at the specified paths.

### Linking an Item

- [`fileManager(_:shouldLinkItemAtPath:toPath:)`](filemanager(__shouldlinkitematpath_topath_)~d0e9b2.md) — Asks the delegate if a hard link should be created between the items at the two paths.
- [`fileManager(_:shouldProceedAfterError:linkingItemAt:to:)`](filemanager(__shouldproceedaftererror_linkingitemat_to_)~225b99.md) — Asks the delegate if the operation should continue after an error occurs while linking to the item at the specified URL.
- [`fileManager(_:shouldProceedAfterError:linkingItemAtPath:toPath:)`](filemanager(__shouldproceedaftererror_linkingitematpath_topath_)~28c1d4.md) — Asks the delegate if the operation should continue after an error occurs while linking to the item at the specified path.
