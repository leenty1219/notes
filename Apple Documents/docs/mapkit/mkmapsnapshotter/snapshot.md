---
title: "MKMapSnapshotter.Snapshot"
path: /documentation/mapkit/mkmapsnapshotter/snapshot
url: https://developer.apple.com/documentation/mapkit/mkmapsnapshotter/snapshot
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKMapSnapshotter.Snapshot

*Class*

An image that a snapshotter object generates.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class Snapshot
```

## Overview

You don’t create instances of this class directly. Instead, you use an [`MKMapSnapshotter`](../mkmapsnapshotter.md) object to capture the map contents asynchronously. An `MKMapSnapshotter.Snapshot` object contains the image that the snapshotter generates from the map contents.

Snapshot images don’t include any custom overlays or annotations that your app adds to the map view. If you want your annotations and overlays to appear on the final image, you need to draw them yourself. To position those items correctly on the image, use the [`point(for:)`](snapshot/point(for_)~001099.md) method of this class to translate the overlay or annotation coordinate value to an appropriate location inside the image’s coordinate space.

## Topics

### Getting the snapshot image

- [`image`](snapshot/image.md) — The image of the map’s content.
- [`appearance`](snapshot/appearance.md) — The visual style that MapKit uses when rendering the snapshot.

### Getting points on the image

- [`point(for:)`](snapshot/point(for_)~001099.md) — Converts the specified map coordinate to a point in the coordinate space of the image.

### Getting appearance traits

- [`traitCollection`](snapshot/traitcollection.md) — Traits to use when creating the snapshot.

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

### Static map snapshots

- [`MKMapSnapshotter`](../mkmapsnapshotter.md) — A utility class for capturing a map and its content into an image.
