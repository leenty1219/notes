---
title: "NetworkBrowser"
path: /documentation/network/networkbrowser
url: https://developer.apple.com/documentation/network/networkbrowser
kind: class
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkBrowser

*Class*

Discover advertised services and devices on the network.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final class NetworkBrowser<Provider> where Provider : BrowserProvider
```

## Overview

Whenever services become available, get modified, or go away, the browser will generate a set of browse results tracking those changes. You can subscribe to and receive these updates as long as the browser is active.

## Topics

### Initializers

- [`init(for:using:)`](networkbrowser/init(for_using_)~4abcf7.md) — Create a browser that will browse for the service specified by a BrowserProvider, with parameters.

### Instance Methods

- [`onStateUpdate(_:)`](networkbrowser/onstateupdate(__)~5f591e.md) — Set a closure to be called when the browser’s state changes.
- [`run(_:)`](networkbrowser/run(__)-31x4b~e26af1.md) — Run the browser and receive updates when when the set of discovered endpoints change.
- [`run(_:)`](networkbrowser/run(__)-wqyo~a7ce7e.md)

### Type Aliases

- [`NetworkBrowser.StateUpdateHandler`](networkbrowser/stateupdatehandler.md)

### Enumerations

- [`NetworkBrowser.RunResult`](networkbrowser/runresult.md)
- [`NetworkBrowser.State`](networkbrowser/state.md) — Possible states for the browser to be in.

## Relationships

### Conforms To

- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
