---
title: "MapAnnotation"
path: /documentation/mapkit/mapannotation
url: https://developer.apple.com/documentation/mapkit/mapannotation
kind: struct
module: MapKit
platforms: "iOS 14.0+ (deprecated 17.0), iPadOS 14.0+ (deprecated 17.0), Mac Catalyst 14.0+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), tvOS 14.0+ (deprecated 17.0), visionOS, watchOS 7.0+ (deprecated 10.0)"
---

# MapAnnotation

*Structure*

A customizable annotation that marks a map location.

**Availability:** iOS 14.0+ (deprecated 17.0), iPadOS 14.0+ (deprecated 17.0), Mac Catalyst 14.0+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), tvOS 14.0+ (deprecated 17.0), visionOS, watchOS 7.0+ (deprecated 10.0)

```swift
struct MapAnnotation<Content> where Content : View
```

## Overview

Use [`MapAnnotation`](mapannotation.md) to declare the layout of the view that MapKit uses for the annotation. Create a [`Map`](map.md) and display annotations by returning a view that conforms to [`MapAnnotationProtocol`](mapannotationprotocol.md) from the trailing closure of [`init(coordinateRegion:interactionModes:showsUserLocation:userTrackingMode:annotationItems:annotationContent:)`](map/init(coordinateregion_interactionmodes_showsuserlocation_usertrackingmode_annotationitems_annotationcontent_)~4478c5.md) or [`init(mapRect:interactionModes:showsUserLocation:userTrackingMode:annotationItems:annotationContent:)`](map/init(maprect_interactionmodes_showsuserlocation_usertrackingmode_annotationitems_annotationcontent_)~0bab15.md). Items you provide as a collection to the source  annotations need to conform to [`Identifiable`](../swift/identifiable.md).

For example, the following code displays a map and a single annotation:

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

struct CustomAnnotationMapView: View {
    let place: IdentifiablePlace
    @State var region: MKCoordinateRegion

    var body: some View {
        Map(coordinateRegion: $region,
            annotationItems: [place]
        ) { place in
            MapAnnotation(coordinate: place.location) {
                Rectangle().stroke(Color.blue)
                .frame(width: 20, height: 20)
            }
        }
    }
}
```

## Topics

### Creating a map annotation

- [`init(coordinate:anchorPoint:content:)`](mapannotation/init(coordinate_anchorpoint_content_)~d97fdc.md) — Creates a custom annotation that provides a SwiftUI view to display at the map location that you specify. *(deprecated)*

## Relationships

### Conforms To

- [`MapAnnotationProtocol`](mapannotationprotocol.md) — A protocol that represents the possible return types of annotations.

## See Also

### Structures

- [`MapMarker`](mapmarker.md) — A balloon-shaped annotation used to indicate the location on a map. *(deprecated)*
- [`MapPin`](mappin.md) — A pin-shaped annotation used to indicate a location on a map. *(deprecated)*
