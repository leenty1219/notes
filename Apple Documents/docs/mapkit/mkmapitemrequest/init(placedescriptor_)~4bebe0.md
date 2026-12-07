---
title: "init(placeDescriptor:)"
path: /documentation/mapkit/mkmapitemrequest/init(placedescriptor:)
url: https://developer.apple.com/documentation/mapkit/mkmapitemrequest/init(placedescriptor:)
kind: init
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(placeDescriptor:)

*Initializer*

Creates a new map item request with the specified place descriptor

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
convenience init(placeDescriptor: PlaceDescriptor)
```

## Parameters

- `placeDescriptor`: The [`PlaceDescriptor`](../../geotoolbox/placedescriptor.md) the system should use to try to resolve information about desired map location. This parameter can’t be `nil`.

## Return Value

An initialized map item object.

## Discussion

Use this method to create a `MKMapItemRequest` from a [`PlaceDescriptor`](../../geotoolbox/placedescriptor.md) which you can then attempt to resolve asynchronously as shown here.

```swift
    Task {
        do {
            let request = MKMapItemRequest(placeDescriptor: descriptor)
            mapItem = try await request.mapItem
        } catch {
            handleLoadError(error, for: descriptor)
        }
    }
```
