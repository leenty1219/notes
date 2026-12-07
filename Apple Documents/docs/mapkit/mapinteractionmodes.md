---
title: "MapInteractionModes"
path: /documentation/mapkit/mapinteractionmodes
url: https://developer.apple.com/documentation/mapkit/mapinteractionmodes
kind: struct
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# MapInteractionModes

*Structure*

Options that indicate the user interactions that the map responds to.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
struct MapInteractionModes
```

## Overview

A person can’t interact with a map if the option set is empty.

## Topics

### Declared interaction modes

- [`all`](mapinteractionmodes/all.md) — The map allows all interaction modes.
- [`pan`](mapinteractionmodes/pan.md) — The map allows a person to pan around to different areas of the map.
- [`zoom`](mapinteractionmodes/zoom.md) — The map allows people to zoom in or out on map locations.
- [`pitch`](mapinteractionmodes/pitch.md) — The map allows people to set the map’s pitch to view the map from different angles.
- [`rotate`](mapinteractionmodes/rotate.md) — The map allows people to rotate the map.

### Creating interaction modes

- [`init()`](../swift/setalgebra/init().md) — Creates an empty set.
- [`init(_:)`](../swift/setalgebra/init(__)~00a2b9.md) — Creates a new set from a finite sequence of items.
- [`init(arrayLiteral:)`](../swift/expressiblebyarrayliteral/init(arrayliteral_)~b77b41.md) — Creates an instance initialized with the given elements.
- [`ArrayLiteralElement`](../swift/expressiblebyarrayliteral/arrayliteralelement.md) — The type of the elements of an array literal.
- [`Element`](../swift/optionset/element.md) — The element type of the option set.

### Accessing members

- [`isEmpty`](../swift/setalgebra/isempty.md) — A Boolean value that indicates whether the set has no elements.

### Comparing sets of modes

- [`contains(_:)`](../swift/setalgebra/contains(__)~6f3567.md) — Returns a Boolean value that indicates whether the given element exists in the set.
- [`isDisjoint(with:)`](../swift/setalgebra/isdisjoint(with_)~911b84.md) — Returns a Boolean value that indicates whether the set has no members in common with the given set.
- [`isStrictSubset(of:)`](../swift/setalgebra/isstrictsubset(of_)~fa1956.md) — Returns a Boolean value that indicates whether this set is a strict subset of the given set.
- [`isStrictSuperset(of:)`](../swift/setalgebra/isstrictsuperset(of_)~29d851.md) — Returns a Boolean value that indicates whether this set is a strict superset of the given set.
- [`isSubset(of:)`](../swift/setalgebra/issubset(of_)~fd5a80.md) — Returns a Boolean value that indicates whether the set is a subset of another set.
- [`isSuperset(of:)`](../swift/setalgebra/issuperset(of_)~7a36f8.md) — Returns a Boolean value that indicates whether the set is a superset of the given set.

### Updating the modes

- [`update(with:)`](../swift/setalgebra/update(with_)~33e0c7.md) — Inserts the given element into the set unconditionally.
- [`insert(_:)`](../swift/setalgebra/insert(__)~85d6ba.md) — Inserts the given element in the set if it is not already present.
- [`remove(_:)`](../swift/setalgebra/remove(__)~429b14.md) — Removes the given element and any elements subsumed by the given element.
- [`formSymmetricDifference(_:)`](../swift/setalgebra/formsymmetricdifference(__)~30d3a2.md) — Removes the elements of the set that are also in the given set and adds the members of the given set that are not already in the set.
- [`subtract(_:)`](../swift/setalgebra/subtract(__)~afc372.md) — Removes the elements of the given set from this set.
- [`formUnion(_:)`](../swift/setalgebra/formunion(__)~9e2b1c.md) — Adds the elements of the given set to the set.
- [`formIntersection(_:)`](../swift/setalgebra/formintersection(__)~55c8a2.md) — Removes the elements of this set that aren’t also in the given set.

### Combining sets of modes

- [`union(_:)`](../swift/setalgebra/union(__)~601923.md) — Returns a new set with the elements of both this and the given set.
- [`intersection(_:)`](../swift/setalgebra/intersection(__)~702b8e.md) — Returns a new set with the elements that are common to both this set and the given set.
- [`subtracting(_:)`](../swift/setalgebra/subtracting(__)~16d7a3.md) — Returns a new set containing the elements of this set that do not occur in the given set.
- [`symmetricDifference(_:)`](../swift/setalgebra/symmetricdifference(__)~01860a.md) — Returns a new set with the elements that are either in this set or in the given set, but not in both.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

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
