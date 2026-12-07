---
title: "statistic(name:value:)"
path: /documentation/corespotlight/searchpipelinedata/statistic(name:value:)
url: https://developer.apple.com/documentation/corespotlight/searchpipelinedata/statistic(name:value:)
kind: method
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# statistic(name:value:)

*Type Method*

Creates a pipeline data structure from statistical information.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
static func statistic(name: String, value: Double) -> SearchPipelineData
```

## Parameters

- `name`: The name of the statistic your stage produced. Specify strings like “average”, “max”, “min”, “sum”, “median”, or “stddev”.
- `value`: The statistical value you generated.

## See Also

### Configuring the pipeline data

- [`init(payload:)`](init(payload_)~d0405b.md) — Initializes the pipeline data with the specified payload value.
- [`items(_:)`](items(__)~6a5ca5.md) — Creates a pipeline data structure from the an array of searchable items.
- [`scoredItems(_:)`](scoreditems(__)~d9cffd.md) — Creates a pipeline data structure from the an array of scored searchable items.
- [`groupedItems(_:)`](groupeditems(__)~9102b6.md) — Creates a pipeline data structure from a dictionary of attributes and searchable items.
- [`text(_:)`](text(__)~c8c660.md) — Creates a pipeline data structure from a text string.
- [`count(_:)`](count(__)~6f70c6.md) — Creates a pipeline data structure from an integer value.
- [`table(_:)`](table(__)~2f35d2.md) — Creates a pipeline data structure from tabular data.
