---
title: "FileDocument"
path: /documentation/swiftui/filedocument
url: https://developer.apple.com/documentation/swiftui/filedocument
kind: protocol
module: SwiftUI
platforms: "iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# FileDocument

*Protocol*

A type that you use to serialize documents to and from file.

**Availability:** iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
@preconcurrency protocol FileDocument : Sendable
```

## Overview

To store a document as a value type — like a structure — create a type that conforms to the `FileDocument` protocol and implement the required methods and properties. Your implementation:

- Provides a list of the content types that the document can read from and write to by defining [`readableContentTypes`](filedocument/readablecontenttypes.md). If the list of content types that the document can write to is different from those that it reads from, you can optionally also define [`writableContentTypes`](filedocument/writablecontenttypes.md).
- Loads documents from file in the [`init(configuration:)`](filedocument/init(configuration_)~7890ba.md) initializer.
- Stores documents to file by serializing their content in the [`fileWrapper(configuration:)`](filedocument/filewrapper(configuration_)~2aa8a3.md) method.

> **Note**
>
> The `fileWrapper(configuration:)` method can either serialize the whole document into a single file, or use a document package — a directory `FileWrapper` — to store the document as a collection of files. With a package, you can improve performance by rewriting only the specific files that changed since the last save. For examples, see [`fileWrapper(configuration:)`](filedocument/filewrapper(configuration_)~2aa8a3.md).

Because `FileDocument` is a value type, SwiftUI automatically registers an undo action whenever your document’s value changes. You don’t need to call `UndoManager/registerUndo(withTarget:handler:)` yourself.

Ensure that types that conform to this protocol are `Sendable`. In particular, SwiftUI calls the protocol’s methods from different isolation domains. Don’t perform serialization and deserialization on `MainActor`.

> **Important**
>
> If you store your document as a reference type — like a class — use [`ReferenceFileDocument`](referencefiledocument.md) instead. Because SwiftUI can’t detect changes to a reference type’s properties on its own, you’re responsible for registering undo actions yourself.

## Topics

### Reading a document

- [`init(configuration:)`](filedocument/init(configuration_)~7890ba.md) — Creates a document and initializes it with the contents of a file. *(deprecated)*
- [`readableContentTypes`](filedocument/readablecontenttypes.md) — The file and data types that the document reads from. *(deprecated)*
- [`FileDocument.ReadConfiguration`](filedocument/readconfiguration.md) — The configuration for reading document contents. *(deprecated)*

### Writing a document

- [`fileWrapper(configuration:)`](filedocument/filewrapper(configuration_)~2aa8a3.md) — Serializes a document snapshot to a file wrapper. *(deprecated)*
- [`writableContentTypes`](filedocument/writablecontenttypes.md) — The file types that the document supports saving or exporting to. *(deprecated)*
- [`FileDocument.WriteConfiguration`](filedocument/writeconfiguration.md) — The configuration for writing document contents. *(deprecated)*

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Deprecated protocols

- [`ReferenceFileDocument`](referencefiledocument.md) — A type that you use to serialize reference type documents to and from file. *(deprecated)*
