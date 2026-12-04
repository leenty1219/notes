---
title: "CardSession.Event.readerDeselected"
path: /documentation/corenfc/cardsession/event/readerdeselected
url: https://developer.apple.com/documentation/corenfc/cardsession/event/readerdeselected
kind: case
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# CardSession.Event.readerDeselected

*Case*

The session lost the RF link or the currently-selected Application Identifier (AID) became deselected.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
case readerDeselected
```

## See Also

### Events

- [`CardSession.Event.sessionStarted`](sessionstarted.md) — The card session successfully started.
- [`CardSession.Event.readerDetected`](readerdetected.md) — The session detected the RF field of an external NFC reader.
- [`CardSession.Event.received(_:)`](received(__)~0a15cf.md) — The session received an Application Programming Data Unit (ADPU).
- [`CardSession.APDU`](../apdu.md) — An Application Programming Data Unit (APDU) received from the NFC card reader.
- [`CardSession.Event.sessionInvalidated(reason:)`](sessioninvalidated(reason_)~4b2cc6.md) — The session became invalid.
