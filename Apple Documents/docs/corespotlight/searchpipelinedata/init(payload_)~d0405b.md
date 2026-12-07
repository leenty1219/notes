---
title: "init(payload:)"
path: /documentation/corespotlight/searchpipelinedata/init(payload:)
url: https://developer.apple.com/documentation/corespotlight/searchpipelinedata/init(payload:)
kind: init
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# init(payload:)

*Initializer*

Initializes the pipeline data with the specified payload value.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
init(payload: SearchPipelineData.Payload)
```

## Parameters

- `payload`: The data your custom stage produced as its output. Use the [`SearchPipelineData.Payload`](payload-swift.enum.md) type to construct this value.

## See Also

### Configuring the pipeline data

- [`items(_:)`](items(__)~6a5ca5.md) — Creates a pipeline data structure from the an array of searchable items.
- [`scoredItems(_:)`](scoreditems(__)~d9cffd.md) — Creates a pipeline data structure from the an array of scored searchable items.
- [`groupedItems(_:)`](groupeditems(__)~9102b6.md) — Creates a pipeline data structure from a dictionary of attributes and searchable items.
- [`text(_:)`](text(__)~c8c660.md) — Creates a pipeline data structure from a text string.
- [`count(_:)`](count(__)~6f70c6.md) — Creates a pipeline data structure from an integer value.
- [`statistic(name:value:)`](statistic(name_value_)~c64170.md) — Creates a pipeline data structure from statistical information.
- [`table(_:)`](table(__)~2f35d2.md) — Creates a pipeline data structure from tabular data.
