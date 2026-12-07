---
title: "CHHapticParameterCurve.ControlPoint"
path: /documentation/corehaptics/chhapticparametercurve/controlpoint
url: https://developer.apple.com/documentation/corehaptics/chhapticparametercurve/controlpoint
kind: class
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticParameterCurve.ControlPoint

*Class*

A single control point in a parameter curve.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
class ControlPoint
```

## Topics

### Creating a Control Point

- [`init(relativeTime:value:)`](controlpoint/init(relativetime_value_)~706ebb.md) — Creates a control point from its time and value.

### Specifying Control Point Coordinates

- [`relativeTime`](controlpoint/relativetime.md) — The time at which the associated parameter reaches this value, relative to the start time of the parameter curve.
- [`value`](controlpoint/value.md) — The parameter value of the point.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating a Curve

- [`init(parameterID:controlPoints:relativeTime:)`](init(parameterid_controlpoints_relativetime_)~61e3f1.md) — Creates a parameter curve from its parameter ID, control points, and start time.
