---
title: "MKRoute"
path: /documentation/mapkit/mkroute
url: https://developer.apple.com/documentation/mapkit/mkroute
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKRoute

*Class*

A single route between a requested start and end point.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKRoute
```

## Overview

An `MKRoute` object defines the geometry for the route — that is, it contains line segments associated with specific map coordinates. A route object may also include other information, such as the name of the route, its distance, and the expected travel time.

You don’t create instances of this class directly. When you use an [`MKDirections`](mkdirections.md) object to request directions from Apple, the returned [`MKDirections.Response`](mkdirections/response.md) object contains the possible routes.

## Topics

### Getting the route geometry

- [`polyline`](mkroute/polyline.md) — The detailed route geometry.
- [`steps`](mkroute/steps.md) — The array of steps that create the overall route.
- [`MKRoute.Step`](mkroute/step.md) — One portion of an overall route.

### Getting additional route details

- [`name`](mkroute/name.md) — The assigned name for the route.
- [`hasHighways`](mkroute/hashighways.md) — A Boolean value that indicates whether the route contains highways.
- [`hasTolls`](mkroute/hastolls.md) — A Boolean value that indicates whether the route has tolls.
- [`advisoryNotices`](mkroute/advisorynotices.md) — An array of advisory notice strings for the route.
- [`distance`](mkroute/distance.md) — The route distance, in meters.
- [`expectedTravelTime`](mkroute/expectedtraveltime.md) — The expected travel time, in seconds.
- [`transportType`](mkroute/transporttype.md) — The overall route transport type.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Directions

- [`MKDirections`](mkdirections.md) — A utility object that computes directions and travel-time information based on the route information you provide.
- [`MKDirections.Request`](mkdirections/request.md) — The start and end points of a route, along with the planned mode of transportation.
- [`MKDirections.Response`](mkdirections/response.md) — The route information that Apple servers return in response to your request for directions.
- [`MKDirections.ETAResponse`](mkdirections/etaresponse.md) — The travel-time information that Apple servers return.
- [`MKRoute.Step`](mkroute/step.md) — One portion of an overall route.
