---
title: "CardSession.Error.systemNotAvailable"
path: /documentation/corenfc/cardsession/error/systemnotavailable
url: https://developer.apple.com/documentation/corenfc/cardsession/error/systemnotavailable
kind: case
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# CardSession.Error.systemNotAvailable

*Case*

A system resource is currently unavailable.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
case systemNotAvailable
```

## See Also

### Card session errors

- [`CardSession.Error.invalidated`](invalidated.md) — The system invalidated the card session.
- [`CardSession.Error.userInvalidated`](userinvalidated.md) — The person using the app invalidated the card session.
- [`CardSession.Error.maxSessionDurationReached`](maxsessiondurationreached.md) — The session is no longer valid because it reached its maximum duration.
- [`CardSession.Error.transmissionError`](transmissionerror.md) — The card session experienced a general error transmitting data.
- [`CardSession.Error.accessNotAccepted`](accessnotaccepted.md) — The person using the app hasn’t yet accepted or declined your app’s request to use the NFC card emulation service.
- [`CardSession.Error.systemEligibilityFailed`](systemeligibilityfailed.md) — The current system setting or hardware configuation isn’t eligible to use the NFC card emulation service.
- [`CardSession.Error.emulationStopped`](emulationstopped.md) — The card emulation stopped.
- [`CardSession.Error.radioDisabled`](radiodisabled.md) — The card session failed because the NFC radio is disabled.
