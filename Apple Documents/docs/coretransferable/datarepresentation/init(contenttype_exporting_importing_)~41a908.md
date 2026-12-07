---
title: "init(contentType:exporting:importing:)"
path: /documentation/coretransferable/datarepresentation/init(contenttype:exporting:importing:)
url: https://developer.apple.com/documentation/coretransferable/datarepresentation/init(contenttype:exporting:importing:)
kind: init
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(contentType:exporting:importing:)

*Initializer*

Creates a representation that allows transporting an item as binary data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(contentType: UTType, exporting: @escaping @Sendable (Item) async throws -> Data, importing: @escaping @Sendable (Data) async throws -> Item)
```

## Parameters

- `contentType`: A uniform type identifier that best describes the item.
- `exporting`: A closure that provides a data representation of the given item.
- `importing`: A closure that instantiates the item with given binary data.

## See Also

### Creating a transfer representation

- [`init(importedContentType:importing:)`](init(importedcontenttype_importing_)~891710.md) — Creates a representation that allows importing an item as binary data.
- [`init(exportedContentType:exporting:)`](init(exportedcontenttype_exporting_)~c0e6f5.md) — Creates a representation that allows exporting an item as binary data.
