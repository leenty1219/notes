---
title: "MKMapSnapshotter.Options"
path: /documentation/mapkit/mkmapsnapshotter/options
url: https://developer.apple.com/documentation/mapkit/mkmapsnapshotter/options
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKMapSnapshotter.Options

*Class*

The options the snapshotter initializer uses to create a snapshotter to capture map-based imagery.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class Options
```

## Overview

After creating and configuring an instance of this class, you pass that instance to an [`MKMapSnapshotter`](../mkmapsnapshotter.md) object. The snapshotter uses the configuration options to determine which portion of the map to capture, the viewing angle to use for the camera, and the map’s overall appearance.

In macOS 10.14 and later, you can apply a light or dark appearance to your map snapshots by modifying the [`appearance`](options/appearance.md) property of your snapshot options. Even if you specify a custom appearance, users can use the Maps app to force all maps to adopt a light appearance.

## Topics

### Configuring the snapshot region

- [`region`](options/region.md) — The area of the map that you want to capture.
- [`mapRect`](options/maprect.md) — The map rectangle that you want to capture.
- [`camera`](options/camera.md) — The camera to use when taking the map snapshot.

### Configuring the map data

- [`preferredConfiguration`](options/preferredconfiguration.md) — The map configuration style to use for snapshots.
- [`mapType`](options/maptype.md) — The map’s visual style. *(deprecated)*
- [`showsBuildings`](options/showsbuildings.md) — A Boolean that indicates whether the map displays extruded building information. *(deprecated)*
- [`pointOfInterestFilter`](options/pointofinterestfilter.md) — The filter to use for determining the points of interest that appear in the snapshot. *(deprecated)*
- [`showsPointsOfInterest`](options/showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*

### Configuring the image output

- [`traitCollection`](options/traitcollection.md) — Traits that determine the appearance of the map snapshot.
- [`size`](options/size.md) — The size of the image that you want to create.
- [`appearance`](options/appearance.md) — The visual style (light or dark) to apply to the map when rendering the snapshot image.
- [`scale`](options/scale.md) — The scale factor to use when creating the image. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating a snapshotter object

- [`init(options:)`](init(options_)~c06e43.md) — Creates and returns a snapshotter object based on the specified options.
