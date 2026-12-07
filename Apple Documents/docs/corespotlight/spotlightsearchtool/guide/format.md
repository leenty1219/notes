---
title: "format"
path: /documentation/corespotlight/spotlightsearchtool/guide/format
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/guide/format
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# format

*Instance Property*

The representation format for tool responses returned to the model.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
let format: SpotlightSearchTool.FormatLevel
```

## Mentioned in

- [Making your indexed content available to Foundation Models](../../making-your-indexed-content-available-to-foundation-models.md)

## Discussion

Controls how search results are serialized in the model’s context window. Use [`SpotlightSearchTool.FormatLevel.compact`](../formatlevel/compact.md) to reduce token consumption when working with small-context models or long conversations.

## See Also

### Getting the guidance

- [`level`](level.md) — The guidance for the model to use during a session.
