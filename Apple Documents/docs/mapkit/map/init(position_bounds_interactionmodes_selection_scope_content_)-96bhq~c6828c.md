---
title: "init(position:bounds:interactionModes:selection:scope:content:)"
path: /documentation/mapkit/map/init(position:bounds:interactionmodes:selection:scope:content:)-96bhq
url: https://developer.apple.com/documentation/mapkit/map/init(position:bounds:interactionmodes:selection:scope:content:)-96bhq
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS"
---

# init(position:bounds:interactionModes:selection:scope:content:)

*Initializer*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS

```swift
@MainActor @preconcurrency init<SelectedValue, C>(position: Binding<MapCameraPosition>, bounds: MapCameraBounds? = nil, interactionModes: MapInteractionModes = .all, selection: Binding<SelectedValue?>, scope: Namespace.ID? = nil, @MapContentBuilder content: () -> C) where Content == MapSelectableContentView<SelectedValue, C>, SelectedValue : MapSelectable, C : MapContent
```
