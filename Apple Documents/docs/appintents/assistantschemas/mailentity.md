---
title: "AssistantSchemas.MailEntity"
path: /documentation/appintents/assistantschemas/mailentity
url: https://developer.apple.com/documentation/appintents/assistantschemas/mailentity
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.MailEntity

*Protocol*

Assistant schema conformance for app entities that describe email.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol MailEntity : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`account`](mailentity/account.md) — The app entity describes an email account. *(deprecated)*
- [`draft`](mailentity/draft.md) — The app entity describes an email draft. *(deprecated)*
- [`mailbox`](mailentity/mailbox.md) — The app entity describes an email mailbox. *(deprecated)*
- [`message`](mailentity/message.md) — The app entity describes an email message. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.EntitySchema`](../assistantschema/entityschema.md) *(deprecated)*
- [`AssistantSchemas.EntitySchema`](entityschema.md) *(deprecated)*
