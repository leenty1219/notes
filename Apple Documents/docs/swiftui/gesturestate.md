---
title: "GestureState"
path: /documentation/swiftui/gesturestate
url: https://developer.apple.com/documentation/swiftui/gesturestate
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# GestureState

*Structure*

A property wrapper type that updates a property while the user performs a gesture and resets the property back to its initial state when the gesture ends.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@propertyWrapper @frozen struct GestureState<Value>
```

## Mentioned in

- [Adding interactivity with gestures](adding-interactivity-with-gestures.md)

## Overview

Declare a property as `@GestureState`, pass as a binding to it as a parameter to a gesture’s [`updating(_:body:)`](gesture/updating(__body_)~107fac.md) callback, and receive updates to it. A property that’s declared as `@GestureState` implicitly resets when the gesture becomes inactive, making it suitable for tracking transient state.

Add a long-press gesture to a [`Circle`](circle.md), and update the interface during the gesture by declaring a property as `@GestureState`:

```swift
struct SimpleLongPressGestureView: View {
    @GestureState private var isDetectingLongPress = false

    var longPress: some Gesture {
        LongPressGesture(minimumDuration: 3)
            .updating($isDetectingLongPress) { currentState, gestureState, transaction in
                gestureState = currentState
            }
    }

    var body: some View {
        Circle()
            .fill(self.isDetectingLongPress ? Color.red : Color.green)
            .frame(width: 100, height: 100, alignment: .center)
            .gesture(longPress)
    }
}
```

## Topics

### Creating a gesture state

- [`init(initialValue:)`](gesturestate/init(initialvalue_)~30cbf4.md) — Creates a view state that’s derived from a gesture with an initial value.
- [`init(initialValue:reset:)`](gesturestate/init(initialvalue_reset_)~7d37e3.md) — Creates a view state that’s derived from a gesture with an initial state value and a closure that provides a transaction to reset it.
- [`init(initialValue:resetTransaction:)`](gesturestate/init(initialvalue_resettransaction_)~8e3291.md) — Creates a view state that’s derived from a gesture with an initial state value and a transaction to reset it.
- [`init(reset:)`](gesturestate/init(reset_)~ae5e2a.md) — Creates a view state that’s derived from a gesture with a closure that provides a transaction to reset it.
- [`init(resetTransaction:)`](gesturestate/init(resettransaction_)~f4c65b.md) — Creates a view state that’s derived from a gesture with a transaction to reset it.
- [`init(wrappedValue:)`](gesturestate/init(wrappedvalue_)~f7c22f.md) — Creates a view state that’s derived from a gesture.
- [`init(wrappedValue:reset:)`](gesturestate/init(wrappedvalue_reset_)~0eece5.md) — Creates a view state that’s derived from a gesture with a wrapped state value and a closure that provides a transaction to reset it.
- [`init(wrappedValue:resetTransaction:)`](gesturestate/init(wrappedvalue_resettransaction_)~4e0fbc.md) — Creates a view state that’s derived from a gesture with a wrapped state value and a transaction to reset it.

### Getting the state

- [`wrappedValue`](gesturestate/wrappedvalue.md) — The wrapped value referenced by the gesture state property.
- [`projectedValue`](gesturestate/projectedvalue.md) — A binding to the gesture state property.

## Relationships

### Conforms To

- [`DynamicProperty`](dynamicproperty.md) — An interface for a stored variable that updates an external property of a view.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing gesture state

- [`GestureStateGesture`](gesturestategesture.md) — A gesture that updates the state provided by a gesture’s updating callback.
