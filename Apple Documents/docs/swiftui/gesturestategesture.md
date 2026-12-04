---
title: "GestureStateGesture"
path: /documentation/swiftui/gesturestategesture
url: https://developer.apple.com/documentation/swiftui/gesturestategesture
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# GestureStateGesture

*Structure*

A gesture that updates the state provided by a gesture’s updating callback.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen nonisolated struct GestureStateGesture<Base, State> where Base : Gesture
```

## Overview

A gesture’s [`updating(_:body:)`](gesture/updating(__body_)~107fac.md) callback returns a `GestureStateGesture` instance for updating a transient state property that’s annotated with the [`GestureState`](gesturestate.md) property wrapper.

## Topics

### Creating an in-progress gesture

- [`init(base:state:body:)`](gesturestategesture/init(base_state_body_)~62036d.md) — Creates a new gesture that’s the result of an ongoing gesture.
- [`base`](gesturestategesture/base.md) — The originating gesture.
- [`state`](gesturestategesture/state.md) — A value that changes as the user performs the gesture.

### Supporting types

- [`body`](gesturestategesture/body.md) — The updating gesture containing the originating gesture’s value, the updated state of the gesture, and a transaction.

## Relationships

### Conforms To

- [`Gesture`](gesture.md) — An instance that matches a sequence of events to a gesture, and returns a stream of values for each of its states.

## See Also

### Managing gesture state

- [`GestureState`](gesturestate.md) — A property wrapper type that updates a property while the user performs a gesture and resets the property back to its initial state when the gesture ends.
