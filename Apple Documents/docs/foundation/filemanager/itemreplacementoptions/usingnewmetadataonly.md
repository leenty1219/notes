---
title: "usingNewMetadataOnly"
path: /documentation/foundation/filemanager/itemreplacementoptions/usingnewmetadataonly
url: https://developer.apple.com/documentation/foundation/filemanager/itemreplacementoptions/usingnewmetadataonly
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# usingNewMetadataOnly

*Type Property*

Only metadata from the new item is used, and metadata from the original item isn’t preserved (default).

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var usingNewMetadataOnly: FileManager.ItemReplacementOptions { get }
```

## See Also

### Using File Replacement Options

- [`init(rawValue:)`](init(rawvalue_)~856649.md) — Creates a value for a file replacement operation.
- [`withoutDeletingBackupItem`](withoutdeletingbackupitem.md) — The backup item remains in place after a successful replacement.
