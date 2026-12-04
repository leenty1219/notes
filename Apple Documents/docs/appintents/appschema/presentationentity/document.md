---
title: "document"
path: /documentation/appintents/appschema/presentationentity/document
url: https://developer.apple.com/documentation/appintents/appschema/presentationentity/document
kind: property
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# document

*Instance Property*

An entity schema for a document.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
var document: some AppSchemaEntity { get }
```

## Discussion

To make your app’s content available to Apple Intelligence, conform your [`AppEntity`](../../appentity.md) to a schema that describes your content to the system. If your app’s functionality aligns with the `presentation` domain and its content matches the `document` schema, you can generate the properties and protocol conformance the schema requires for your app entity implementation with the `@AppEntity( .presentation.document)` Swift macro. To make your app work with Siri, see [Apple Intelligence and Siri AI](../../apple-intelligence-and-siri-ai.md).

The following example shows an app entity that conforms to the `document` schema:

```swift
@AppEntity(schema: .presentation.document)
struct PresentationEntity {
    // MARK: Static

    static let defaultQuery = PresentationEntityQuery()

    // MARK: Properties

    let id: <#Identifiable.ID#>

    var name: String

    var displayRepresentation: DisplayRepresentation {
        <#DisplayRepresentation#>
    }

    // MARK: Query

    struct PresentationEntityQuery: EntityQuery {
        func entities(for identifiers: [PresentationEntity.ID]) async throws -> [PresentationEntity] {
            <#code#>
        }
    }
}
```

The schema supports the following system experiences:

- Shortcuts

For more information about the App Intents framework and the experiences it supports, see [Getting started with the App Intents framework](../../getting-started-with-the-app-intents-framework.md).

## See Also

### Content and parameter types

- [`slide`](slide.md) — An entity schema for a slide.
- [`template`](template.md) — An entity schema for a template.
- [`AppSchema.PresentationEntity`](../presentationentity.md) — Identifies entity schemas in the presentation domain.
