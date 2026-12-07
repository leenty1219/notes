---
title: "init(exportedContentType:exporting:)"
path: /documentation/coretransferable/datarepresentation/init(exportedcontenttype:exporting:)
url: https://developer.apple.com/documentation/coretransferable/datarepresentation/init(exportedcontenttype:exporting:)
kind: init
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(exportedContentType:exporting:)

*Initializer*

Creates a representation that allows exporting an item as binary data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(exportedContentType: UTType, exporting: @escaping @Sendable (Item) async throws -> Data)
```

## Parameters

- `exportedContentType`: A uniform type identifier that best describes the item.
- `exporting`: A closure that provides a data representation of the given item.

## See Also

### Creating a transfer representation

- [`init(contentType:exporting:importing:)`](init(contenttype_exporting_importing_)~41a908.md) — Creates a representation that allows transporting an item as binary data.
- [`init(importedContentType:importing:)`](init(importedcontenttype_importing_)~891710.md) — Creates a representation that allows importing an item as binary data.
