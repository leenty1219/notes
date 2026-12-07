---
title: "withoutDeletingBackupItem"
path: /documentation/foundation/filemanager/itemreplacementoptions/withoutdeletingbackupitem
url: https://developer.apple.com/documentation/foundation/filemanager/itemreplacementoptions/withoutdeletingbackupitem
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# withoutDeletingBackupItem

*Type Property*

The backup item remains in place after a successful replacement.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var withoutDeletingBackupItem: FileManager.ItemReplacementOptions { get }
```

## See Also

### Using File Replacement Options

- [`init(rawValue:)`](init(rawvalue_)~856649.md) — Creates a value for a file replacement operation.
- [`usingNewMetadataOnly`](usingnewmetadataonly.md) — Only metadata from the new item is used, and metadata from the original item isn’t preserved (default).
