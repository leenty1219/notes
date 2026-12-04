---
title: "AppSchema.MessagesIntent"
path: /documentation/appintents/appschema/messagesintent
url: https://developer.apple.com/documentation/appintents/appschema/messagesintent
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.MessagesIntent

*Protocol*

Identifies intent schemas in the messages domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol MessagesIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`draftMessage`](messagesintent/draftmessage.md) — An intent schema that opens app to start or continue composing a message via touch.
- [`editSentMessage`](messagesintent/editsentmessage.md) — An intent schema that edits an already sent message with new content.
- [`sendMessage`](messagesintent/sendmessage.md) — An intent schema that sends a message with the associated parameters.
- [`setMessageReadStatus`](messagesintent/setmessagereadstatus.md) — An intent schema that changes the message read status to a given value.
- [`unsendMessage`](messagesintent/unsendmessage.md) — An intent schema that unsends a sent message.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)

## See Also

### Actions

- [`draftMessage`](messagesintent/draftmessage.md) — An intent schema that opens app to start or continue composing a message via touch.
- [`editSentMessage`](messagesintent/editsentmessage.md) — An intent schema that edits an already sent message with new content.
- [`sendMessage`](messagesintent/sendmessage.md) — An intent schema that sends a message with the associated parameters.
- [`setMessageReadStatus`](messagesintent/setmessagereadstatus.md) — An intent schema that changes the message read status to a given value.
- [`unsendMessage`](messagesintent/unsendmessage.md) — An intent schema that unsends a sent message.
