---
title: "init(scope:)"
path: /documentation/mapkit/mappitchslider/init(scope:)
url: https://developer.apple.com/documentation/mapkit/mappitchslider/init(scope:)
kind: init
module: MapKit
platforms: "Mac Catalyst 14.0+, macOS 14.0+"
---

# init(scope:)

*Initializer*

Creates a new map pitch slider with the scope you specify.

**Availability:** Mac Catalyst 14.0+, macOS 14.0+

```swift
@MainActor @preconcurrency init(scope: Namespace.ID? = nil)
```

## Parameters

- `scope`: A [`Namespace.ID`](../../swiftui/namespace/id.md) value that identifies this namespace and that you use to associate this control with a map instance.
