---
title: "MKMapSnapshotter"
path: /documentation/mapkit/mkmapsnapshotter
url: https://developer.apple.com/documentation/mapkit/mkmapsnapshotter
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKMapSnapshotter

*Class*

A utility class for capturing a map and its content into an image.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKMapSnapshotter
```

## Overview

Use an [`MKMapSnapshotter`](mkmapsnapshotter.md) object when you want to capture the system-provided map content, including the map tiles and imagery. The snapshotter object captures the best image possible by loading all of the available map tiles before capturing the image.

Configure a snapshotter object using an [`MKMapSnapshotter.Options`](mkmapsnapshotter/options.md) object. The snapshot options specify the appearance of the map, including which portion of the map the snapshotter captures.

> **Note**
>
>  Snapshotter objects don’t capture the visual representations of any overlays or annotations that your app creates. If you want those items to appear in the final snapshot, you must draw them on the resulting snapshot image. For more information about drawing custom content on map snapshots, see [`MKMapSnapshotter.Snapshot`](mkmapsnapshotter/snapshot.md).

## Topics

### Creating a snapshotter object

- [`init(options:)`](mkmapsnapshotter/init(options_)~c06e43.md) — Creates and returns a snapshotter object based on the specified options.
- [`MKMapSnapshotter.Options`](mkmapsnapshotter/options.md) — The options the snapshotter initializer uses to create a snapshotter to capture map-based imagery.

### Generating a snapshot

- [`start(completionHandler:)`](mkmapsnapshotter/start(completionhandler_)~6ce497.md) — Submits the request to create a snapshot and delivers the results to the specified block.
- [`start(with:completionHandler:)`](mkmapsnapshotter/start(with_completionhandler_)~afebb8.md) — Submits the request to create a snapshot and executes the resulting block on the specified queue.
- [`MKMapSnapshotter.CompletionHandler`](mkmapsnapshotter/completionhandler.md) — A block that processes the results of a snapshot request.
- [`cancel()`](mkmapsnapshotter/cancel().md) — Cancels the request to create a snapshot.
- [`isLoading`](mkmapsnapshotter/isloading.md) — A Boolean value that indicates whether the snapshotter is generating an image.

### Snapshot output

- [`MKMapSnapshotter.Snapshot`](mkmapsnapshotter/snapshot.md) — An image that a snapshotter object generates.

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

### Static map snapshots

- [`MKMapSnapshotter.Snapshot`](mkmapsnapshotter/snapshot.md) — An image that a snapshotter object generates.
