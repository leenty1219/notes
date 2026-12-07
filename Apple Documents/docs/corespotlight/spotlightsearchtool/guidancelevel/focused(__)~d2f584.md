---
title: "SpotlightSearchTool.GuidanceLevel.focused(_:)"
path: /documentation/corespotlight/spotlightsearchtool/guidancelevel/focused(_:)
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/guidancelevel/focused(_:)
kind: case
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SpotlightSearchTool.GuidanceLevel.focused(_:)

*Case*

An option to search only specific types of content.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
case focused(SpotlightSearchTool.ContentDomain = .items)
```

## Mentioned in

- [Making your indexed content available to Foundation Models](../../making-your-indexed-content-available-to-foundation-models.md)

## Discussion

Choose this option to search attributes only for the specified types of content. You can initialize this value with one or more domains, each of which specifies a particular type of content. During a search, the Spotlight search tool considers only the attributes in the specified domains. The tool also sends data back to the model in a compact format that’s more suitable for models with limited-size context windows.

## See Also

### Getting the guidance levels

- [`SpotlightSearchTool.GuidanceLevel.complete`](complete.md) — An option to use all available search techniques.
- [`SpotlightSearchTool.GuidanceLevel.dynamic(_:)`](dynamic(__)~50bf30.md) — An option to search using only the specified techniques.
