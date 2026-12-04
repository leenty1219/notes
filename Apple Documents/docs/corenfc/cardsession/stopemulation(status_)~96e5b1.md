---
title: "stopEmulation(status:)"
path: /documentation/corenfc/cardsession/stopemulation(status:)
url: https://developer.apple.com/documentation/corenfc/cardsession/stopemulation(status:)
kind: method
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# stopEmulation(status:)

*Instance Method*

Stop card emulation and display a status.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
func stopEmulation(status: CardSession.EmulationUIStatus) async
```

## Parameters

- `status`: The final status to display.

## See Also

### Managing card emulation

- [`startEmulation()`](startemulation().md) — Start the card emulation and present a modal user interface to the person using the app.
- [`CardSession.Error`](error.md) — An error type that indicates problems with a card session.
- [`CardSession.EmulationUIStatus`](emulationuistatus.md) — The final status to show in the user interface when ending card emulation.
- [`isEmulationInProgress`](isemulationinprogress.md) — A Boolean value that indicates whether emulation is currently active.
