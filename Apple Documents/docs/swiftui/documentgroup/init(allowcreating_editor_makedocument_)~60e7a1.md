---
title: "init(allowCreating:editor:makeDocument:)"
path: /documentation/swiftui/documentgroup/init(allowcreating:editor:makedocument:)
url: https://developer.apple.com/documentation/swiftui/documentgroup/init(allowcreating:editor:makedocument:)
kind: init
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# init(allowCreating:editor:makeDocument:)

*Initializer*

Creates a document group capable of creating, viewing, and editing documents.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
nonisolated init(allowCreating: Bool = true, @ContentBuilder editor: @escaping (Document) -> Content, makeDocument: @escaping @MainActor (URLDocumentConfiguration, DocumentCreationContext) async throws -> Document)
```

## Parameters

- `allowCreating`: Whether the document group supports creating new documents in addition to opening and editing existing ones.
- `editor`: The editing UI for the provided document.
- `makeDocument`: A closure that creates the document instance. Throw `CancellationError` to indicate that document creation was cancelled.

## See Also

### Creating a document group

- [`init(viewer:makeReadableDocument:)`](init(viewer_makereadabledocument_)~a7a4c1.md) — Creates a document group capable of opening and viewing read-only documents.
- [`init(newDocument:editor:)`](init(newdocument_editor_)~799114.md) — Creates a document group for creating and editing file documents. *(deprecated)*
- [`init(viewing:viewer:)`](init(viewing_viewer_)~bb83a3.md) — Creates a document group capable of viewing file documents. *(deprecated)*
