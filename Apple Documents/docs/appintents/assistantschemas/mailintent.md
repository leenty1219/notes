---
title: "AssistantSchemas.MailIntent"
path: /documentation/appintents/assistantschemas/mailintent
url: https://developer.apple.com/documentation/appintents/assistantschemas/mailintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.MailIntent

*Protocol*

Assistant schema conformance for app intents that offer email functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol MailIntent : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`archiveMail`](mailintent/archivemail.md) — The app intent conforms to the schema for archiving an email message. *(deprecated)*
- [`createDraft`](mailintent/createdraft.md) — The app intent conforms to the schema for creating an email draft. *(deprecated)*
- [`deleteDraft`](mailintent/deletedraft.md) — The app intent conforms to the schema for deleting an email draft. *(deprecated)*
- [`deleteMail`](mailintent/deletemail.md) — The app intent conforms to the schema for deleting email messages. *(deprecated)*
- [`forwardMail`](mailintent/forwardmail.md) — The app intent conforms to the schema for forwarding an email message. *(deprecated)*
- [`replyMail`](mailintent/replymail.md) — The app intent conforms to the schema for replying to an email message. *(deprecated)*
- [`saveDraft`](mailintent/savedraft.md) — The app intent conforms to the schema for saving an email draft. *(deprecated)*
- [`sendDraft`](mailintent/senddraft.md) — The app intent conforms to the schema for sending an email draft. *(deprecated)*
- [`updateDraft`](mailintent/updatedraft.md) — The app intent conforms to the schema for updating an email draft. *(deprecated)*
- [`updateMail`](mailintent/updatemail.md) — The app intent conforms to the schema for updating email messages. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.IntentSchema`](../assistantschema/intentschema.md) *(deprecated)*
- [`AssistantSchemas.IntentSchema`](intentschema.md) *(deprecated)*
