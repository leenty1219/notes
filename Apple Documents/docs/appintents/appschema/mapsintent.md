---
title: "AppSchema.MapsIntent"
path: /documentation/appintents/appschema/mapsintent
url: https://developer.apple.com/documentation/appintents/appschema/mapsintent
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.MapsIntent

*Protocol*

Identifies intent schemas in the maps domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol MapsIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`reportIncident`](mapsintent/reportincident.md) — An intent schema that reports a traffic incident on the route.
- [`shareETA`](mapsintent/shareeta.md) — An intent schema that shares ETA to a contact while navigating.
- [`startNavigation`](mapsintent/startnavigation.md) — An intent schema that starts navigation.
- [`stopNavigation`](mapsintent/stopnavigation.md) — An intent schema that ends navigation.
- [`stopShareETA`](mapsintent/stopshareeta.md) — An intent schema that stops sharing ETA.
- [`updateNavigationWaypoints`](mapsintent/updatenavigationwaypoints.md) — An intent schema that updates the list of waypoints for a navigation session.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)

## See Also

### Actions

- [`reportIncident`](mapsintent/reportincident.md) — An intent schema that reports a traffic incident on the route.
- [`shareETA`](mapsintent/shareeta.md) — An intent schema that shares ETA to a contact while navigating.
- [`startNavigation`](mapsintent/startnavigation.md) — An intent schema that starts navigation.
- [`stopNavigation`](mapsintent/stopnavigation.md) — An intent schema that ends navigation.
- [`stopShareETA`](mapsintent/stopshareeta.md) — An intent schema that stops sharing ETA.
- [`updateNavigationWaypoints`](mapsintent/updatenavigationwaypoints.md) — An intent schema that updates the list of waypoints for a navigation session.
