---
title: "Map"
path: /documentation/mapkit/map
url: https://developer.apple.com/documentation/mapkit/map
kind: struct
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# Map

*Structure*

A view that displays an embedded map interface.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
@MainActor @preconcurrency struct Map<Content> where Content : View
```

## Overview

Use this SwiftUI view to display a `Map` with markers, annotations, and custom content you provide. You can configure the `Map` to optionally display the user’s location, track a location, and display various controls to allow them to interact with and control the map’s display. The following example displays a map of downtown San Francisco that shows different markers, and an annotation with custom view content at specific locations:

```swift
    struct ContentView: View {
        var body: some View {
            Map {
                Marker("San Francisco City Hall", coordinate: cityHallLocation)
                    .tint(.orange)
                Marker("San Francisco Public Library", coordinate: publicLibraryLocation)
                    .tint(.blue)
                Annotation("Diller Civic Center Playground", coordinate: playgroundLocation) {
                    ZStack {
                        RoundedRectangle(cornerRadius: 5)
                            .fill(Color.yellow)
                        Text("🛝")
                            .padding(5)
                    }
                }
            }
            .mapControlVisibility(.hidden)
        }
    }
```

You create markers, annotations, and overlays using [`MapContentBuilder`](mapcontentbuilder.md) with any of several [`MapContent`](mapcontent.md) types including:

- [`Annotation`](annotation.md)
- [`UserAnnotation`](userannotation.md)
- [`Marker`](marker.md)
- [`MapCircle`](mapcircle.md)
- [`MapPolygon`](mappolygon.md)
- [`MapPolyline`](mappolyline.md)

You can also add a variety of controls to allow a person to interact with the map to change the map’s scale, display or hide the device’s current location, and so on:

- [`MapCompass`](mapcompass.md)
- [`MapPitchToggle`](mappitchtoggle.md)
- [`MapPitchSlider`](mappitchslider.md)
- [`MapScaleView`](mapscaleview.md)
- [`MapUserLocationButton`](mapuserlocationbutton.md)
- [`MapZoomStepper`](mapzoomstepper.md)

## Topics

### Creating a map

- [`init(bounds:interactionModes:scope:)`](map/init(bounds_interactionmodes_scope_)~570a44.md) — Creates a new, empty map with the bounds, interaction modes, and scope you provide.
- [`init(bounds:interactionModes:scope:content:)`](map/init(bounds_interactionmodes_scope_content_)~ef9a3a.md) — Creates a new map with the bounds, interaction modes, scope, and content you provide.
- [`init(bounds:interactionModes:selection:scope:)`](map/init(bounds_interactionmodes_selection_scope_)-11lec~b96f8c.md) — Creates a new, empty map with the bounds, interaction modes, a binding to a map feature, and scope you provide.
- [`init(bounds:interactionModes:selection:scope:)`](map/init(bounds_interactionmodes_selection_scope_)-236di~ba02fa.md) — Creates a new, empty map with the bounds, interaction modes, the selected map feature, and scope you provide.
- [`init(bounds:interactionModes:selection:scope:content:)`](map/init(bounds_interactionmodes_selection_scope_content_)-28wns~a508e6.md) — Creates a new map with the bounds, interaction modes, selected map feature, scope, and map content you provide.
- [`init(bounds:interactionModes:selection:scope:content:)`](map/init(bounds_interactionmodes_selection_scope_content_)-2tdbr~9f191c.md) — Creates a new map with the bounds, interaction modes, selected value, scope, and map content you provide.
- [`init(initialPosition:bounds:interactionModes:scope:)`](map/init(initialposition_bounds_interactionmodes_scope_)~2d5824.md) — Creates a new, empty map with the initial camera position, bounds, interaction modes, and scope you provide.
- [`init(initialPosition:bounds:interactionModes:scope:content:)`](map/init(initialposition_bounds_interactionmodes_scope_content_)~3a10cd.md) — Creates a new map with the initial camera position, bounds, interaction modes, scope, and map content you provide.
- [`init(initialPosition:bounds:interactionModes:selection:scope:)`](map/init(initialposition_bounds_interactionmodes_selection_scope_)~771ede.md) — Creates a new, empty map with the initial camera position, bounds, interaction modes, selected map feature, and scope you provide.
- [`init(initialPosition:bounds:interactionModes:selection:scope:content:)`](map/init(initialposition_bounds_interactionmodes_selection_scope_content_)-9feos~e70eed.md) — Creates a new map with the initial camera position, bounds, interaction modes, selected map feature, scope, and content you provide.
- [`init(initialPosition:bounds:interactionModes:selection:scope:content:)`](map/init(initialposition_bounds_interactionmodes_selection_scope_content_)-451vp~795689.md) — Creates a new map with the initial camera position, bounds, interaction modes, selected map feature, scope, and content you provide.
- [`init(position:bounds:interactionModes:scope:)`](map/init(position_bounds_interactionmodes_scope_)~794d1d.md) — Creates a new, empty map with the initial camera position, bounds, interaction modes, and scope you provide.
- [`init(position:bounds:interactionModes:scope:content:)`](map/init(position_bounds_interactionmodes_scope_content_)~d4eedf.md) — Creates a new map with the initial camera position, bounds, interaction modes, scope, and content you provide.
- [`init(position:bounds:interactionModes:selection:scope:)`](map/init(position_bounds_interactionmodes_selection_scope_)~9bfc07.md) — Creates a new map with the initial camera position, bounds, interaction modes, scope, and content you provide.
- [`init(position:bounds:interactionModes:selection:scope:content:)`](map/init(position_bounds_interactionmodes_selection_scope_content_)-47y4p~781ac5.md) — Creates a new map with the initial camera position, bounds, interaction modes, selected feature, scope, and content you provide.
- [`init(position:bounds:interactionModes:selection:scope:content:)`](map/init(position_bounds_interactionmodes_selection_scope_content_)-9xq1q~c57e81.md) — Creates a new map with the initial camera position, bounds, interaction modes, selected feature, scope, and content you provide.
- [`MapInteractionModes`](mapinteractionmodes.md) — Options that indicate the user interactions that the map responds to.

### Managing feature selection

- [`mapFeatureSelectionContent(content:)`](../swiftui/view/mapfeatureselectioncontent(content_)~618508.md) — Specifies a custom presentation for the currently selected feature.
- [`mapFeatureSelectionDisabled(_:)`](../swiftui/view/mapfeatureselectiondisabled(__)~904fe5.md) — Specifies which map features should have selection disabled.

### Managing Look Around view presentation

- [`lookAroundViewer(isPresented:initialScene:allowsNavigation:showsRoadLabels:pointsOfInterest:onDismiss:)`](../swiftui/view/lookaroundviewer(ispresented_initialscene_allowsnavigation_showsroadlabels_pointsofinterest_ondismiss_)~0d4009.md)
- [`lookAroundViewer(isPresented:scene:allowsNavigation:showsRoadLabels:pointsOfInterest:onDismiss:)`](../swiftui/view/lookaroundviewer(ispresented_scene_allowsnavigation_showsroadlabels_pointsofinterest_ondismiss_)~ffa837.md)

### Managing map control sizing and visibility

- [`mapControlVisibility(_:)`](../swiftui/view/mapcontrolvisibility(__)~f513bc.md) — Configures all Map controls in the environment to have the specified visibility
- [`mapControls(_:)`](../swiftui/view/mapcontrols(__)~35e3ef.md) — Configures all `Map` views in the associated environment to have standard size and position controls

### Managing the camera

- [`mapCameraKeyframeAnimator(trigger:keyframes:)`](../swiftui/view/mapcamerakeyframeanimator(trigger_keyframes_)~bcb607.md) — Uses the given keyframes to animate the camera of a `Map` when the given trigger value changes.
- [`onMapCameraChange(frequency:_:)`](../swiftui/view/onmapcamerachange(frequency___)-2pcga~874702.md) — Performs an action when Map camera framing changes
- [`onMapCameraChange(frequency:_:)`](../swiftui/view/onmapcamerachange(frequency___)~a09021.md) — Performs an action when Map camera framing changes

### Setting the namespace Identifier

- [`mapScope(_:)`](../swiftui/view/mapscope(__)~a2e17a.md) — Creates a mapScope that SwiftUI uses to connect map controls to an associated map.

### Setting the map style

- [`mapStyle(_:)`](../swiftui/view/mapstyle(__)~b7ba58.md) — Specifies the map style to be used.

### Deprecated

- [Deprecated Symbols](deprecated-symbols.md) — Map protocols and view modifiers that are no longer supported.

### Displaying place information

- [`mapFeatureSelectionAccessory(_:)`](../swiftui/view/mapfeatureselectionaccessory(__)~57f8bf.md) — Specifies the selection accessory to display for a `MapFeature`
- [`mapItemDetailSelectionAccessory(_:)`](mapcontent/mapitemdetailselectionaccessory(__)~6f126e.md) — Specifies the selection accessory to display for the selected map item content.

### Initializers

- [`init(bounds:interactionModes:selection:scope:content:)`](map/init(bounds_interactionmodes_selection_scope_content_)-335qt~959717.md)
- [`init(initialPosition:bounds:interactionModes:selection:scope:content:)`](map/init(initialposition_bounds_interactionmodes_selection_scope_content_)-2u4ry~191c88.md)
- [`init(position:bounds:interactionModes:selection:scope:content:)`](map/init(position_bounds_interactionmodes_selection_scope_content_)-96bhq~c6828c.md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`View`](../swiftui/view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Essentials

- [`MapStyle`](mapstyle.md) — A style that you can apply to a map.
