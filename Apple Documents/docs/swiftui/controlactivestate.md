---
title: "ControlActiveState"
path: /documentation/swiftui/controlactivestate
url: https://developer.apple.com/documentation/swiftui/controlactivestate
kind: enum
module: SwiftUI
platforms: "macOS 10.15+ (deprecated 27.2)"
---

# ControlActiveState

*Enumeration*

The active appearance expected of controls in a window.

**Availability:** macOS 10.15+ (deprecated 27.2)

```swift
enum ControlActiveState
```

## Overview

`ControlActiveState` and `EnvironmentValues.controlActiveState` are deprecated, use `EnvironmentValues.appearsActive` instead.

## Topics

### Getting control active states

- [`ControlActiveState.key`](controlactivestate/key.md) *(deprecated)*
- [`ControlActiveState.active`](controlactivestate/active.md) *(deprecated)*
- [`ControlActiveState.inactive`](controlactivestate/inactive.md) *(deprecated)*

## Relationships

### Conforms To

- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
