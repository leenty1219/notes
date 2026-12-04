---
title: "MapReader"
path: /documentation/mapkit/mapreader
url: https://developer.apple.com/documentation/mapkit/mapreader
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapReader

*Structure*

A container view that defines its contents as a function of information about the first contained map.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency struct MapReader<Content> where Content : View
```

## Overview

The map reader’s content builder receives a [`MapProxy`](mapproxy.md) instance. You can use this instance to get the information you’ll need to convert between a [`MapCamera`](mapcamera.md) and a [`MKMapRect`](mkmaprect.md) or [`MKCoordinateRegion`](mkcoordinateregion.md).

## Topics

### Creating a map reader

- [`init(content:)`](mapreader/init(content_)~f6279a.md) — Creates an instance that allows view content to reference information about a contained map.

### Managing Look Around view presentation

- [`lookAroundViewer(isPresented:initialScene:allowsNavigation:showsRoadLabels:pointsOfInterest:onDismiss:)`](../swiftui/view/lookaroundviewer(ispresented_initialscene_allowsnavigation_showsroadlabels_pointsofinterest_ondismiss_)~0d4009.md)
- [`lookAroundViewer(isPresented:scene:allowsNavigation:showsRoadLabels:pointsOfInterest:onDismiss:)`](../swiftui/view/lookaroundviewer(ispresented_scene_allowsnavigation_showsroadlabels_pointsofinterest_ondismiss_)~ffa837.md)

### Managing map controls

- [`mapControlVisibility(_:)`](../swiftui/view/mapcontrolvisibility(__)~f513bc.md) — Configures all Map controls in the environment to have the specified visibility
- [`mapControls(_:)`](../swiftui/view/mapcontrols(__)~35e3ef.md) — Configures all `Map` views in the associated environment to have standard size and position controls

### Managing the camera

- [`mapCameraKeyframeAnimator(trigger:keyframes:)`](../swiftui/view/mapcamerakeyframeanimator(trigger_keyframes_)~bcb607.md) — Uses the given keyframes to animate the camera of a `Map` when the given trigger value changes.
- [`onMapCameraChange(frequency:_:)`](../swiftui/view/onmapcamerachange(frequency___)-2pcga~874702.md) — Performs an action when Map camera framing changes
- [`onMapCameraChange(frequency:_:)`](../swiftui/view/onmapcamerachange(frequency___)~a09021.md) — Performs an action when Map camera framing changes

### Managing feature selection

- [`mapFeatureSelectionContent(content:)`](../swiftui/view/mapfeatureselectioncontent(content_)~618508.md) — Specifies a custom presentation for the currently selected feature.
- [`mapFeatureSelectionDisabled(_:)`](../swiftui/view/mapfeatureselectiondisabled(__)~904fe5.md) — Specifies which map features should have selection disabled.

### Setting the namespace Identifier

- [`mapScope(_:)`](../swiftui/view/mapscope(__)~a2e17a.md) — Creates a mapScope that SwiftUI uses to connect map controls to an associated map.

### Setting the map style

- [`mapStyle(_:)`](../swiftui/view/mapstyle(__)~b7ba58.md) — Specifies the map style to be used.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`View`](../swiftui/view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Structures

- [`DefaultUserAnnotationContent`](defaultuserannotationcontent.md) — A structure that represents the view to show at the user’s location on the map.
- [`EmptyMapContent`](emptymapcontent.md) — A map content element that doesn’t contain any content.
- [`MapProxy`](mapproxy.md) — A proxy for accessing sizing information about a given map view.
- [`TupleMapContent`](tuplemapcontent.md) — A view created from a Swift tuple of map content values.
- [`MapSelectableContentView`](mapselectablecontentview.md)
