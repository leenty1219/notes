---
title: "FileWrapperDocumentWriter"
path: /documentation/swiftui/filewrapperdocumentwriter
url: https://developer.apple.com/documentation/swiftui/filewrapperdocumentwriter
kind: struct
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# FileWrapperDocumentWriter

*Structure*

A document writer that serializes a snapshot into a `FileWrapper`.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct FileWrapperDocumentWriter<Snapshot>
```

## Overview

The `makeFileWrapper` closure in [`init(_:makeFileWrapper:)`](filewrapperdocumentwriter/init(__makefilewrapper_)~76b0c5.md) turns the document’s snapshot into a `FileWrapper` that SwiftUI writes to disk. It receives the current snapshot and, when available, the `FileWrapper` from the document’s last read or write. For documents written as a single file, ignore `previous` and return a freshly built wrapper:

```swift
extension TextDocument: WritableDocument {
    func writer(
        configuration: sending WriteConfiguration
    ) -> sending FileWrapperDocumentWriter<String> {
        FileWrapperDocumentWriter(configuration) { snapshot, _ in
            FileWrapper(regularFileWithContents: Data(snapshot.utf8))
        }
    }

    // ...
}
```

## Topics

### Creating a writer

- [`init(_:makeFileWrapper:)`](filewrapperdocumentwriter/init(__makefilewrapper_)~76b0c5.md) — Creates a writer that converts a snapshot into a `FileWrapper`.
- [`FileWrapperDocumentWriter.WriteConfiguration`](filewrapperdocumentwriter/writeconfiguration.md)

## Relationships

### Conforms To

- [`DocumentWriter`](documentwriter.md) — A type that writes a document’s content to a file.

## See Also

### Reading and writing documents

- [`DocumentReadConfiguration`](documentreadconfiguration.md) — The context SwiftUI passes to [`reader(configuration:)`](readabledocument/reader(configuration_)~20ca24.md).
- [`DocumentWriteConfiguration`](documentwriteconfiguration.md) — The context SwiftUI passes to [`writer(configuration:)`](writabledocument/writer(configuration_)~0bb702.md).
- [`DocumentReader`](documentreader.md) — A type that reads a document’s content from a file.
- [`DocumentWriter`](documentwriter.md) — A type that writes a document’s content to a file.
- [`FileWrapperDocumentReader`](filewrapperdocumentreader.md) — A document reader that deserializes a `FileWrapper` into a snapshot.
