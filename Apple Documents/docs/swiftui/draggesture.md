---
title: "DragGesture"
path: /documentation/swiftui/draggesture
url: https://developer.apple.com/documentation/swiftui/draggesture
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# DragGesture

*Structure*

A dragging motion that invokes an action as the drag-event sequence changes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor @preconcurrency struct DragGesture
```

## Mentioned in

- [Composing SwiftUI gestures](composing-swiftui-gestures.md)

## Overview

To recognize a drag gesture on a view, create and configure the gesture, and then add it to the view using the [`gesture(_:including:)`](view/gesture(__including_)~4b1f17.md) modifier.

Add a drag gesture to a [`Circle`](circle.md) and change its color while the user performs the drag gesture:

```swift
struct DragGestureView: View {
    @State private var isDragging = false

    var drag: some Gesture {
        DragGesture()
            .onChanged { _ in self.isDragging = true }
            .onEnded { _ in self.isDragging = false }
    }

    var body: some View {
        Circle()
            .fill(self.isDragging ? Color.red : Color.blue)
            .frame(width: 100, height: 100, alignment: .center)
            .gesture(drag)
    }
}
```

## Topics

### Creating a drag gesture

- [`init(minimumDistance:coordinateSpace3D:)`](draggesture/init(minimumdistance_coordinatespace3d_)~633332.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
- [`init(minimumDistance:coordinateSpace:inputKinds:)`](draggesture/init(minimumdistance_coordinatespace_inputkinds_)~ff3005.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds, the coordinate space of the gesture’s location, and the input kinds the gesture recognizes.
- [`minimumDistance`](draggesture/minimumdistance.md) — The minimum dragging distance before the gesture succeeds.
- [`coordinateSpace`](draggesture/coordinatespace.md) — The coordinate space in which to receive location values.
- [`init(minimumDistance:coordinateSpace:)`](draggesture/init(minimumdistance_coordinatespace_)-8ffe5~f2fae4.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
- [`init(minimumDistance:coordinateSpace:)`](draggesture/init(minimumdistance_coordinatespace_)~489f0b.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
- [`init(minimumDistance:coordinateSpace:)`](draggesture/init(minimumdistance_coordinatespace_)-3804h~9e0dd9.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location. *(deprecated)*

### Getting the gesture’s value

- [`DragGesture.Value`](draggesture/value.md) — The attributes of a drag gesture.

## Relationships

### Conforms To

- [`Gesture`](gesture.md) — An instance that matches a sequence of events to a gesture, and returns a stream of values for each of its states.

## See Also

### Recognizing gestures that change over time

- [`gesture(_:)`](view/gesture(__)~e28175.md) — Attaches an [`NSGestureRecognizerRepresentable`](nsgesturerecognizerrepresentable.md) to the view.
- [`gesture(_:isEnabled:)`](view/gesture(__isenabled_)~af805e.md) — Attaches a gesture to the view with a lower precedence than gestures defined by the view.
- [`gesture(_:name:isEnabled:)`](view/gesture(__name_isenabled_)~31dec6.md) — Attaches a gesture to the view with a lower precedence than gestures defined by the view.
- [`gesture(_:including:)`](view/gesture(__including_)~4b1f17.md) — Attaches a gesture to the view with a lower precedence than gestures defined by the view.
- [`WindowDragGesture`](windowdraggesture.md) — A gesture that recognizes the motion of and handles dragging a window.
- [`MagnifyGesture`](magnifygesture.md) — A gesture that recognizes a magnification motion and tracks the amount of magnification.
- [`RotateGesture`](rotategesture.md) — A gesture that recognizes a rotation motion and tracks the angle of the rotation.
- [`RotateGesture3D`](rotategesture3d.md) — A gesture that recognizes 3D rotation motion and tracks the angle and axis of the rotation.
- [`GestureMask`](gesturemask.md) — Options that control how adding a gesture to a view affects other gestures recognized by the view and its subviews.
