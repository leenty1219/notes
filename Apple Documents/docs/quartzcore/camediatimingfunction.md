---
title: "CAMediaTimingFunction"
path: /documentation/quartzcore/camediatimingfunction
url: https://developer.apple.com/documentation/quartzcore/camediatimingfunction
kind: class
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CAMediaTimingFunction

*Class*

A function that defines the pacing of an animation as a timing curve.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class CAMediaTimingFunction
```

## Overview

`CAMediaTimingFunction` represents one segment of a function that defines the pacing of an animation as a timing curve. The function maps an input time normalized to the range `[0,1]` to an output time also in the range `[0,1]`.

You can create a media timing function by supplying your own cubic Bézier curve control points using the [`init(controlPoints:_:_:_:)`](camediatimingfunction/init(controlpoints_______)~816aa0.md) method or by using one of the predefined timing functions.

## Topics

### Creating Timing Functions

- [`init(name:)`](camediatimingfunction/init(name_)~532708.md) — Creates and returns a new instance of `CAMediaTimingFunction` configured with the predefined timing function specified by `name`.
- [`init(controlPoints:_:_:_:)`](camediatimingfunction/init(controlpoints_______)~816aa0.md) — Returns an initialized timing function modeled as a cubic Bézier curve using the specified control points.

### Accessing the Control Points

- [`getControlPoint(at:values:)`](camediatimingfunction/getcontrolpoint(at_values_)~72d0b4.md) — Returns the control point for the specified index.

### Constants

- [Predefined Timing Functions](predefined-timing-functions.md) — Constants that specify system-provided timing functions, used by [`init(name:)`](camediatimingfunction/init(name_)~532708.md).

### Initializers

- [`init(coder:)`](camediatimingfunction/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Animation Timing

- [`CACurrentMediaTime()`](cacurrentmediatime().md) — Returns the current absolute time, in seconds.
- [`CAMediaTiming`](camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CADisplayLink`](cadisplaylink.md) — A timer object that allows your app to synchronize its drawing to the refresh rate of the display.
- [`CAMetalDisplayLink`](cametaldisplaylink.md) — A class your Metal app uses to register for callbacks to synchronize its animations for a display.
- [`CAMetalDisplayLink.Update`](cametaldisplaylink/update.md) — Stores information about a single update from a Metal display link instance.
- [`CAMetalDisplayLinkDelegate`](cametaldisplaylinkdelegate.md) — A protocol your app implements to respond to callbacks from Core Animation for a Metal display link.
