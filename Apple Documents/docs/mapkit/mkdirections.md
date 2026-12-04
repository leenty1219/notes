---
title: "MKDirections"
path: /documentation/mapkit/mkdirections
url: https://developer.apple.com/documentation/mapkit/mkdirections
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKDirections

*Class*

A utility object that computes directions and travel-time information based on the route information you provide.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKDirections
```

## Mentioned in

- [Enabling Maps capability in Xcode](enabling-maps-capability-in-xcode.md)

## Overview

You use an `MKDirections` object to ask the Apple servers to provide walking or driving directions for a route, which you specify using an [`MKDirections.Request`](mkdirections/request.md) object. After making a request, MapKit delivers the results asynchronously to the completion handler that you provide. You can also get the estimated travel time for the route.

Each `MKDirections` object handles a single request for directions, although you can cancel and restart that request as needed. You can create multiple instances of this class and process different route requests at the same time, but make requests only when you plan to present the corresponding route information to the user. Apps may receive an [`MKError.Code.loadingThrottled`](mkerror/code/loadingthrottled.md) error if the device makes too many requests in too short a time period.

## Topics

### Creating a directions object

- [`init(request:)`](mkdirections/init(request_)~c9c5d5.md) — Creates and returns a directions object using the specified request.
- [`MKDirections.Request`](mkdirections/request.md) — The start and end points of a route, along with the planned mode of transportation.
- [`MKDirections.RoutePreference`](mkdirections/routepreference.md) — Options that modify how the framework selects routes when calculating directions.

### Getting the directions

- [`calculate(completionHandler:)`](mkdirections/calculate(completionhandler_)~dae4d1.md) — Begins calculating the requested route information asynchronously.
- [`MKDirections.DirectionsHandler`](mkdirections/directionshandler.md) — The block to use for processing the requested route information.
- [`MKDirections.Response`](mkdirections/response.md) — The route information that Apple servers return in response to your request for directions.

### Getting the ETA

- [`calculateETA(completionHandler:)`](mkdirections/calculateeta(completionhandler_)~7b64c2.md) — Begins calculating the requested travel-time information asynchronously.
- [`MKDirections.ETAHandler`](mkdirections/etahandler.md) — The block to use for processing travel-time information.
- [`MKDirections.ETAResponse`](mkdirections/etaresponse.md) — The travel-time information that Apple servers return.

### Managing the request

- [`cancel()`](mkdirections/cancel().md) — Cancels a pending request.
- [`isCalculating`](mkdirections/iscalculating.md) — A Boolean value that indicates whether a request is in process.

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

- [`MKDirections.Request`](mkdirections/request.md) — The start and end points of a route, along with the planned mode of transportation.
- [`MKDirections.Response`](mkdirections/response.md) — The route information that Apple servers return in response to your request for directions.
- [`MKDirections.ETAResponse`](mkdirections/etaresponse.md) — The travel-time information that Apple servers return.
- [`MKRoute`](mkroute.md) — A single route between a requested start and end point.
- [`MKRoute.Step`](mkroute/step.md) — One portion of an overall route.
