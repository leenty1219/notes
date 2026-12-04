---
title: "FileDocumentConfiguration"
path: /documentation/swiftui/filedocumentconfiguration
url: https://developer.apple.com/documentation/swiftui/filedocumentconfiguration
kind: struct
module: SwiftUI
platforms: "iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# FileDocumentConfiguration

*Structure*

The properties of an open file document.

**Availability:** iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
struct FileDocumentConfiguration<Document> where Document : FileDocument
```

## Overview

You receive an instance of this structure when you create a [`DocumentGroup`](documentgroup.md) with a value file type. Use it to access the document in your viewer or editor.

## Topics

### Getting and setting the document

- [`document`](filedocumentconfiguration/document.md) — The current document model. *(deprecated)*
- [`$document`](filedocumentconfiguration/$document.md) *(deprecated)*

### Getting document properties

- [`fileURL`](filedocumentconfiguration/fileurl.md) — The URL of the open file document. *(deprecated)*
- [`isEditable`](filedocumentconfiguration/iseditable.md) — A Boolean that indicates whether you can edit the document. *(deprecated)*

### Instance Properties

- [`creationSource`](filedocumentconfiguration/creationsource.md) — The source associated with the button that created this document. *(deprecated)*

## See Also

### Deprecated structures

- [`FileDocumentReadConfiguration`](filedocumentreadconfiguration.md) — The configuration for reading file contents. *(deprecated)*
- [`FileDocumentWriteConfiguration`](filedocumentwriteconfiguration.md) — The configuration for serializing file contents. *(deprecated)*
- [`ReferenceFileDocumentConfiguration`](referencefiledocumentconfiguration.md) — The properties of an open reference file document. *(deprecated)*
