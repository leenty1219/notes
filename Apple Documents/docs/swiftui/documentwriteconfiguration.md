---
title: "DocumentWriteConfiguration"
path: /documentation/swiftui/documentwriteconfiguration
url: https://developer.apple.com/documentation/swiftui/documentwriteconfiguration
kind: struct
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# DocumentWriteConfiguration

*Structure*

The context SwiftUI passes to [`writer(configuration:)`](writabledocument/writer(configuration_)~0bb702.md).

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct DocumentWriteConfiguration
```

## Overview

Contains the [`contentType`](documentwriteconfiguration/contenttype.md) of the file being written (one of the document’s [`writableContentTypes`](writabledocument/writablecontenttypes.md)). Use it to choose the correct serialization strategy when a document supports exporting to multiple formats.

Access this type through the [`WritableDocument.WriteConfiguration`](writabledocument/writeconfiguration.md) typealias.

## Topics

### Accessing write properties

- [`contentType`](documentwriteconfiguration/contenttype.md) — The content type of the file being written.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.

## See Also

### Reading and writing documents

- [`DocumentReadConfiguration`](documentreadconfiguration.md) — The context SwiftUI passes to [`reader(configuration:)`](readabledocument/reader(configuration_)~20ca24.md).
- [`DocumentReader`](documentreader.md) — A type that reads a document’s content from a file.
- [`DocumentWriter`](documentwriter.md) — A type that writes a document’s content to a file.
- [`FileWrapperDocumentReader`](filewrapperdocumentreader.md) — A document reader that deserializes a `FileWrapper` into a snapshot.
- [`FileWrapperDocumentWriter`](filewrapperdocumentwriter.md) — A document writer that serializes a snapshot into a `FileWrapper`.
