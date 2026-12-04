---
title: "routes"
path: /documentation/mapkit/mkdirections/response/routes
url: https://developer.apple.com/documentation/mapkit/mkdirections/response/routes
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# routes

*Instance Property*

An array of route objects representing the directions between the start and end points.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var routes: [MKRoute] { get }
```

## Discussion

The array contains one or more [`MKRoute`](../../mkroute.md) objects, each of which represents a possible set of directions for the user to follow. If you don’t request alternate routes in the original directions request, this array contains at most one object.

Each route object contains geometry information that you can use to display that route on your app’s map view. Routes may also contain additional information that’s relevant to that particular route, such as the expected travel time and any trip advisory notices.
