---
title: "init(initialPosition:bounds:interactionModes:selection:scope:content:)"
path: /documentation/mapkit/map/init(initialposition:bounds:interactionmodes:selection:scope:content:)-451vp
url: https://developer.apple.com/documentation/mapkit/map/init(initialposition:bounds:interactionmodes:selection:scope:content:)-451vp
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(initialPosition:bounds:interactionModes:selection:scope:content:)

*Initializer*

Creates a new map with the initial camera position, bounds, interaction modes, selected map feature, scope, and content you provide.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency init<SelectedValue, C>(initialPosition: MapCameraPosition, bounds: MapCameraBounds? = nil, interactionModes: MapInteractionModes = .all, selection: Binding<SelectedValue?>, scope: Namespace.ID? = nil, @MapContentBuilder content: () -> C) where Content == MapContentView<SelectedValue, C>, SelectedValue : Hashable, C : MapContent
```

## Parameters

- `initialPosition`: The initial [`MapCameraPosition`](../mapcameraposition.md).
- `bounds`: The [`MapCameraBounds`](../mapcamerabounds.md) that define the camera’s view of the map.
- `interactionModes`: The [`MapInteractionModes`](../mapinteractionmodes.md) that describe ways a person can interact with the map.
- `selection`: A binding to a [`MapFeature`](../mapfeature.md) that represents a person’s selection.
- `scope`: The map’s [`Namespace.ID`](../../swiftui/namespace/id.md).
- `content`: A [`MapContent`](../mapcontent.md) content builder that supplies the map’s content.

## See Also

### Creating a map

- [`init(bounds:interactionModes:scope:)`](init(bounds_interactionmodes_scope_)~570a44.md) — Creates a new, empty map with the bounds, interaction modes, and scope you provide.
- [`init(bounds:interactionModes:scope:content:)`](init(bounds_interactionmodes_scope_content_)~ef9a3a.md) — Creates a new map with the bounds, interaction modes, scope, and content you provide.
- [`init(bounds:interactionModes:selection:scope:)`](init(bounds_interactionmodes_selection_scope_)-11lec~b96f8c.md) — Creates a new, empty map with the bounds, interaction modes, a binding to a map feature, and scope you provide.
- [`init(bounds:interactionModes:selection:scope:)`](init(bounds_interactionmodes_selection_scope_)-236di~ba02fa.md) — Creates a new, empty map with the bounds, interaction modes, the selected map feature, and scope you provide.
- [`init(bounds:interactionModes:selection:scope:content:)`](init(bounds_interactionmodes_selection_scope_content_)-28wns~a508e6.md) — Creates a new map with the bounds, interaction modes, selected map feature, scope, and map content you provide.
- [`init(bounds:interactionModes:selection:scope:content:)`](init(bounds_interactionmodes_selection_scope_content_)-2tdbr~9f191c.md) — Creates a new map with the bounds, interaction modes, selected value, scope, and map content you provide.
- [`init(initialPosition:bounds:interactionModes:scope:)`](init(initialposition_bounds_interactionmodes_scope_)~2d5824.md) — Creates a new, empty map with the initial camera position, bounds, interaction modes, and scope you provide.
- [`init(initialPosition:bounds:interactionModes:scope:content:)`](init(initialposition_bounds_interactionmodes_scope_content_)~3a10cd.md) — Creates a new map with the initial camera position, bounds, interaction modes, scope, and map content you provide.
- [`init(initialPosition:bounds:interactionModes:selection:scope:)`](init(initialposition_bounds_interactionmodes_selection_scope_)~771ede.md) — Creates a new, empty map with the initial camera position, bounds, interaction modes, selected map feature, and scope you provide.
- [`init(initialPosition:bounds:interactionModes:selection:scope:content:)`](init(initialposition_bounds_interactionmodes_selection_scope_content_)-9feos~e70eed.md) — Creates a new map with the initial camera position, bounds, interaction modes, selected map feature, scope, and content you provide.
- [`init(position:bounds:interactionModes:scope:)`](init(position_bounds_interactionmodes_scope_)~794d1d.md) — Creates a new, empty map with the initial camera position, bounds, interaction modes, and scope you provide.
- [`init(position:bounds:interactionModes:scope:content:)`](init(position_bounds_interactionmodes_scope_content_)~d4eedf.md) — Creates a new map with the initial camera position, bounds, interaction modes, scope, and content you provide.
- [`init(position:bounds:interactionModes:selection:scope:)`](init(position_bounds_interactionmodes_selection_scope_)~9bfc07.md) — Creates a new map with the initial camera position, bounds, interaction modes, scope, and content you provide.
- [`init(position:bounds:interactionModes:selection:scope:content:)`](init(position_bounds_interactionmodes_selection_scope_content_)-47y4p~781ac5.md) — Creates a new map with the initial camera position, bounds, interaction modes, selected feature, scope, and content you provide.
- [`init(position:bounds:interactionModes:selection:scope:content:)`](init(position_bounds_interactionmodes_selection_scope_content_)-9xq1q~c57e81.md) — Creates a new map with the initial camera position, bounds, interaction modes, selected feature, scope, and content you provide.
