---
title: "removeObserver(_:)"
path: /documentation/foundation/notificationcenter/removeobserver(_:)-2gmm0
url: https://developer.apple.com/documentation/foundation/notificationcenter/removeobserver(_:)-2gmm0
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# removeObserver(_:)

*Instance Method*

Stops the observation represented by the given observation token.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func removeObserver(_ token: NotificationCenter.ObservationToken)
```

## Parameters

- `token`: A unique token representing a specific observer in a specific notification center. You receive this type from prior calls to `addObserver(of:for:using:)`.

## See Also

### Observing concurrency-safe notifications

- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-4d19x~fed7a3.md) — Adds an observer to a center for messages delivered on the main actor with a given subject and identifier.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-90os~08d497.md) — Adds an observer to a center for messages delivered on the main actor with a given subject and identifier.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-56bn4~6a551f.md) — Adds an observer to a center for messages delivered on the main actor with a given subject and message type.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-twm3~2dbb55.md) — Adds an observer to a center for messages delivered asynchronously with a given subject and identifier.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-t1wr~2f7e08.md) — Adds an observer to a center for messages delivered asynchronously with a given subject and message type.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-64uw3~2e61cb.md) — Adds an observer to a center for messages delivered asynchronously with a given subject and message type.
- [`NotificationCenter.ObservationToken`](observationtoken.md) — A unique token representing a single observer registration in a notification center.
