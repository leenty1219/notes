---
title: "DocumentCreationContext"
path: /documentation/swiftui/documentcreationcontext
url: https://developer.apple.com/documentation/swiftui/documentcreationcontext
kind: struct
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# DocumentCreationContext

*Structure*

Context about how a document was created.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct DocumentCreationContext
```

## Overview

SwiftUI passes this to the `makeDocument` closure of [`DocumentGroup`](documentgroup.md). Use [`creationSource`](documentcreationcontext/creationsource.md) to determine which [`NewDocumentButton`](newdocumentbutton.md) the person tapped and configure the document accordingly:

```swift
DocumentGroup { document in
    EditorView(document: document)
} makeDocument: { configuration, context in
    let document = NotesDocument()
    if context.creationSource == .checklist {
        document.template = .checklist
    }
    return document
}
```

## Topics

### Accessing creation properties

- [`creationSource`](documentcreationcontext/creationsource.md) — The source associated with the button that created this document.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Storing document data in a reference type instance

- [`Document`](document.md) — A document that supports both reading and writing.
- [`ReadableDocument`](readabledocument.md) — A document type that supports reading from file.
- [`WritableDocument`](writabledocument.md) — A document type that supports writing to file.
- [`URLDocumentConfiguration`](urldocumentconfiguration.md) — The configuration of an open document that stores its file URL, last modification date, and related metadata.
- [`DocumentBaseBox`](documentbasebox.md) — A Box that allows setting its Document base not requiring the caller to know the exact types of the box and its base.
