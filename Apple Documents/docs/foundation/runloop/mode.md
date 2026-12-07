---
title: "RunLoop.Mode"
path: /documentation/foundation/runloop/mode
url: https://developer.apple.com/documentation/foundation/runloop/mode
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# RunLoop.Mode

*Structure*

Modes that a run loop operates in.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Mode
```

## Discussion

[`NSApplication`](../../appkit/nsapplication.md) defines additional run loop modes, including the following:

- [`modalPanel`](mode/modalpanel.md)
- [`eventTracking`](mode/eventtracking.md)

## Topics

### System Run Loop Modes

- [`common`](mode/common.md) — A pseudo-mode that includes one or more other run loop modes.
- [`default`](mode/default.md) — The mode set to handle input sources other than connection objects.
- [`eventTracking`](mode/eventtracking.md) — The mode set when tracking events modally, such as a mouse-dragging loop.
- [`modalPanel`](mode/modalpanel.md) — The mode set when waiting for input from a modal panel, such as a save or open panel.
- [`tracking`](mode/tracking.md) — The mode set while tracking in controls takes place.

### Run Loop Mode Creation

- [`init(_:)`](mode/init(__)~00a2b9.md) — Creates a run loop mode using the specified string value.
- [`init(rawValue:)`](mode/init(rawvalue_)~856649.md) — Creates a run loop mode using the specified raw string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Run Loops and Modes

- [`current`](current.md) — Returns the run loop for the current thread.
- [`currentMode`](currentmode.md) — The receiver’s current input mode.
- [`limitDate(forMode:)`](limitdate(formode_)~af4085.md) — Performs one pass through the run loop in the specified mode and returns the date at which the next timer is scheduled to fire.
- [`main`](main.md) — Returns the run loop of the main thread.
- [`getCFRunLoop()`](getcfrunloop().md) — Returns the receiver’s underlying run loop object.
