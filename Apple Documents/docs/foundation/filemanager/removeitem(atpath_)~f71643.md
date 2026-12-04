---
title: "removeItem(atPath:)"
path: /documentation/foundation/filemanager/removeitem(atpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/removeitem(atpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeItem(atPath:)

*Instance Method*

Removes the file or directory at the specified path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeItem(atPath path: String) throws
```

## Parameters

- `path`: A path string indicating the file or directory to remove. If the path specifies a directory, the contents of that directory are recursively removed. You may specify `nil` for this parameter in Objective-C.

## Discussion

Prior to removing each item, the file manager asks its delegate if it should actually do so. It does this by calling the [`fileManager(_:shouldRemoveItemAt:)`](../filemanagerdelegate/filemanager(__shouldremoveitemat_)~89474a.md) method; if that method is not implemented (or the process is running in OS X 10.5 or earlier) it calls the [`fileManager(_:shouldRemoveItemAtPath:)`](../filemanagerdelegate/filemanager(__shouldremoveitematpath_)~80bd72.md) method instead. If the delegate method returns [`true`](../../swift/true.md), or if the delegate does not implement the appropriate methods, the file manager proceeds to remove the file or directory. If there is an error removing an item, the file manager may also call the delegate’s [`fileManager(_:shouldProceedAfterError:removingItemAt:)`](../filemanagerdelegate/filemanager(__shouldproceedaftererror_removingitemat_)~f2c1fa.md) or [`fileManager(_:shouldProceedAfterError:removingItemAtPath:)`](../filemanagerdelegate/filemanager(__shouldproceedaftererror_removingitematpath_)~de70e2.md) method to determine how to proceed.

Removing an item also removes all old versions of that item, invalidating any URLs returned by the [`url(forPublishingUbiquitousItemAt:expiration:)`](url(forpublishingubiquitousitemat_expiration_)~0a9e45.md) method to old versions.

## See Also

### Creating and deleting items

- [`createDirectory(at:withIntermediateDirectories:attributes:)`](createdirectory(at_withintermediatedirectories_attributes_)~7f580d.md) — Creates a directory with the given attributes at the specified URL.
- [`createDirectory(atPath:withIntermediateDirectories:attributes:)`](createdirectory(atpath_withintermediatedirectories_attributes_)~6f2a56.md) — Creates a directory with given attributes at the specified path.
- [`createFile(atPath:contents:attributes:)`](createfile(atpath_contents_attributes_)~51eff2.md) — Creates a file with the specified content and attributes at the given location.
- [`removeItem(at:)`](removeitem(at_)~0838bf.md) — Removes the file or directory at the specified URL.
- [`trashItem(at:resultingItemURL:)`](trashitem(at_resultingitemurl_)~9760f3.md) — Moves an item to the trash.
