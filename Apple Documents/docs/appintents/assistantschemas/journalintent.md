---
title: "AssistantSchemas.JournalIntent"
path: /documentation/appintents/assistantschemas/journalintent
url: https://developer.apple.com/documentation/appintents/assistantschemas/journalintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.JournalIntent

*Protocol*

Assistant schema conformance for app intents that offer journaling functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol JournalIntent : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`createAudioEntry`](journalintent/createaudioentry.md) — The app intent conforms to the schema for creating a voice journal entry. *(deprecated)*
- [`createEntry`](journalintent/createentry.md) — The app intent conforms to the schema for creating a journal entry. *(deprecated)*
- [`deleteEntry`](journalintent/deleteentry.md) — The app intent conforms to the schema for deleting a journal entry. *(deprecated)*
- [`search`](journalintent/search.md) — The app intent conforms to the schema for searching in journal entries. *(deprecated)*
- [`updateEntry`](journalintent/updateentry.md) — The app intent conforms to the schema for updating a journal entry. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.IntentSchema`](../assistantschema/intentschema.md) *(deprecated)*
- [`AssistantSchemas.IntentSchema`](intentschema.md) *(deprecated)*
