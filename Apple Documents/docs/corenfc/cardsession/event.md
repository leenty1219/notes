---
title: "CardSession.Event"
path: /documentation/corenfc/cardsession/event
url: https://developer.apple.com/documentation/corenfc/cardsession/event
kind: enum
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# CardSession.Event

*Enumeration*

A type that enumerates events produced by a card session.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
enum Event
```

## Topics

### Events

- [`CardSession.Event.sessionStarted`](event/sessionstarted.md) — The card session successfully started.
- [`CardSession.Event.readerDetected`](event/readerdetected.md) — The session detected the RF field of an external NFC reader.
- [`CardSession.Event.received(_:)`](event/received(__)~0a15cf.md) — The session received an Application Programming Data Unit (ADPU).
- [`CardSession.APDU`](apdu.md) — An Application Programming Data Unit (APDU) received from the NFC card reader.
- [`CardSession.Event.readerDeselected`](event/readerdeselected.md) — The session lost the RF link or the currently-selected Application Identifier (AID) became deselected.
- [`CardSession.Event.sessionInvalidated(reason:)`](event/sessioninvalidated(reason_)~4b2cc6.md) — The session became invalid.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling card events

- [`eventStream`](eventstream-swift.property.md) — An asynchronous sequence of events from the card session.
- [`CardSession.EventStream`](eventstream-swift.class.md) — An asynchronous sequence of events produced by a card session.
