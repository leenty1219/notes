---
title: "dynamic(_:)"
path: /documentation/corespotlight/spotlightsearchtool/guide/dynamic(_:)
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/guide/dynamic(_:)
kind: method
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# dynamic(_:)

*Type Method*

A guide that includes only the search techniques specified by the given profile.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
static func dynamic(_ profile: SpotlightSearchTool.GuidanceProfile) -> SpotlightSearchTool.Guide
```

## Parameters

- `profile`: The set of search techniques and attributes the model may use.

## See Also

### Setting the guidance levels

- [`complete`](complete.md) — A guide that uses all available search techniques.
- [`focused(_:)`](focused(__)~d2f584.md) — A guide that searches only the specified content domain using a compact, on-device-friendly schema.
