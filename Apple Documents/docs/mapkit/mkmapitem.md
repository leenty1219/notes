---
title: "MKMapItem"
path: /documentation/mapkit/mkmapitem
url: https://developer.apple.com/documentation/mapkit/mkmapitem
kind: class
module: MapKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# MKMapItem

*Class*

A point of interest on the map.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
class MKMapItem
```

## Mentioned in

- [Identifying unique locations with Place IDs](identifying-unique-locations-with-place-ids.md)

## Overview

A map item includes a geographic location and any interesting data that might apply to that location, such as the address at that location and the name of a business at that address. You can also create a special `MKMapItem` object representing the user’s location.

Use this class to do the following:

- Share map-related data with the Maps app.
- Handle requests for directions that originate from the Maps app.

To display information in the Maps app, create an `MKMapItem` object with the information you want to display and call the [`openMaps(with:launchOptions:)`](mkmapitem/openmaps(with_launchoptions_)~cc44ea.md) method. The Maps app displays that location on the map and shows the information you provide.

If you implement a routing app, the Maps app provides two `MKMapItem` objects representing the start and end points. Use the information in those two objects to plot the route and generate directions.

## Topics

### Creating map items

- [`init(placemark:)`](mkmapitem/init(placemark_)~989517.md) — Creates and returns a map item object using the specified placemark object. *(deprecated)*
- [`forCurrentLocation()`](mkmapitem/forcurrentlocation().md) — Creates and returns a singleton map item object representing the user’s location.

### Accessing the map item attributes

- [`MKMapItem.Identifier`](mkmapitem/identifier-swift.class.md) — A unique identifier for a place.
- [`alternateIdentifiers`](mkmapitem/alternateidentifiers.md) — A set of alternative identifiers for a place.
- [`identifier`](mkmapitem/identifier-swift.property.md) — A unique identifier for a place.
- [`isCurrentLocation`](mkmapitem/iscurrentlocation.md) — A Boolean value that indicates whether the map item represents the user’s location.
- [`name`](mkmapitem/name.md) — The descriptive name associated with the map item.
- [`placemark`](mkmapitem/placemark.md) — The placemark object containing the location information. *(deprecated)*
- [`pointOfInterestCategory`](mkmapitem/pointofinterestcategory.md) — The point-of-interest category for the map item.
- [`phoneNumber`](mkmapitem/phonenumber.md) — The phone number associated with a business at the specified location.
- [`timeZone`](mkmapitem/timezone.md) — The time zone of the specified location.
- [`url`](mkmapitem/url.md) — The URL associated with the specified location.

### Launching the Maps app

- [`openMaps(with:launchOptions:)`](mkmapitem/openmaps(with_launchoptions_)~cc44ea.md) — Opens the Maps app and displays the specified map items.
- [`openMaps(with:launchOptions:completionHandler:)`](mkmapitem/openmaps(with_launchoptions_completionhandler_)~bfcced.md) — Opens the Maps app using the specified map items and options.
- [`openMaps(with:launchOptions:from:completionHandler:)`](mkmapitem/openmaps(with_launchoptions_from_completionhandler_)~85b55a.md) — Opens the Maps app from a particular scene using the specified map items and options.
- [`openInMaps(launchOptions:)`](mkmapitem/openinmaps(launchoptions_)~1a99d2.md) — Opens the Maps app and displays the map item.
- [`openInMaps(launchOptions:completionHandler:)`](mkmapitem/openinmaps(launchoptions_completionhandler_)~5ba306.md) — Opens the Maps app and displays the map item.
- [`openInMaps(launchOptions:from:completionHandler:)`](mkmapitem/openinmaps(launchoptions_from_completionhandler_)~cedb49.md) — Opens the Maps app from a particular scene using the specified options.

### Serializing a map item

- [`MKMapItemTypeIdentifier`](mkmapitemtypeidentifier.md) — A constant that indicates the type of a serialized map item.

### Opening items at launch time

- [Launch options dictionary keys](launch-options-dictionary-keys.md) — Launch options to specify when opening map items in the Maps app.
- [Directions mode values](directions-mode-values.md) — Strings that represent the possible values of the launch options direction mode key.

### Initializers

- [`init(location:address:)`](mkmapitem/init(location_address_)~a12996.md) — Creates and returns a map item object using the specified location and address objects.

### Instance Properties

- [`address`](mkmapitem/address.md) — The address object.
- [`addressRepresentations`](mkmapitem/addressrepresentations.md) — The address representations object that contains various address representations useful for display purposes.
- [`location`](mkmapitem/location.md) — The location object.

### Default Implementations

- [MKMapItem Implementations](mkmapitem/mkmapitem-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSItemProviderReading`](../foundation/nsitemproviderreading.md) — The protocol for implementing a class to allow an item provider to create an instance of the class.
- [`NSItemProviderWriting`](../foundation/nsitemproviderwriting.md) — The protocol for implementing a class to allow an item provider to retrieve data from an instance of the class.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Essentials

- [Enabling Maps capability in Xcode](enabling-maps-capability-in-xcode.md) — Configure your routing app to support providing directions.
- [Identifying unique locations with Place IDs](identifying-unique-locations-with-place-ids.md) — Obtain information about a point of interest that persists over its lifetime.
- [`MKMapView`](mkmapview.md) — An embeddable map interface, similar to the one that the Maps app provides.
