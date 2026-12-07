---
title: "init(importedContentType:importing:)"
path: /documentation/coretransferable/datarepresentation/init(importedcontenttype:importing:)
url: https://developer.apple.com/documentation/coretransferable/datarepresentation/init(importedcontenttype:importing:)
kind: init
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(importedContentType:importing:)

*Initializer*

Creates a representation that allows importing an item as binary data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(importedContentType: UTType, importing: @escaping @Sendable (Data) async throws -> Item)
```

## Parameters

- `importedContentType`: A uniform type identifier that best describes the item.
- `importing`: A closure that instantiates the item with given binary data

## See Also

### Creating a transfer representation

- [`init(contentType:exporting:importing:)`](init(contenttype_exporting_importing_)~41a908.md) — Creates a representation that allows transporting an item as binary data.
- [`init(exportedContentType:exporting:)`](init(exportedcontenttype_exporting_)~c0e6f5.md) — Creates a representation that allows exporting an item as binary data.
