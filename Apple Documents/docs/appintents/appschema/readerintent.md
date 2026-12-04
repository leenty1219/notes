---
title: "AppSchema.ReaderIntent"
path: /documentation/appintents/appschema/readerintent
url: https://developer.apple.com/documentation/appintents/appschema/readerintent
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.ReaderIntent

*Protocol*

Identifies intent schemas in the reader domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol ReaderIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`deletePages`](readerintent/deletepages.md) — An intent schema that deletes the specified pages.
- [`enhanceDocuments`](readerintent/enhancedocuments.md) — An intent schema that enhances the documents.
- [`insertPages`](readerintent/insertpages.md) — An intent schema that inserts pages from the specified files.
- [`openDocument`](readerintent/opendocument.md) — An intent schema that opens the specified files in the reader.
- [`openPage`](readerintent/openpage.md) — An intent schema that opens the app to the specified document page.
- [`resizeDocuments`](readerintent/resizedocuments.md) — An intent schema that resizes the documents to a particular width and height.
- [`rotateDocuments`](readerintent/rotatedocuments.md) — An intent schema that rotates the documents in the specified direction.
- [`rotatePages`](readerintent/rotatepages.md) — An intent schema that rotates the pages in the specified direction.
- [`searchDocuments`](readerintent/searchdocuments.md) — An intent schema that searches for text in the documents.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)

## See Also

### Actions

- [`deletePages`](readerintent/deletepages.md) — An intent schema that deletes the specified pages.
- [`enhanceDocuments`](readerintent/enhancedocuments.md) — An intent schema that enhances the documents.
- [`insertPages`](readerintent/insertpages.md) — An intent schema that inserts pages from the specified files.
- [`openDocument`](readerintent/opendocument.md) — An intent schema that opens the specified files in the reader.
- [`openPage`](readerintent/openpage.md) — An intent schema that opens the app to the specified document page.
- [`resizeDocuments`](readerintent/resizedocuments.md) — An intent schema that resizes the documents to a particular width and height.
- [`rotateDocuments`](readerintent/rotatedocuments.md) — An intent schema that rotates the documents in the specified direction.
- [`rotatePages`](readerintent/rotatepages.md) — An intent schema that rotates the pages in the specified direction.
- [`searchDocuments`](readerintent/searchdocuments.md) — An intent schema that searches for text in the documents.
