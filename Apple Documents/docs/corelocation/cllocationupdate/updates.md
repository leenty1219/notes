---
title: "CLLocationUpdate.Updates"
path: /documentation/corelocation/cllocationupdate/updates
url: https://developer.apple.com/documentation/corelocation/cllocationupdate/updates
kind: struct
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CLLocationUpdate.Updates

*Structure*

A structure that represents an asynchronous sequence of location updates.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct Updates
```

## Overview

[`CLLocationUpdate`](../cllocationupdate.md) uses this structure to asynchronously deliver a stream of location updates to your app when you call [`liveUpdates(_:)`](liveupdates(__)~989207.md).

## Topics

### Type aliases

- [`CLLocationUpdate.Updates.Iterator`](updates/iterator.md) — The type of the update’s iterator.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Receiving location updates

- [`liveUpdates(_:)`](liveupdates(__)~989207.md) — Tells Core Location to start delivering the location updates it produces for the configuration you specify.
- [`CLLocationUpdate.LiveConfiguration`](liveconfiguration.md) — Values that indicate the kind of positioning updates the framework delivers.
