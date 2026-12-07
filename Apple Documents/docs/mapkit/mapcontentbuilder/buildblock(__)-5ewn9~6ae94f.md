---
title: "buildBlock(_:)"
path: /documentation/mapkit/mapcontentbuilder/buildblock(_:)-5ewn9
url: https://developer.apple.com/documentation/mapkit/mapcontentbuilder/buildblock(_:)-5ewn9
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# buildBlock(_:)

*Type Method*

Creates a map content block that contains a single content result.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
static func buildBlock<C>(_ content: C) -> C where C : MapContent
```

## Parameters

- `content`: The view content to add to the block.

## Return Value

Returns the [`MapContent`](../mapcontent.md) with the single element you provided.

## See Also

### Map content builders

- [`buildBlock()`](buildblock().md) — Creates an empty map content block that contains no statements.
