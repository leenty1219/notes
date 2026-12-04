---
title: "MapScaleView"
path: /documentation/mapkit/mapscaleview
url: https://developer.apple.com/documentation/mapkit/mapscaleview
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS"
---

# MapScaleView

*Structure*

Displays a legend with distance information for the associated map.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS

```swift
@MainActor @preconcurrency struct MapScaleView
```

## Overview

You can use this with [`Map`](map.md) as a standalone view, for example:

```swift
    struct ScaleTestView: View {
        @Namespace var mapScope

        var body: some View {
            VStack {
                Map(scope: mapScope)
                MapCompass(scope: mapScope)
            }
            .mapScope(mapScope)
        }
    }
```

The scale indicator grows and shrinks (although visually, its frame is static) based on the zoom level of the map. By default the leading edge remains anchored and the trailing edge moves as the scale changes. If the scale is trailing aligned, then it may be more visually appealing to anchor the `ScaleView` to the trailing edge

```swift
    ZStack(alignment: .trailing) {
        Map(mapScope)
        MapScaleView(anchorEdge: .trailing, scope: mapScope)
    }
    .mapScope(mapScope)
```

You can also use `MapScaleView` with the [`mapControls(_:)`](../swiftui/view/mapcontrols(__)~35e3ef.md) modifier, as shown in this example:

```swift
    Map()
        .mapControls {
            MapScaleView()
        }
```

## Topics

### Creating a map scale view

- [`init(anchorEdge:scope:)`](mapscaleview/init(anchoredge_scope_)~6f89c3.md) — Creates a map scale view.
- [`init(alignment:scope:)`](mapscaleview/init(alignment_scope_)~c6ffd6.md) — Creates a scale view with the provided alignment and scope.

### Managing map control sizing and visibility

- [`mapControlVisibility(_:)`](../swiftui/view/mapcontrolvisibility(__)~f513bc.md) — Configures all Map controls in the environment to have the specified visibility
- [`mapControls(_:)`](../swiftui/view/mapcontrols(__)~35e3ef.md) — Configures all `Map` views in the associated environment to have standard size and position controls
- [`controlSize(_:)`](../swiftui/view/controlsize(__)~963d33.md) — Sets the size for controls within this view.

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
- [`MapLocationCompass`](maplocationcompass.md) — A view that displays a combined user location button and map compass.
- [`MapPitchSlider`](mappitchslider.md) — A slider control that allows a person to change the pitch of the map.
- [`MapPitchToggle`](mappitchtoggle.md) — A button that sets the pitch of the associated map.
- [`MapUserLocationButton`](mapuserlocationbutton.md) — A button that sets the framing of the associated map to the user location.
- [`MapZoomStepper`](mapzoomstepper.md) — Buttons a person uses to adjust the zoom level of the map.
