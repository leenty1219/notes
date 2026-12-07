---
title: "MKDirections.Response"
path: /documentation/mapkit/mkdirections/response
url: https://developer.apple.com/documentation/mapkit/mkdirections/response
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKDirections.Response

*Class*

The route information that Apple servers return in response to your request for directions.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class Response
```

## Overview

You don’t create instances of this class directly. Instead, you initiate a request for directions by calling the [`calculate(completionHandler:)`](calculate(completionhandler_)~dae4d1.md) method of an [`MKDirections`](../mkdirections.md) object. The completion handler you pass to that method receives an `MKDirections.Response` object with the results.

## Topics

### Getting the end points

- [`source`](response/source.md) — The start point of the route.
- [`destination`](response/destination.md) — The end point of the route.

### Getting the route information

- [`routes`](response/routes.md) — An array of route objects representing the directions between the start and end points.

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
- [`MKDirections.Request`](request.md) — The start and end points of a route, along with the planned mode of transportation.
- [`MKDirections.ETAResponse`](etaresponse.md) — The travel-time information that Apple servers return.
- [`MKRoute`](../mkroute.md) — A single route between a requested start and end point.
- [`MKRoute.Step`](../mkroute/step.md) — One portion of an overall route.
