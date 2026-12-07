---
title: "MKReverseGeocodingRequest"
path: /documentation/mapkit/mkreversegeocodingrequest
url: https://developer.apple.com/documentation/mapkit/mkreversegeocodingrequest
kind: class
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MKReverseGeocodingRequest

*Class*

A class that looks up address strings for the provided geographic coordinates.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class MKReverseGeocodingRequest
```

## Discussion

Use this class to look up an address by a coordinate you provide. This example shows how to use a [`Task`](../swift/task.md) modifier on a SwiftUI view to reverse geocodes an array of coordinates to the corresponding addresses that MapKit returns in an array of [`MKMapItem`](mkmapitem.md) objects.

```swift

    struct MyReverseGeocoderView: View {


    let fountainCoordinates = [
        CLLocation(latitude: 39.042617, longitude: -94.587526),
        CLLocation(latitude: 40.774313, longitude: -73.970835),
        CLLocation(latitude: -33.870986, longitude: 151.211786), 
        CLLocation(latitude: 41.875790, longitude: -87.618953),
        ]


        // An array that holds resolved information about the fountains.
        @State var fountains: [MKMapItem] = []


        var body: some View {
        // SwiftUI body views
        }
        .task {
            var fountainMapItems = [MKMapItem]()
            for coordinate in fountainCoordinates {
                if let request = MKReverseGeocodingRequest(location: coordinate) {
                    let mapitems = try? await request.mapItems
                    if let mapitem = mapitems?.first {
                        fountainMapItems.append(mapitem)
                    }
                }
            }
            fountains = fountainMapItems
            // The fountains `MKMapItems` array contains information describing 
            // details about the following places based on the provided coordinates:
            //
            // Mill Creek Park Fountain, Kansas City, Missouri
            // Bethesda Terrace Fountain, Central Park, New York City
            // Archibald Fountain, Sydney, Australia
            // Buckingham Fountain, Chicago, Illinois
        }
    }
```

## Topics

### Creating a request object

- [`init(location:)`](mkreversegeocodingrequest/init(location_)~2e6dae.md) — Initializes a new reverse geocoder request object with the provided location.

### Getting the reverse geocoder’s state

- [`isLoading`](mkreversegeocodingrequest/isloading.md) — A Boolean value that indicates whether the current reverse geocoding request is in a loading state.
- [`isCancelled`](mkreversegeocodingrequest/iscancelled.md) — A Boolean value that indicates whether the current reverse geocoding request is in a cancelled state.
- [`location`](mkreversegeocodingrequest/location.md) — The location provided to the initializer.

### Controlling the reverse geocoder’s operation

- [`cancel()`](mkreversegeocodingrequest/cancel().md) — A method you call to cancel a reverse geocoding request that’s in progress.

### Getting information about map items and the reverse geocoder’s locale’

- [`getMapItems(completionHandler:)`](mkreversegeocodingrequest/getmapitems(completionhandler_)~2f971b.md) — Returns the map items relevant to the reverse geocoded location.
- [`preferredLocale`](mkreversegeocodingrequest/preferredlocale.md) — A value that indicates the preferred locale for the addresses the request returns, or `nil` if the framework should use the device locale.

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

### Geocoding

- [`MKGeocodingRequest`](mkgeocodingrequest.md) — A class that looks up a geographic coordinate using the provided string.
