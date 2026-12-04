---
title: "init(scope:)"
path: /documentation/mapkit/mappitchtoggle/init(scope:)
url: https://developer.apple.com/documentation/mapkit/mappitchtoggle/init(scope:)
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS"
---

# init(scope:)

*Initializer*

Creates a new map pitch toggle control with the provided scope.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS

```swift
@MainActor @preconcurrency init(scope: Namespace.ID? = nil)
```

## Parameters

- `scope`: The namespace the framework passes to the associated [`Map`](../map.md) and [`mapScope(_:)`](../../swiftui/view/mapscope(__)~a2e17a.md).
