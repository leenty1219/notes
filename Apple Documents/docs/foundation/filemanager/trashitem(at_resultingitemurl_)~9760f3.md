---
title: "trashItem(at:resultingItemURL:)"
path: /documentation/foundation/filemanager/trashitem(at:resultingitemurl:)
url: https://developer.apple.com/documentation/foundation/filemanager/trashitem(at:resultingitemurl:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+"
---

# trashItem(at:resultingItemURL:)

*Instance Method*

Moves an item to the trash.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+

```swift
func trashItem(at url: URL, resultingItemURL outResultingURL: AutoreleasingUnsafeMutablePointer<NSURL?>?) throws
```

## Parameters

- `url`: The item to move to the trash.
- `outResultingURL`: On input, a pointer to a URL object. On output, this pointer is set to the item’s location in the trash. The actual name of the item may be changed when moving it to the trash, so use this URL to access it. You may specify `nil` for this parameter if you do not want the information.

## See Also

### Creating and deleting items

- [`createDirectory(at:withIntermediateDirectories:attributes:)`](createdirectory(at_withintermediatedirectories_attributes_)~7f580d.md) — Creates a directory with the given attributes at the specified URL.
- [`createDirectory(atPath:withIntermediateDirectories:attributes:)`](createdirectory(atpath_withintermediatedirectories_attributes_)~6f2a56.md) — Creates a directory with given attributes at the specified path.
- [`createFile(atPath:contents:attributes:)`](createfile(atpath_contents_attributes_)~51eff2.md) — Creates a file with the specified content and attributes at the given location.
- [`removeItem(at:)`](removeitem(at_)~0838bf.md) — Removes the file or directory at the specified URL.
- [`removeItem(atPath:)`](removeitem(atpath_)~f71643.md) — Removes the file or directory at the specified path.
