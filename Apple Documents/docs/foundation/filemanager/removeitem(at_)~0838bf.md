---
title: "removeItem(at:)"
path: /documentation/foundation/filemanager/removeitem(at:)
url: https://developer.apple.com/documentation/foundation/filemanager/removeitem(at:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeItem(at:)

*Instance Method*

Removes the file or directory at the specified URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeItem(at URL: URL) throws
```

## Parameters

- `URL`: A file URL specifying the file or directory to remove. If the URL specifies a directory, the contents of that directory are recursively removed. You may specify `nil` for this parameter in Objective-C.

## Discussion

Prior to removing each item, the file manager asks its delegate if it should actually do so. It does this by calling the [`fileManager(_:shouldRemoveItemAt:)`](../filemanagerdelegate/filemanager(__shouldremoveitemat_)~89474a.md) method; if that method is not implemented (or the process is running in OS X 10.5 or earlier) it calls the [`fileManager(_:shouldRemoveItemAtPath:)`](../filemanagerdelegate/filemanager(__shouldremoveitematpath_)~80bd72.md) method instead. If the delegate method returns [`true`](../../swift/true.md), or if the delegate does not implement the appropriate methods, the file manager proceeds to remove the file or directory. If there is an error removing an item, the file manager may also call the delegate’s [`fileManager(_:shouldProceedAfterError:removingItemAt:)`](../filemanagerdelegate/filemanager(__shouldproceedaftererror_removingitemat_)~f2c1fa.md) or [`fileManager(_:shouldProceedAfterError:removingItemAtPath:)`](../filemanagerdelegate/filemanager(__shouldproceedaftererror_removingitematpath_)~de70e2.md) method to determine how to proceed.

Removing an item also removes all old versions of that item, invalidating any URLs returned by the [`url(forPublishingUbiquitousItemAt:expiration:)`](url(forpublishingubiquitousitemat_expiration_)~0a9e45.md) method to old versions.

## See Also

### Creating and deleting items

- [`createDirectory(at:withIntermediateDirectories:attributes:)`](createdirectory(at_withintermediatedirectories_attributes_)~7f580d.md) — Creates a directory with the given attributes at the specified URL.
- [`createDirectory(atPath:withIntermediateDirectories:attributes:)`](createdirectory(atpath_withintermediatedirectories_attributes_)~6f2a56.md) — Creates a directory with given attributes at the specified path.
- [`createFile(atPath:contents:attributes:)`](createfile(atpath_contents_attributes_)~51eff2.md) — Creates a file with the specified content and attributes at the given location.
- [`removeItem(atPath:)`](removeitem(atpath_)~f71643.md) — Removes the file or directory at the specified path.
- [`trashItem(at:resultingItemURL:)`](trashitem(at_resultingitemurl_)~9760f3.md) — Moves an item to the trash.
