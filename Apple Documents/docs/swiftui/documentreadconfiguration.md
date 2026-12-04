---
title: "DocumentReadConfiguration"
path: /documentation/swiftui/documentreadconfiguration
url: https://developer.apple.com/documentation/swiftui/documentreadconfiguration
kind: struct
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# DocumentReadConfiguration

*Structure*

The context SwiftUI passes to [`reader(configuration:)`](readabledocument/reader(configuration_)~20ca24.md).

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct DocumentReadConfiguration
```

## Overview

Contains the [`contentType`](documentreadconfiguration/contenttype.md) of the file being read (one of the document’s [`readableContentTypes`](readabledocument/readablecontenttypes.md)). Use it to choose the correct deserialization strategy when a document supports multiple formats.

Access this type through the [`ReadableDocument.ReadConfiguration`](readabledocument/readconfiguration.md) typealias.

## Topics

### Accessing read properties

- [`contentType`](documentreadconfiguration/contenttype.md) — The content type of the file being read.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Reading and writing documents

- [`DocumentWriteConfiguration`](documentwriteconfiguration.md) — The context SwiftUI passes to [`writer(configuration:)`](writabledocument/writer(configuration_)~0bb702.md).
- [`DocumentReader`](documentreader.md) — A type that reads a document’s content from a file.
- [`DocumentWriter`](documentwriter.md) — A type that writes a document’s content to a file.
- [`FileWrapperDocumentReader`](filewrapperdocumentreader.md) — A document reader that deserializes a `FileWrapper` into a snapshot.
- [`FileWrapperDocumentWriter`](filewrapperdocumentwriter.md) — A document writer that serializes a snapshot into a `FileWrapper`.
