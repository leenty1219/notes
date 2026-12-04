---
title: "AppSchema.MailEntity"
path: /documentation/appintents/appschema/mailentity
url: https://developer.apple.com/documentation/appintents/appschema/mailentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.MailEntity

*Protocol*

Identifies entity schemas in the mail domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol MailEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`account`](mailentity/account.md) — An entity schema for an account.
- [`draft`](mailentity/draft.md) — An entity schema for a draft.
- [`mailbox`](mailentity/mailbox.md) — An entity schema for a mailbox.
- [`message`](mailentity/message.md) — An entity schema for a message.
- [`thread`](mailentity/thread.md) — An entity schema for a thread.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`account`](mailentity/account.md) — An entity schema for an account.
- [`draft`](mailentity/draft.md) — An entity schema for a draft.
- [`mailbox`](mailentity/mailbox.md) — An entity schema for a mailbox.
- [`message`](mailentity/message.md) — An entity schema for a message.
- [`thread`](mailentity/thread.md) — An entity schema for a thread.
