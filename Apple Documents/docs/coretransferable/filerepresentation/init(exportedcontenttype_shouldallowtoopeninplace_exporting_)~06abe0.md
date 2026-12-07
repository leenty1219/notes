---
title: "init(exportedContentType:shouldAllowToOpenInPlace:exporting:)"
path: /documentation/coretransferable/filerepresentation/init(exportedcontenttype:shouldallowtoopeninplace:exporting:)
url: https://developer.apple.com/documentation/coretransferable/filerepresentation/init(exportedcontenttype:shouldallowtoopeninplace:exporting:)
kind: init
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(exportedContentType:shouldAllowToOpenInPlace:exporting:)

*Initializer*

Creates a transfer representation for exporting transferable items as files.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(exportedContentType: UTType, shouldAllowToOpenInPlace: Bool = false, exporting: @escaping @Sendable (Item) async throws -> SentTransferredFile)
```

## Parameters

- `exportedContentType`: A uniform type identifier for the file `URL`, returned by the `exporting` closure.
- `shouldAllowToOpenInPlace`: A Boolean value that indicates whether the receiver can try to gain access to the original item on disk and can edit it. If `false`, the receiver only has access to a copy of the file made by the system.
- `exporting`: A closure that provides a file representation of the given item.

## See Also

### Creating a transfer representation

- [`init(contentType:shouldAttemptToOpenInPlace:exporting:importing:)`](init(contenttype_shouldattempttoopeninplace_exporting_importing_)~54b592.md) — Creates a transfer representation for importing and exporting transferable items as files.
- [`init(importedContentType:shouldAttemptToOpenInPlace:importing:)`](init(importedcontenttype_shouldattempttoopeninplace_importing_)~c1a401.md) — Creates a transfer representation for importing transferable items as files.
