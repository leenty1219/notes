---
title: "NotificationCenter.ObservationToken"
path: /documentation/foundation/notificationcenter/observationtoken
url: https://developer.apple.com/documentation/foundation/notificationcenter/observationtoken
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NotificationCenter.ObservationToken

*Structure*

A unique token representing a single observer registration in a notification center.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct ObservationToken
```

## Overview

You receive the `ObservationToken` type as a return value from `addObserver(of:for:using:)` and related methods.

Retain the `ObservationToken` for as long as you need to continue observation, since observation ends when the token goes out of scope. You can also explicitly stop observing by passing the token to `removeObserver(_:)-(ObservationToken)`.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Observing concurrency-safe notifications

- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-4d19x~fed7a3.md) — Adds an observer to a center for messages delivered on the main actor with a given subject and identifier.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-90os~08d497.md) — Adds an observer to a center for messages delivered on the main actor with a given subject and identifier.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-56bn4~6a551f.md) — Adds an observer to a center for messages delivered on the main actor with a given subject and message type.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-twm3~2dbb55.md) — Adds an observer to a center for messages delivered asynchronously with a given subject and identifier.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-t1wr~2f7e08.md) — Adds an observer to a center for messages delivered asynchronously with a given subject and message type.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-64uw3~2e61cb.md) — Adds an observer to a center for messages delivered asynchronously with a given subject and message type.
- [`removeObserver(_:)`](removeobserver(__)-2gmm0~21383e.md) — Stops the observation represented by the given observation token.
