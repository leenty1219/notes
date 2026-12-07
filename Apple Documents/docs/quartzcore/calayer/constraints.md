---
title: "constraints"
path: /documentation/quartzcore/calayer/constraints
url: https://developer.apple.com/documentation/quartzcore/calayer/constraints
kind: property
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS"
---

# constraints

*Instance Property*

The constraints used to position current layer’s sublayers.

**Availability:** Mac Catalyst 13.1+, macOS

```swift
var constraints: [CAConstraint]? { get set }
```

## Discussion

macOS apps can use this property to access their layer-based constraints. Before constraints can be applied, you must also assign a [`CAConstraintLayoutManager`](../caconstraintlayoutmanager.md) object to the [`layoutManager`](layoutmanager.md) property of the layer.

iOS apps do not support layer-based constraints.

## See Also

### Managing layer constraints

- [`addConstraint(_:)`](addconstraint(__)~12709c.md) — Adds the specified constraint to the layer.
