---
title: "withoutChanges"
path: /documentation/foundation/nsfilecoordinator/readingoptions/withoutchanges
url: https://developer.apple.com/documentation/foundation/nsfilecoordinator/readingoptions/withoutchanges
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# withoutChanges

*Type Property*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var withoutChanges: NSFileCoordinator.ReadingOptions { get }
```

## Discussion

Specify this constant if your code does not need other objects to save changes first. If you do *not* specify this constant, the [`savePresentedItemChanges(completionHandler:)`](../../nsfilepresenter/savepresenteditemchanges(completionhandler_)~a270ba.md) method of relevant file presenters is called before your code reads the item.

## See Also

### Constants

- [`resolvesSymbolicLink`](resolvessymboliclink.md)
- [`immediatelyAvailableMetadataOnly`](immediatelyavailablemetadataonly.md) — Specify this constant if you want to read an item’s metadata without triggering a download.
- [`forUploading`](foruploading.md) — Specify this content when reading an item for the purpose of uploading its contents.
