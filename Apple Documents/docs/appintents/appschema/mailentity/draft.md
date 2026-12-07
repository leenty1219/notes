---
title: "draft"
path: /documentation/appintents/appschema/mailentity/draft
url: https://developer.apple.com/documentation/appintents/appschema/mailentity/draft
kind: property
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# draft

*Instance Property*

An entity schema for a draft.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
var draft: some AppSchemaEntity { get }
```

## Mentioned in

- [Making actions and content discoverable by Apple Intelligence](../../making-actions-and-content-discoverable-by-apple-intelligence.md)

## Discussion

To make your app’s content available to Apple Intelligence, conform your [`AppEntity`](../../appentity.md) to a schema that describes your content to the system. If your app’s functionality aligns with the `mail` domain and its content matches the `draft` schema, you can generate the properties and protocol conformance the schema requires for your app entity implementation with the `@AppEntity( .mail.draft)` Swift macro. To make your app work with Siri, see [Apple Intelligence and Siri AI](../../apple-intelligence-and-siri-ai.md).

The following example shows an app entity that conforms to the `draft` schema:

```swift
@AppEntity(schema: .mail.draft)
struct MailDraftEntity {
    // MARK: Static

    static let defaultQuery = MailDraftEntityQuery()

    // MARK: Properties

    let id: <#Identifiable.ID#>

    var to: [IntentPerson]
    var cc: [IntentPerson]
    var bcc: [IntentPerson]
    var subject: String?
    var body: AttributedString?
    var attachments: [IntentFile]
    var account: <#MailAccountEntity#>

    var displayRepresentation: DisplayRepresentation {
        <#DisplayRepresentation#>
    }

    // MARK: Query

    struct MailDraftEntityQuery: EntityQuery {
        func entities(for identifiers: [MailDraftEntity.ID]) async throws -> [MailDraftEntity] {
            <#code#>
        }
    }
}
```

The schema supports the following system experiences:

- Siri
- Shortcuts

For more information about the App Intents framework and the experiences it supports, see [Getting started with the App Intents framework](../../getting-started-with-the-app-intents-framework.md).

## See Also

### Content and parameter types

- [`account`](account.md) — An entity schema for an account.
- [`mailbox`](mailbox.md) — An entity schema for a mailbox.
- [`message`](message.md) — An entity schema for a message.
- [`thread`](thread.md) — An entity schema for a thread.
- [`AppSchema.MailEntity`](../mailentity.md) — Identifies entity schemas in the mail domain.
