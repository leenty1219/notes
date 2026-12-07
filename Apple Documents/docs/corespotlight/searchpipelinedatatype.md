---
title: "SearchPipelineDataType"
path: /documentation/corespotlight/searchpipelinedatatype
url: https://developer.apple.com/documentation/corespotlight/searchpipelinedatatype
kind: enum
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchPipelineDataType

*Enumeration*

Data types that a pipeline stage accepts or produces.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
enum SearchPipelineDataType
```

## Overview

Use this type to specify the input and output values your [`CustomStage`](customstage.md) supports. Foundation models use this information to validate that data can pass from one stage to the next.

## Topics

### Getting the pipeline data type

- [`SearchPipelineDataType.items`](searchpipelinedatatype/items.md) — Searchable items from the app’s index.
- [`SearchPipelineDataType.scoredItems`](searchpipelinedatatype/scoreditems.md) — Searchable items with an assigned score.
- [`SearchPipelineDataType.groupedItems`](searchpipelinedatatype/groupeditems.md) — A dictionary that maps searchable items to the attributes they contain.
- [`SearchPipelineDataType.text`](searchpipelinedatatype/text.md) — An LLM-generated text summary or analysis.
- [`SearchPipelineDataType.count`](searchpipelinedatatype/count.md) — A scalar count of the number of items.
- [`SearchPipelineDataType.statistic`](searchpipelinedatatype/statistic.md) — A scalar value that reflects a stastical calculation such as an average, minimum, or maximum.
- [`SearchPipelineDataType.table`](searchpipelinedatatype/table.md) — Data suitable for a table or chart.

## Relationships

### Conforms To

- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Tool customization

- [`CustomStage`](customstage.md) — A custom processing stage the Spotlight search tool uses to identify search results.
- [`SearchPipelineData`](searchpipelinedata.md) — The type you use to store the output from a custom stage.
- [`ScoredSearchableItem`](scoredsearchableitem.md) — A searchable item paired with a caller-assigned relevance score.
