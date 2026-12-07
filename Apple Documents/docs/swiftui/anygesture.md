---
title: "AnyGesture"
path: /documentation/swiftui/anygesture
url: https://developer.apple.com/documentation/swiftui/anygesture
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AnyGesture

*Structure*

A type-erased gesture.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen nonisolated struct AnyGesture<Value>
```

## Topics

### Implementing a custom gesture

- [`init(_:)`](anygesture/init(__)~00a2b9.md) — Creates an instance from another gesture.

## Relationships

### Conforms To

- [`Gesture`](gesture.md) — An instance that matches a sequence of events to a gesture, and returns a stream of values for each of its states.

## See Also

### Defining custom gestures

- [`highPriorityGesture(_:including:)`](view/highprioritygesture(__including_)~eec3f7.md) — Attaches a gesture to the view with a higher precedence than gestures defined by the view.
- [`highPriorityGesture(_:isEnabled:)`](view/highprioritygesture(__isenabled_)~893f50.md) — Attaches a gesture to the view with a higher precedence than gestures defined by the view.
- [`highPriorityGesture(_:name:isEnabled:)`](view/highprioritygesture(__name_isenabled_)~bfaaa0.md) — Attaches a gesture to the view with a higher precedence than gestures defined by the view.
- [`handGestureShortcut(_:isEnabled:)`](view/handgestureshortcut(__isenabled_)~561286.md) — Assigns a hand gesture shortcut to the modified control.
- [`defersSystemGestures(on:)`](view/deferssystemgestures(on_)~bef57f.md) — Sets the screen edge from which you want your gesture to take precedence over the system gesture.
- [`Gesture`](gesture.md) — An instance that matches a sequence of events to a gesture, and returns a stream of values for each of its states.
- [`HandActivationBehavior`](handactivationbehavior.md) — An activation behavior specific to hand-driven input.
- [`HandGestureShortcut`](handgestureshortcut.md) — Hand gesture shortcuts describe finger and wrist movements that the user can perform in order to activate a button or toggle.
