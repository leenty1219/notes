---
title: "init(scope:)"
path: /documentation/mapkit/maplocationcompass/init(scope:)
url: https://developer.apple.com/documentation/mapkit/maplocationcompass/init(scope:)
kind: init
module: MapKit
platforms: "watchOS 10.0+"
---

# init(scope:)

*Initializer*

Creates a new map location compass with the provided scope.

**Availability:** watchOS 10.0+

```swift
@MainActor @preconcurrency init(scope: Namespace.ID? = nil)
```

## Parameters

- `scope`: The namespace the framework passes to the associated [`Map`](../map.md) and [`mapScope(_:)`](../../swiftui/view/mapscope(__)~a2e17a.md). For use outside of [`mapControls(_:)`](../../swiftui/view/mapcontrols(__)~35e3ef.md).
