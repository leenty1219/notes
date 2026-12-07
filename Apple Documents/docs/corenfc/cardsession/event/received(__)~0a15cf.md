---
title: "CardSession.Event.received(_:)"
path: /documentation/corenfc/cardsession/event/received(_:)
url: https://developer.apple.com/documentation/corenfc/cardsession/event/received(_:)
kind: case
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# CardSession.Event.received(_:)

*Case*

The session received an Application Programming Data Unit (ADPU).

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
case received(CardSession.APDU)
```

## Parameters

- `CardSession.APDU`: The ADPU received from the session.

## See Also

### Events

- [`CardSession.Event.sessionStarted`](sessionstarted.md) — The card session successfully started.
- [`CardSession.Event.readerDetected`](readerdetected.md) — The session detected the RF field of an external NFC reader.
- [`CardSession.APDU`](../apdu.md) — An Application Programming Data Unit (APDU) received from the NFC card reader.
- [`CardSession.Event.readerDeselected`](readerdeselected.md) — The session lost the RF link or the currently-selected Application Identifier (AID) became deselected.
- [`CardSession.Event.sessionInvalidated(reason:)`](sessioninvalidated(reason_)~4b2cc6.md) — The session became invalid.
