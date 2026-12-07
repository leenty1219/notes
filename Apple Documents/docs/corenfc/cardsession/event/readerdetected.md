---
title: "CardSession.Event.readerDetected"
path: /documentation/corenfc/cardsession/event/readerdetected
url: https://developer.apple.com/documentation/corenfc/cardsession/event/readerdetected
kind: case
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# CardSession.Event.readerDetected

*Case*

The session detected the RF field of an external NFC reader.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
case readerDetected
```

## See Also

### Events

- [`CardSession.Event.sessionStarted`](sessionstarted.md) — The card session successfully started.
- [`CardSession.Event.received(_:)`](received(__)~0a15cf.md) — The session received an Application Programming Data Unit (ADPU).
- [`CardSession.APDU`](../apdu.md) — An Application Programming Data Unit (APDU) received from the NFC card reader.
- [`CardSession.Event.readerDeselected`](readerdeselected.md) — The session lost the RF link or the currently-selected Application Identifier (AID) became deselected.
- [`CardSession.Event.sessionInvalidated(reason:)`](sessioninvalidated(reason_)~4b2cc6.md) — The session became invalid.
