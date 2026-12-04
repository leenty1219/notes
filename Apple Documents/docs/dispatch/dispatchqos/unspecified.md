---
title: "unspecified"
path: /documentation/dispatch/dispatchqos/unspecified
url: https://developer.apple.com/documentation/dispatch/dispatchqos/unspecified
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# unspecified

*Type Property*

The absence of a quality-of-service class.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let unspecified: DispatchQoS
```

## See Also

### Getting the Predefined QoS Objects

- [`userInteractive`](userinteractive.md) — The quality-of-service class for user-interactive tasks, such as animations, event handling, or updates to your app’s user interface.
- [`userInitiated`](userinitiated.md) — The quality-of-service class for tasks that prevent the user from actively using your app.
- [`default`](default.md) — The default quality-of-service class.
- [`utility`](utility.md) — The quality-of-service class for tasks that the user does not track actively.
- [`background`](background.md) — The quality-of-service class for maintenance or cleanup tasks that you create.
