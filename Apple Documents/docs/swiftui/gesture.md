---
title: "Gesture"
path: /documentation/swiftui/gesture
url: https://developer.apple.com/documentation/swiftui/gesture
kind: protocol
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Gesture

*Protocol*

An instance that matches a sequence of events to a gesture, and returns a stream of values for each of its states.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor @preconcurrency protocol Gesture<Value>
```

## Overview

Create custom gestures by declaring types that conform to the `Gesture` protocol.

## Topics

### Implementing a custom gesture

- [`body`](gesture/body-swift.property.md) — The content and behavior of the gesture.
- [`Body`](gesture/body-swift.associatedtype.md) — The type of gesture representing the body of `Self`.

### Performing the gesture

- [`updating(_:body:)`](gesture/updating(__body_)~107fac.md) — Updates the provided gesture state property as the gesture’s value changes.
- [`onChanged(_:)`](gesture/onchanged(__)~80cdfb.md) — Adds an action to perform when the gesture’s value changes.
- [`onEnded(_:)`](gesture/onended(__)~9870d0.md) — Adds an action to perform when the gesture ends.
- [`Value`](gesture/value.md) — The type representing the gesture’s value.

### Composing gestures

- [`simultaneously(with:)`](gesture/simultaneously(with_)~e2ac0e.md) — Combines a gesture with another gesture to create a new gesture that recognizes both gestures at the same time.
- [`sequenced(before:)`](gesture/sequenced(before_)~483c55.md) — Sequences a gesture with another one to create a new gesture, which results in the second gesture only receiving events after the first gesture succeeds.
- [`exclusively(before:)`](gesture/exclusively(before_)~c11e88.md) — Combines two gestures exclusively to create a new gesture where only one gesture succeeds, giving precedence to the first gesture.

### Adding modifier keys to a gesture

- [`modifiers(_:)`](gesture/modifiers(__)~8d65a3.md) — Combines a gesture with keyboard modifiers.

### Transforming a gesture

- [`map(_:)`](gesture/map(__)~d86dda.md) — Returns a gesture that uses the given closure to map over this gesture’s value.

### Customizing gesture activation

- [`handActivationBehavior(_:)`](gesture/handactivationbehavior(__)~83f037.md) — Customizes the activation behavior for a gesture when driven by hand or hand-like input.

### Using a gesture with a RealityKit entity

- [`targetedToAnyEntity()`](gesture/targetedtoanyentity().md) — Requires this gesture to target an entity.
- [`targetedToEntity(_:)`](gesture/targetedtoentity(__)~648ace.md) — Requires this gesture to target an entity or a descendant of entity.
- [`targetedToEntity(where:)`](gesture/targetedtoentity(where_)~5c129f.md) — Requires this gesture to target an entity that can be found in the results of the query.

## Relationships

### Conforming Types

- [`AnyGesture`](anygesture.md) — A type-erased gesture.
- [`DragGesture`](draggesture.md) — A dragging motion that invokes an action as the drag-event sequence changes.
- [`ExclusiveGesture`](exclusivegesture.md) — A gesture that consists of two gestures where only one of them can succeed.
- [`GestureStateGesture`](gesturestategesture.md) — A gesture that updates the state provided by a gesture’s updating callback.
- [`LongPressGesture`](longpressgesture.md) — A gesture that succeeds when the user performs a long press.
- [`MagnificationGesture`](magnificationgesture.md) — A gesture that recognizes a magnification motion and tracks the amount of magnification. *(deprecated)*
- [`MagnifyGesture`](magnifygesture.md) — A gesture that recognizes a magnification motion and tracks the amount of magnification.
- [`RotateGesture`](rotategesture.md) — A gesture that recognizes a rotation motion and tracks the angle of the rotation.
- [`RotateGesture3D`](rotategesture3d.md) — A gesture that recognizes 3D rotation motion and tracks the angle and axis of the rotation.
- [`RotationGesture`](rotationgesture.md) — A gesture that recognizes a rotation motion and tracks the angle of the rotation. *(deprecated)*
- [`SequenceGesture`](sequencegesture.md) — A gesture that’s a sequence of two gestures.
- [`SimultaneousGesture`](simultaneousgesture.md) — A gesture containing two gestures that can happen at the same time with neither of them preceding the other.
- [`SpatialEventGesture`](spatialeventgesture.md) — A gesture that provides information about ongoing spatial events like clicks and touches.
- [`SpatialTapGesture`](spatialtapgesture.md) — A gesture that recognizes one or more taps and reports their location.
- [`TapGesture`](tapgesture.md) — A gesture that recognizes one or more taps.
- [`WindowDragGesture`](windowdraggesture.md) — A gesture that recognizes the motion of and handles dragging a window.

## See Also

### Defining custom gestures

- [`highPriorityGesture(_:including:)`](view/highprioritygesture(__including_)~eec3f7.md) — Attaches a gesture to the view with a higher precedence than gestures defined by the view.
- [`highPriorityGesture(_:isEnabled:)`](view/highprioritygesture(__isenabled_)~893f50.md) — Attaches a gesture to the view with a higher precedence than gestures defined by the view.
- [`highPriorityGesture(_:name:isEnabled:)`](view/highprioritygesture(__name_isenabled_)~bfaaa0.md) — Attaches a gesture to the view with a higher precedence than gestures defined by the view.
- [`handGestureShortcut(_:isEnabled:)`](view/handgestureshortcut(__isenabled_)~561286.md) — Assigns a hand gesture shortcut to the modified control.
- [`defersSystemGestures(on:)`](view/deferssystemgestures(on_)~bef57f.md) — Sets the screen edge from which you want your gesture to take precedence over the system gesture.
- [`AnyGesture`](anygesture.md) — A type-erased gesture.
- [`HandActivationBehavior`](handactivationbehavior.md) — An activation behavior specific to hand-driven input.
- [`HandGestureShortcut`](handgestureshortcut.md) — Hand gesture shortcuts describe finger and wrist movements that the user can perform in order to activate a button or toggle.
