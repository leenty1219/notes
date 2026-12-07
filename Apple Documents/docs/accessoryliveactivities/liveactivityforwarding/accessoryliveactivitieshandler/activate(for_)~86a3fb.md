---
title: "activate(for:)"
path: /documentation/accessoryliveactivities/liveactivityforwarding/accessoryliveactivitieshandler/activate(for:)
url: https://developer.apple.com/documentation/accessoryliveactivities/liveactivityforwarding/accessoryliveactivitieshandler/activate(for:)
kind: method
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# activate(for:)

*Instance Method*

Establishes communication between the data provider extension and the system.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
func activate(for session: LiveActivityForwarding.Session)
```

## Parameters

- `session`: A session object that enables communication between your accessory’s data provider extension and the system.

## Mentioned in

- [Receiving Live Activity updates and alerts on an accessory](../../receiving-live-activities-on-an-accessory.md)

## Overview

Store a reference to the session and use it to receive life-cycle events and updates to ongoing Live Activities. The session becomes invalid after the system calls [`sessionInvalidated()`](sessioninvalidated().md) to indicate that the system won’t deliver Live Activities to your accessory. Don’t use the session after invalidation.

## See Also

### Managing the session life cycle

- [`sessionInvalidated()`](sessioninvalidated().md) — Indicates that the system invalidated the session and stopped sending Live Activity updates.
