---
title: "MapContentView"
path: /documentation/mapkit/mapcontentview
url: https://developer.apple.com/documentation/mapkit/mapcontentview
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapContentView

*Structure*

A view that contains content that displays on a map at a specific position, and that responds to specific interactions you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency struct MapContentView<SelectionValue, Content> where SelectionValue : Hashable, Content : MapContent
```

## Topics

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

### Setting the visibility of the title and subtitle

- [`annotationTitles(_:)`](mapcontent/annotationtitles(__)~71021f.md) — Sets the visibility of titles for markers and annotations.
- [`annotationSubtitles(_:)`](mapcontent/annotationsubtitles(__)~eec8a5.md) — Sets the visibility of subtitles for markers and annotations.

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

### Protocols

- [`DynamicMapContent`](dynamicmapcontent.md) — A  type of view that generates views from an underlying collection of data.
- [`MapContent`](mapcontent.md) — A protocol used to construct map content such as controls, markers, and annotations.
- [`MapContentBuilder`](mapcontentbuilder.md) — A result builder that creates map content from closures you provide.
