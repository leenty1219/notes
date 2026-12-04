---
title: "NetworkBrowser.State"
path: /documentation/network/networkbrowser/state
url: https://developer.apple.com/documentation/network/networkbrowser/state
kind: enum
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkBrowser.State

*Enumeration*

Possible states for the browser to be in.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum State
```

## Topics

### Enumeration Cases

- [`NetworkBrowser.State.cancelled`](state/cancelled.md) — The browser has been cancelled. Do not call `start()` on the browser to restart it. Instead, create a new browser.
- [`NetworkBrowser.State.failed(_:)`](state/failed(__)~b84328.md) — The browser has irrecoverably failed. Do not call `start()` on the browser to restart it. Instead, `cancel()` the browser and create a new browser.
- [`NetworkBrowser.State.ready`](state/ready.md) — The browser is active and will monitor services on the network. Set the `browseResultsChangedHandler` to get updates for these services.
- [`NetworkBrowser.State.setup`](state/setup.md) — The browser has been created but not started. Set any relevant callback handlers on the browser before calling `start()`.
- [`NetworkBrowser.State.waiting(_:)`](state/waiting(__)~ac7549.md) — The browser is waiting for connectivity. Results will not be delivered until the browser moves into the ready state. A browser can move from the ready state into the waiting state. The associated error indicates why the browser is unable...

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
