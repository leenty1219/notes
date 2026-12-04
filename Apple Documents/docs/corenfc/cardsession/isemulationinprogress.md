---
title: "isEmulationInProgress"
path: /documentation/corenfc/cardsession/isemulationinprogress
url: https://developer.apple.com/documentation/corenfc/cardsession/isemulationinprogress
kind: property
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# isEmulationInProgress

*Instance Property*

A Boolean value that indicates whether emulation is currently active.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
var isEmulationInProgress: Bool { get async }
```

## See Also

### Managing card emulation

- [`startEmulation()`](startemulation().md) — Start the card emulation and present a modal user interface to the person using the app.
- [`CardSession.Error`](error.md) — An error type that indicates problems with a card session.
- [`stopEmulation(status:)`](stopemulation(status_)~96e5b1.md) — Stop card emulation and display a status.
- [`CardSession.EmulationUIStatus`](emulationuistatus.md) — The final status to show in the user interface when ending card emulation.
