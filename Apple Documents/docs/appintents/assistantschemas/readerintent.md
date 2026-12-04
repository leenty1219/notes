---
title: "AssistantSchemas.ReaderIntent"
path: /documentation/appintents/assistantschemas/readerintent
url: https://developer.apple.com/documentation/appintents/assistantschemas/readerintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.ReaderIntent

*Protocol*

Assistant schema conformance for app intents that offer document viewing and editing functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol ReaderIntent : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`deletePages`](readerintent/deletepages.md) — The app intent conforms to the schema for deleting a page. *(deprecated)*
- [`enhanceDocuments`](readerintent/enhancedocuments.md) — The app intent conforms to the schema for enhancing a document. *(deprecated)*
- [`insertPages`](readerintent/insertpages.md) — The app intent conforms to the schema for inserting a page. *(deprecated)*
- [`openDocument`](readerintent/opendocument.md) — The app intent conforms to the schema for opening a text document. *(deprecated)*
- [`openPage`](readerintent/openpage.md) — The app intent conforms to the schema for opening a document. *(deprecated)*
- [`resizeDocuments`](readerintent/resizedocuments.md) — The app intent conforms to the schema for resizing a document. *(deprecated)*
- [`rotateDocuments`](readerintent/rotatedocuments.md) — The app intent conforms to the schema for rotating a document. *(deprecated)*
- [`rotatePages`](readerintent/rotatepages.md) — The app intent conforms to the schema for rotating a page. *(deprecated)*
- [`searchDocuments`](readerintent/searchdocuments.md) — The app intent conforms to the schema for searching in a document. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.IntentSchema`](../assistantschema/intentschema.md) *(deprecated)*
- [`AssistantSchemas.IntentSchema`](intentschema.md) *(deprecated)*
