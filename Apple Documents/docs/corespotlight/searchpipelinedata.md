---
title: "SearchPipelineData"
path: /documentation/corespotlight/searchpipelinedata
url: https://developer.apple.com/documentation/corespotlight/searchpipelinedata
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchPipelineData

*Structure*

The type you use to store the output from a custom stage.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct SearchPipelineData
```

## Overview

A custom stage receives data as input and generate a `SearchPipelineData` structure as output. When generating output for a stage in your `execute` methods, build the output data and wrap it with this structure before returning it. This type manages the handoff of your output data to the next stage in the pipeline or to the model.

## Topics

### Configuring the pipeline data

- [`init(payload:)`](searchpipelinedata/init(payload_)~d0405b.md) — Initializes the pipeline data with the specified payload value.
- [`items(_:)`](searchpipelinedata/items(__)~6a5ca5.md) — Creates a pipeline data structure from the an array of searchable items.
- [`scoredItems(_:)`](searchpipelinedata/scoreditems(__)~d9cffd.md) — Creates a pipeline data structure from the an array of scored searchable items.
- [`groupedItems(_:)`](searchpipelinedata/groupeditems(__)~9102b6.md) — Creates a pipeline data structure from a dictionary of attributes and searchable items.
- [`text(_:)`](searchpipelinedata/text(__)~c8c660.md) — Creates a pipeline data structure from a text string.
- [`count(_:)`](searchpipelinedata/count(__)~6f70c6.md) — Creates a pipeline data structure from an integer value.
- [`statistic(name:value:)`](searchpipelinedata/statistic(name_value_)~c64170.md) — Creates a pipeline data structure from statistical information.
- [`table(_:)`](searchpipelinedata/table(__)~2f35d2.md) — Creates a pipeline data structure from tabular data.

### Getting the pipeline data

- [`payload`](searchpipelinedata/payload-swift.property.md) — The output data your custom stage produced.
- [`SearchPipelineData.Payload`](searchpipelinedata/payload-swift.enum.md) — The typed variants of data a pipeline stage can produce.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Tool customization

- [`CustomStage`](customstage.md) — A custom processing stage the Spotlight search tool uses to identify search results.
- [`SearchPipelineDataType`](searchpipelinedatatype.md) — Data types that a pipeline stage accepts or produces.
- [`ScoredSearchableItem`](scoredsearchableitem.md) — A searchable item paired with a caller-assigned relevance score.
