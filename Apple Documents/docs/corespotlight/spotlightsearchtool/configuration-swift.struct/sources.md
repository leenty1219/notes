---
title: "sources"
path: /documentation/corespotlight/spotlightsearchtool/configuration-swift.struct/sources
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/configuration-swift.struct/sources
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# sources

*Instance Property*

The data sources and options to use during a search.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
var sources: [SearchSource]
```

## Discussion

Use this property to specify where you want [`SpotlightSearchTool`](../../spotlightsearchtool.md) to look for your app’s data. Fill this property with [`CoreSpotlightSource`](../../corespotlightsource.md) or [`FileSource`](../../filesource.md) types. If you specify multiple search sources, the tool searches all of them and delivers the merged results to the model. Each source object also has options about how much data to retrieve from the source, which you can use to control how much data you send to the model.

If you don’t specify a value for this property, the search tool uses a default [`CoreSpotlightSource`](../../corespotlightsource.md) to search your app’s Spotlight index.
