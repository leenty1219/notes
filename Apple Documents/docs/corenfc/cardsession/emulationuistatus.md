---
title: "CardSession.EmulationUIStatus"
path: /documentation/corenfc/cardsession/emulationuistatus
url: https://developer.apple.com/documentation/corenfc/cardsession/emulationuistatus
kind: enum
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# CardSession.EmulationUIStatus

*Enumeration*

The final status to show in the user interface when ending card emulation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
enum EmulationUIStatus
```

## Topics

### Emulation statuses

- [`CardSession.EmulationUIStatus.success`](emulationuistatus/success.md) — A status display to indicate a successful operation, such as a checkmark.
- [`CardSession.EmulationUIStatus.failure`](emulationuistatus/failure.md) — A status display to indicate an error, such as an exclamation mark.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Managing card emulation

- [`startEmulation()`](startemulation().md) — Start the card emulation and present a modal user interface to the person using the app.
- [`CardSession.Error`](error.md) — An error type that indicates problems with a card session.
- [`stopEmulation(status:)`](stopemulation(status_)~96e5b1.md) — Stop card emulation and display a status.
- [`isEmulationInProgress`](isemulationinprogress.md) — A Boolean value that indicates whether emulation is currently active.
