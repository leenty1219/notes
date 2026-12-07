---
title: "GestureMask"
path: /documentation/swiftui/gesturemask
url: https://developer.apple.com/documentation/swiftui/gesturemask
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# GestureMask

*Structure*

Options that control how adding a gesture to a view affects other gestures recognized by the view and its subviews.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct GestureMask
```

## Topics

### Getting gesture options

- [`all`](gesturemask/all.md) — Enable both the added gesture as well as all other gestures on the view and its subviews.
- [`gesture`](gesturemask/gesture.md) — Enable the added gesture but disable all gestures in the subview hierarchy.
- [`subviews`](gesturemask/subviews.md) — Enable all gestures in the subview hierarchy but disable the added gesture.
- [`none`](gesturemask/none.md) — Disable all gestures in the subview hierarchy, including the added gesture.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Recognizing gestures that change over time

- [`gesture(_:)`](view/gesture(__)~e28175.md) — Attaches an [`NSGestureRecognizerRepresentable`](nsgesturerecognizerrepresentable.md) to the view.
- [`gesture(_:isEnabled:)`](view/gesture(__isenabled_)~af805e.md) — Attaches a gesture to the view with a lower precedence than gestures defined by the view.
- [`gesture(_:name:isEnabled:)`](view/gesture(__name_isenabled_)~31dec6.md) — Attaches a gesture to the view with a lower precedence than gestures defined by the view.
- [`gesture(_:including:)`](view/gesture(__including_)~4b1f17.md) — Attaches a gesture to the view with a lower precedence than gestures defined by the view.
- [`DragGesture`](draggesture.md) — A dragging motion that invokes an action as the drag-event sequence changes.
- [`WindowDragGesture`](windowdraggesture.md) — A gesture that recognizes the motion of and handles dragging a window.
- [`MagnifyGesture`](magnifygesture.md) — A gesture that recognizes a magnification motion and tracks the amount of magnification.
- [`RotateGesture`](rotategesture.md) — A gesture that recognizes a rotation motion and tracks the angle of the rotation.
- [`RotateGesture3D`](rotategesture3d.md) — A gesture that recognizes 3D rotation motion and tracks the angle and axis of the rotation.
