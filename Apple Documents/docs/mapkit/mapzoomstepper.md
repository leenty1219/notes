---
title: "MapZoomStepper"
path: /documentation/mapkit/mapzoomstepper
url: https://developer.apple.com/documentation/mapkit/mapzoomstepper
kind: struct
module: MapKit
platforms: "Mac Catalyst 14.0+, macOS 14.0+"
---

# MapZoomStepper

*Structure*

Buttons a person uses to adjust the zoom level of the map.

**Availability:** Mac Catalyst 14.0+, macOS 14.0+

```swift
@MainActor @preconcurrency struct MapZoomStepper
```

## Overview

You typically use [`MapZoomStepper`](mapzoomstepper.md) with [`Map`](map.md) as a stand alone view, as shown in the following example:

```swift
    struct ZoomStepperTestView: View {
        @Namespace var mapScope
        var body: some View {
            VStack {
                Map(scope: mapScope)
                MapZoomStepper(scope: mapScope)
            }
            .mapScope(mapScope)
        }
    }
```

You can also use a MapZoomStepper in conjunction with the [`mapControls(_:)`](../swiftui/view/mapcontrols(__)~35e3ef.md) modifier, as show in here:

```swift
    Map()
        .mapControls {
            MapZoomStepper()
        }
```

## Topics

### Creating a zoom stepper

- [`init(scope:)`](mapzoomstepper/init(scope_)~f9753e.md) — Creates a new zoom stepper with the scope you specify.

### Managing map control sizing and visibility

- [`mapControlVisibility(_:)`](../swiftui/view/mapcontrolvisibility(__)~f513bc.md) — Configures all Map controls in the environment to have the specified visibility
- [`mapControls(_:)`](../swiftui/view/mapcontrols(__)~35e3ef.md) — Configures all `Map` views in the associated environment to have standard size and position controls
- [`controlSize(_:)`](../swiftui/view/controlsize(__)~963d33.md) — Sets the size for controls within this view.

### Setting the namespace identifier

- [`mapScope(_:)`](../swiftui/view/mapscope(__)~a2e17a.md) — Creates a mapScope that SwiftUI uses to connect map controls to an associated map.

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
- [`MapUserLocationButton`](mapuserlocationbutton.md) — A button that sets the framing of the associated map to the user location.
