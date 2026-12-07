---
title: "items(_:)"
path: /documentation/corespotlight/searchpipelinedata/items(_:)
url: https://developer.apple.com/documentation/corespotlight/searchpipelinedata/items(_:)
kind: method
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# items(_:)

*Type Method*

Creates a pipeline data structure from the an array of searchable items.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
static func items(_ items: [SearchableItem]) -> SearchPipelineData
```

## Parameters

- `items`: The searchable items your stage produces.

## See Also

### Configuring the pipeline data

- [`init(payload:)`](init(payload_)~d0405b.md) — Initializes the pipeline data with the specified payload value.
- [`scoredItems(_:)`](scoreditems(__)~d9cffd.md) — Creates a pipeline data structure from the an array of scored searchable items.
- [`groupedItems(_:)`](groupeditems(__)~9102b6.md) — Creates a pipeline data structure from a dictionary of attributes and searchable items.
- [`text(_:)`](text(__)~c8c660.md) — Creates a pipeline data structure from a text string.
- [`count(_:)`](count(__)~6f70c6.md) — Creates a pipeline data structure from an integer value.
- [`statistic(name:value:)`](statistic(name_value_)~c64170.md) — Creates a pipeline data structure from statistical information.
- [`table(_:)`](table(__)~2f35d2.md) — Creates a pipeline data structure from tabular data.
