---
title: "MKLookAroundSnapshotter"
path: /documentation/mapkit/mklookaroundsnapshotter
url: https://developer.apple.com/documentation/mapkit/mklookaroundsnapshotter
kind: class
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# MKLookAroundSnapshotter

*Class*

A utility class that you use to create a static image from a LookAround scene.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class MKLookAroundSnapshotter
```

## Topics

### Creating a snapshotter object

- [`init(scene:options:)`](mklookaroundsnapshotter/init(scene_options_)~c138d9.md) — Create a new snapshotter object with the scene and options you specify.

### Starting and stopping a snapshot

- [`cancel()`](mklookaroundsnapshotter/cancel().md) — Cancels an in-progress snapshot request.
- [`getSnapshotWithCompletionHandler(_:)`](mklookaroundsnapshotter/getsnapshotwithcompletionhandler(__)~45f487.md) — Requests a new snapshot and calls the completion handler you provide.

### Monitoring the progress of a snaphot

- [`isLoading`](mklookaroundsnapshotter/isloading.md) — A Boolean value that indicates whether the snapshot request is loading.

### Customizing the snapshot

- [`MKLookAroundSnapshotter.Options`](mklookaroundsnapshotter/options.md) — Values you use to customize LookAround snapshots.

### Accessing snapshot imagery

- [`MKLookAroundSnapshotter.Snapshot`](mklookaroundsnapshotter/snapshot.md) — An object that contains a snapshot image.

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
- [`MKLookAroundSceneRequest`](mklookaroundscenerequest.md) — A class you use to request a LookAround scene at the location you specify.
- [`MKLookAroundViewController`](mklookaroundviewcontroller.md) — A class that manages the presentation and display of a LookAround view.
