---
title: "MKLookAroundSceneRequest"
path: /documentation/mapkit/mklookaroundscenerequest
url: https://developer.apple.com/documentation/mapkit/mklookaroundscenerequest
kind: class
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# MKLookAroundSceneRequest

*Class*

A class you use to request a LookAround scene at the location you specify.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class MKLookAroundSceneRequest
```

## Topics

### Creating a LookAround scene

- [`init(coordinate:)`](mklookaroundscenerequest/init(coordinate_)~370c1a.md) — Creates a LookAround scene at the specified coordinates.
- [`init(mapItem:)`](mklookaroundscenerequest/init(mapitem_)~51d1d9.md) — Creates a LookAround scene with the location described by the specified map item.

### Specifying the request’s location

- [`coordinate`](mklookaroundscenerequest/coordinate.md) — A coordinate value that describes the location of the LookAround scene.
- [`mapItem`](mklookaroundscenerequest/mapitem.md) — A map item that describes the location of the LookAround scene.

### Starting and stopping scene requests

- [`cancel()`](mklookaroundscenerequest/cancel().md) — Cancels the pending scene request.
- [`getSceneWithCompletionHandler(_:)`](mklookaroundscenerequest/getscenewithcompletionhandler(__)~6c250d.md) — Requests a LookAround scene and calls the specified completion handler.

### Monitoring the progress of scene requests

- [`isCancelled`](mklookaroundscenerequest/iscancelled.md) — A Boolean value that indicates if the cancellation of a scene request was successful.
- [`isLoading`](mklookaroundscenerequest/isloading.md) — A Boolean value that indicates whether a scene request is loading.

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

### Exploring at street level

- [`MKLookAroundScene`](mklookaroundscene.md) — A utility class that encapsulates information the framework requires to retrieve and display a specific Look Around location’s imagery.
- [`MKLookAroundViewController`](mklookaroundviewcontroller.md) — A class that manages the presentation and display of a LookAround view.
- [`MKLookAroundSnapshotter`](mklookaroundsnapshotter.md) — A utility class that you use to create a static image from a LookAround scene.
