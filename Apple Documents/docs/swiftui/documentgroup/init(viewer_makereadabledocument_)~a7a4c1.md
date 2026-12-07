---
title: "init(viewer:makeReadableDocument:)"
path: /documentation/swiftui/documentgroup/init(viewer:makereadabledocument:)
url: https://developer.apple.com/documentation/swiftui/documentgroup/init(viewer:makereadabledocument:)
kind: init
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# init(viewer:makeReadableDocument:)

*Initializer*

Creates a document group capable of opening and viewing read-only documents.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
nonisolated init(@ContentBuilder viewer: @escaping (Document) -> Content, makeReadableDocument: @escaping @MainActor (URLDocumentConfiguration, DocumentCreationContext) async throws -> Document)
```

## Parameters

- `viewer`: The viewing UI for the provided document.
- `makeReadableDocument`: A closure that creates the document instance. Throw `CancellationError` to indicate that document opening was cancelled.

## See Also

### Creating a document group

- [`init(allowCreating:editor:makeDocument:)`](init(allowcreating_editor_makedocument_)~60e7a1.md) — Creates a document group capable of creating, viewing, and editing documents.
- [`init(newDocument:editor:)`](init(newdocument_editor_)~799114.md) — Creates a document group for creating and editing file documents. *(deprecated)*
- [`init(viewing:viewer:)`](init(viewing_viewer_)~bb83a3.md) — Creates a document group capable of viewing file documents. *(deprecated)*
