---
title: "resizeDocuments"
path: /documentation/appintents/appschema/readerintent/resizedocuments
url: https://developer.apple.com/documentation/appintents/appschema/readerintent/resizedocuments
kind: property
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# resizeDocuments

*Instance Property*

An intent schema that resizes the documents to a particular width and height.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
var resizeDocuments: some AppSchemaIntent { get }
```

## Discussion

To make your app’s actions available to Apple Intelligence, conform your [`AppIntent`](../../appintent.md) to a schema that describes your action to the system. If your app’s functionality aligns with the `reader` domain and one of your app’s actions matches the `resizeDocuments` schema, you can generate the properties and protocol conformance the schema requires for your intent implementation with the `@AppIntent( .reader.resizeDocuments)` Swift macro. To make your app work with Siri, see [Apple Intelligence and Siri AI](../../apple-intelligence-and-siri-ai.md).

The following example shows an intent that conforms to the `resizeDocuments` schema:

```swift
@AppIntent(schema: .reader.resizeDocuments)
struct ReaderResizeDocumentsIntent {
    var documents: [<#ReaderDocumentEntity#>]
    var width: Double?
    var height: Double?

    func perform() async throws -> some IntentResult {
        <#code#>
    }
}
```

The schema supports the following system experiences:

- Shortcuts

For more information about the App Intents framework and the experiences it supports, see [Getting started with the App Intents framework](../../getting-started-with-the-app-intents-framework.md).

## See Also

### Actions

- [`deletePages`](deletepages.md) — An intent schema that deletes the specified pages.
- [`enhanceDocuments`](enhancedocuments.md) — An intent schema that enhances the documents.
- [`insertPages`](insertpages.md) — An intent schema that inserts pages from the specified files.
- [`openDocument`](opendocument.md) — An intent schema that opens the specified files in the reader.
- [`openPage`](openpage.md) — An intent schema that opens the app to the specified document page.
- [`rotateDocuments`](rotatedocuments.md) — An intent schema that rotates the documents in the specified direction.
- [`rotatePages`](rotatepages.md) — An intent schema that rotates the pages in the specified direction.
- [`searchDocuments`](searchdocuments.md) — An intent schema that searches for text in the documents.
- [`AppSchema.ReaderIntent`](../readerintent.md) — Identifies intent schemas in the reader domain.
