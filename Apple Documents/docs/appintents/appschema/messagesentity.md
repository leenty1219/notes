---
title: "AppSchema.MessagesEntity"
path: /documentation/appintents/appschema/messagesentity
url: https://developer.apple.com/documentation/appintents/appschema/messagesentity
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.MessagesEntity

*Protocol*

Identifies entity schemas in the messages domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol MessagesEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`conversation`](messagesentity/conversation.md) — An entity schema for a conversation.
- [`customAttachment`](messagesentity/customattachment.md) — An entity schema for a custom attachment.
- [`message`](messagesentity/message.md) — An entity schema for a message.
- [`messagePerson`](messagesentity/messageperson.md) — An entity schema for a message person.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`conversation`](messagesentity/conversation.md) — An entity schema for a conversation.
- [`customAttachment`](messagesentity/customattachment.md) — An entity schema for a custom attachment.
- [`message`](messagesentity/message.md) — An entity schema for a message.
- [`messagePerson`](messagesentity/messageperson.md) — An entity schema for a message person.
