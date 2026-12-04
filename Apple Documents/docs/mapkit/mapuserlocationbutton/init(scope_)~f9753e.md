---
title: "init(scope:)"
path: /documentation/mapkit/mapuserlocationbutton/init(scope:)
url: https://developer.apple.com/documentation/mapkit/mapuserlocationbutton/init(scope:)
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(scope:)

*Initializer*

Creates a new user location button with the scope you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency init(scope: Namespace.ID? = nil)
```

## Parameters

- `scope`: A [`Namespace.ID`](../../swiftui/namespace/id.md) value that identifies this namespace and that you use to associate the user location indicator with a map instance.
