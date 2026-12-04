---
title: "CardSession.APDU"
path: /documentation/corenfc/cardsession/apdu
url: https://developer.apple.com/documentation/corenfc/cardsession/apdu
kind: class
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# CardSession.APDU

*Class*

An Application Programming Data Unit (APDU) received from the NFC card reader.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
final class APDU
```

## Topics

### Receiving data

- [`payload`](apdu/payload.md) — The APDU data received from the NFC reader.

### Communicating with the card session

- [`respond(response:)`](apdu/respond(response_)~108f43.md) — Respond to the session after receiving and processing an APDU.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Events

- [`CardSession.Event.sessionStarted`](event/sessionstarted.md) — The card session successfully started.
- [`CardSession.Event.readerDetected`](event/readerdetected.md) — The session detected the RF field of an external NFC reader.
- [`CardSession.Event.received(_:)`](event/received(__)~0a15cf.md) — The session received an Application Programming Data Unit (ADPU).
- [`CardSession.Event.readerDeselected`](event/readerdeselected.md) — The session lost the RF link or the currently-selected Application Identifier (AID) became deselected.
- [`CardSession.Event.sessionInvalidated(reason:)`](event/sessioninvalidated(reason_)~4b2cc6.md) — The session became invalid.
