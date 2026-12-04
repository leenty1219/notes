---
title: "DocumentReader"
path: /documentation/swiftui/documentreader
url: https://developer.apple.com/documentation/swiftui/documentreader
kind: protocol
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# DocumentReader

*Protocol*

A type that reads a document’s content from a file.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol DocumentReader<Snapshot>
```

## Overview

SwiftUI calls your document’s [`reader(configuration:)`](readabledocument/reader(configuration_)~20ca24.md) method to obtain a `DocumentReader`, then invokes [`read(from:progress:)`](documentreader/read(from_progress_)~cc355d.md) in the background with coordinated file access. The returned snapshot is delivered to [`apply(snapshot:previous:)`](readabledocument/apply(snapshot_previous_)~ffdb6c.md) on the main actor.

Use [`FileWrapperDocumentReader`](filewrapperdocumentreader.md) for cases that don’t require custom file read logic. Implement a `DocumentReader` when you need direct URL access for frameworks like Core Graphics, AVFoundation, or PDFKit:

```swift
struct ImageReader: DocumentReader {
    @concurrent
    func read(from source: URL, progress: consuming Subprogress)
        async throws -> sending CGImage {
        guard let provider =
            CGDataProvider(url: source as CFURL),
              let image = CGImage(
                  jpegDataProviderSource: provider,
                  decode: nil, shouldInterpolate: true,
                  intent: .defaultIntent
              ) else {
            throw CocoaError(.fileReadCorruptFile)
        }
        return image
    }
}
```

SwiftUI provides the document’s file URL as the reader’s source.

## Topics

### Reading a document

- [`read(from:progress:)`](documentreader/read(from_progress_)~cc355d.md) — Reads the document’s content from disk.
- [`Snapshot`](documentreader/snapshot.md) — The type representing the document’s content after reading.
- [`Source`](documentreader/source.md) — The type of the source location to read from.

## Relationships

### Conforming Types

- [`FileWrapperDocumentReader`](filewrapperdocumentreader.md) — A document reader that deserializes a `FileWrapper` into a snapshot.

## See Also

### Reading and writing documents

- [`DocumentReadConfiguration`](documentreadconfiguration.md) — The context SwiftUI passes to [`reader(configuration:)`](readabledocument/reader(configuration_)~20ca24.md).
- [`DocumentWriteConfiguration`](documentwriteconfiguration.md) — The context SwiftUI passes to [`writer(configuration:)`](writabledocument/writer(configuration_)~0bb702.md).
- [`DocumentWriter`](documentwriter.md) — A type that writes a document’s content to a file.
- [`FileWrapperDocumentReader`](filewrapperdocumentreader.md) — A document reader that deserializes a `FileWrapper` into a snapshot.
- [`FileWrapperDocumentWriter`](filewrapperdocumentwriter.md) — A document writer that serializes a snapshot into a `FileWrapper`.
