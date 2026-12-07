---
title: "init(content:)"
path: /documentation/mapkit/mapreader/init(content:)
url: https://developer.apple.com/documentation/mapkit/mapreader/init(content:)
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(content:)

*Initializer*

Creates an instance that allows view content to reference information about a contained map.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency init(@ViewBuilder content: @escaping (MapProxy) -> Content)
```

## Parameters

- `content`: The content of the map reader uses to retrieve information about, it uses the first map the `content` contains.

## Return Value

Returns a [`MapProxy`](../mapproxy.md) that allows you to introspect the content of a map.
