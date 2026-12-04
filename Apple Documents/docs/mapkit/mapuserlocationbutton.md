---
title: "MapUserLocationButton"
path: /documentation/mapkit/mapuserlocationbutton
url: https://developer.apple.com/documentation/mapkit/mapuserlocationbutton
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapUserLocationButton

*Structure*

A button that sets the framing of the associated map to the user location.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency struct MapUserLocationButton
```

## Overview

Use `MapUserLocationButton` in conjunction with [`Map`](map.md) as a stand alone view, as shown in this example:

```swift
    struct LocationButtonTestView: View {
        @Namespace var mapScope
        var body: some View {
            VStack {
                Map(scope: mapScope)
                MapUserLocationButton(scope: mapScope)
            }
            .mapScope(mapScope)
        }
    }
```

You can also use `MapUserLocationButton` in conjunction with the [`mapControls(_:)`](../swiftui/view/mapcontrols(__)~35e3ef.md) modifier as shown in this example:

```swift
    Map()
        .mapControls {
            MapUserLocationButton()
        }
```

## Topics

### Creating a map user location button

- [`init(scope:)`](mapuserlocationbutton/init(scope_)~f9753e.md) — Creates a new user location button with the scope you specify.

### Managing map control sizing and visibility

- [`mapControlVisibility(_:)`](../swiftui/view/mapcontrolvisibility(__)~f513bc.md) — Configures all Map controls in the environment to have the specified visibility
- [`mapControls(_:)`](../swiftui/view/mapcontrols(__)~35e3ef.md) — Configures all `Map` views in the associated environment to have standard size and position controls
- [`controlSize(_:)`](../swiftui/view/controlsize(__)~963d33.md) — Sets the size for controls within this view.

### Setting the namespace Identifier

- [`mapScope(_:)`](../swiftui/view/mapscope(__)~a2e17a.md) — Creates a mapScope that SwiftUI uses to connect map controls to an associated map.

### Setting the tint and border shape

- [`buttonBorderShape(_:)`](../swiftui/view/buttonbordershape(__)~afeaba.md) — Sets the border shape for buttons in this view.
- [`tint(_:)`](mapcontent/tint(__)~6a3e35.md) — The tint shape style to apply to map content.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`View`](../swiftui/view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Map controls

- [`MapCompass`](mapcompass.md) — A view that reflects the current orientation of the associated map.
- [`MapLocationCompass`](maplocationcompass.md) — A view that displays a combined user location button and map compass.
- [`MapPitchSlider`](mappitchslider.md) — A slider control that allows a person to change the pitch of the map.
- [`MapPitchToggle`](mappitchtoggle.md) — A button that sets the pitch of the associated map.
- [`MapScaleView`](mapscaleview.md) — Displays a legend with distance information for the associated map.
- [`MapZoomStepper`](mapzoomstepper.md) — Buttons a person uses to adjust the zoom level of the map.
