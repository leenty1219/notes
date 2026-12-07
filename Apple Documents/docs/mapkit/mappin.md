---
title: "MapPin"
path: /documentation/mapkit/mappin
url: https://developer.apple.com/documentation/mapkit/mappin
kind: struct
module: MapKit
platforms: "iOS 14.0+ (deprecated 16.0), iPadOS 14.0+ (deprecated 16.0), Mac Catalyst 14.0+ (deprecated 16.0), macOS 11.0+ (deprecated 13.0), tvOS 14.0+ (deprecated 16.0), visionOS, watchOS 7.0+ (deprecated 9.0)"
---

# MapPin

*Structure*

A pin-shaped annotation used to indicate a location on a map.

**Availability:** iOS 14.0+ (deprecated 16.0), iPadOS 14.0+ (deprecated 16.0), Mac Catalyst 14.0+ (deprecated 16.0), macOS 11.0+ (deprecated 13.0), tvOS 14.0+ (deprecated 16.0), visionOS, watchOS 7.0+ (deprecated 9.0)

```swift
struct MapPin
```

## Overview

Create a [`Map`](map.md) and display pin annotations by returning a view that conforms to [`MapAnnotationProtocol`](mapannotationprotocol.md), such as [`MapPin`](mappin.md), from the trailing closure of [`init(coordinateRegion:interactionModes:showsUserLocation:userTrackingMode:annotationItems:annotationContent:)`](map/init(coordinateregion_interactionmodes_showsuserlocation_usertrackingmode_annotationitems_annotationcontent_)~4478c5.md) or [`init(mapRect:interactionModes:showsUserLocation:userTrackingMode:annotationItems:annotationContent:)`](map/init(maprect_interactionmodes_showsuserlocation_usertrackingmode_annotationitems_annotationcontent_)~0bab15.md). Items you provide as a collection to the source annotations need to conform to [`Identifiable`](../swift/identifiable.md).

For example, the following code displays a map with a pin annotation:

```swift
struct IdentifiablePlace: Identifiable {
    let id: UUID
    let location: CLLocationCoordinate2D
    init(id: UUID = UUID(), lat: Double, long: Double) {
        self.id = id
        self.location = CLLocationCoordinate2D(
            latitude: lat,
            longitude: long)
    }
}

struct PinAnnotationMapView: View {
    let place: IdentifiablePlace
    @State var region: MKCoordinateRegion

    var body: some View {
        Map(coordinateRegion: $region,
            annotationItems: [place])
        { place in
            MapPin(coordinate: place.location,
                   tint: Color.purple)
        }
    }
}
```

## Topics

### Creating a map pin

- [`init(coordinate:tint:)`](mappin/init(coordinate_tint_)~43bfe0.md) — Creates a map pin at the map location that you specify. *(deprecated)*

## Relationships

### Conforms To

- [`MapAnnotationProtocol`](mapannotationprotocol.md) — A protocol that represents the possible return types of annotations.
