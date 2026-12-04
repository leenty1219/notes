---
title: "MKRoute.Step"
path: /documentation/mapkit/mkroute/step
url: https://developer.apple.com/documentation/mapkit/mkroute/step
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKRoute.Step

*Class*

One portion of an overall route.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class Step
```

## Overview

Each `MKRoute.Step` object corresponds to a single instruction that the person needs to follow when navigating between two points. For example, a step might involve following a single road until continuing along the route requires a turn.

You don’t create instances of this class directly. An [`MKRoute`](../mkroute.md) object contains the `MKRoute.Step` objects associated with a route. For more information about requesting directions, see [`MKDirections`](../mkdirections.md).

## Topics

### Getting the step geometry

- [`polyline`](step/polyline.md) — The detailed step geometry.

### Getting additional step details

- [`instructions`](step/instructions.md) — The written instructions for following the path that the step represents.
- [`notice`](step/notice.md) — Additional notices that apply to the step.
- [`distance`](step/distance.md) — The step distance, in meters.
- [`transportType`](step/transporttype.md) — The transport type of the step.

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

### Directions

- [`MKDirections`](../mkdirections.md) — A utility object that computes directions and travel-time information based on the route information you provide.
- [`MKDirections.Request`](../mkdirections/request.md) — The start and end points of a route, along with the planned mode of transportation.
- [`MKDirections.Response`](../mkdirections/response.md) — The route information that Apple servers return in response to your request for directions.
- [`MKDirections.ETAResponse`](../mkdirections/etaresponse.md) — The travel-time information that Apple servers return.
- [`MKRoute`](../mkroute.md) — A single route between a requested start and end point.
