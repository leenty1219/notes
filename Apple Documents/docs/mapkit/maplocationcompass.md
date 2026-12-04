---
title: "MapLocationCompass"
path: /documentation/mapkit/maplocationcompass
url: https://developer.apple.com/documentation/mapkit/maplocationcompass
kind: struct
module: MapKit
platforms: "watchOS 10.0+"
---

# MapLocationCompass

*Structure*

A view that displays a combined user location button and map compass.

**Availability:** watchOS 10.0+

```swift
@MainActor @preconcurrency struct MapLocationCompass
```

## Overview

In watchOS 10 and later, this view displays a combined [`MapUserLocationButton`](mapuserlocationbutton.md) and [`MapCompass`](mapcompass.md) control. When the map camera has a heading of zero (where north is up), this view shows the user location button. When the map camera is in a rotated state, it shows a compass.

Use `MapLocationCompass` in conjunction with [`Map`](map.md) as a standalone view, as shown in this example:

```swift
    struct LocationCompassTestView: View {
        @Namespace var mapScope

        var body: some View {
            VStack {
                Map(scope: mapScope)
                MapLocationCompass(scope: mapScope)
            }
            .mapScope(mapScope)
        }
    }
```

You can also use `MapLocationCompass` in conjunction with the [`mapControls(_:)`](../swiftui/view/mapcontrols(__)~35e3ef.md) modifier. For example:

```swift
    Map()
        .mapControls {
            MapLocationCompass()
        }
```

## Topics

### Creating a map loction compass

- [`init(scope:)`](maplocationcompass/init(scope_)~f9753e.md) — Creates a new map location compass with the provided scope.

### Managing map control sizing and visibility

- [`mapControlVisibility(_:)`](../swiftui/view/mapcontrolvisibility(__)~f513bc.md) — Configures all Map controls in the environment to have the specified visibility
- [`mapControls(_:)`](../swiftui/view/mapcontrols(__)~35e3ef.md) — Configures all `Map` views in the associated environment to have standard size and position controls

### Setting the namespace Identifier

- [`mapScope(_:)`](../swiftui/view/mapscope(__)~a2e17a.md) — Creates a mapScope that SwiftUI uses to connect map controls to an associated map.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`View`](../swiftui/view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Map controls

- [`MapCompass`](mapcompass.md) — A view that reflects the current orientation of the associated map.
- [`MapPitchSlider`](mappitchslider.md) — A slider control that allows a person to change the pitch of the map.
- [`MapPitchToggle`](mappitchtoggle.md) — A button that sets the pitch of the associated map.
- [`MapScaleView`](mapscaleview.md) — Displays a legend with distance information for the associated map.
- [`MapUserLocationButton`](mapuserlocationbutton.md) — A button that sets the framing of the associated map to the user location.
- [`MapZoomStepper`](mapzoomstepper.md) — Buttons a person uses to adjust the zoom level of the map.
