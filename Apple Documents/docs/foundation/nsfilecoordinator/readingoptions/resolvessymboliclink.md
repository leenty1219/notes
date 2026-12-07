---
title: "resolvesSymbolicLink"
path: /documentation/foundation/nsfilecoordinator/readingoptions/resolvessymboliclink
url: https://developer.apple.com/documentation/foundation/nsfilecoordinator/readingoptions/resolvessymboliclink
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resolvesSymbolicLink

*Type Property*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var resolvesSymbolicLink: NSFileCoordinator.ReadingOptions { get }
```

## Discussion

Specify this constant if you want an item that might be a symbolic link to resolve to the file pointed to by that link (instead of to the link itself). When you use this option, the system provides the resolved URL to the accessor block in place of the original URL.

> **Note**
>
>  This option cannot be used with the [`prepare(forReadingItemsAt:options:writingItemsAt:options:error:byAccessor:)`](../prepare(forreadingitemsat_options_writingitemsat_options_error_byaccessor_)~a34c59.md) method.

## See Also

### Constants

- [`withoutChanges`](withoutchanges.md)
- [`immediatelyAvailableMetadataOnly`](immediatelyavailablemetadataonly.md) — Specify this constant if you want to read an item’s metadata without triggering a download.
- [`forUploading`](foruploading.md) — Specify this content when reading an item for the purpose of uploading its contents.
