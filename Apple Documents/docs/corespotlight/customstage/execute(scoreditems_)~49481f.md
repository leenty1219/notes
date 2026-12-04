---
title: "execute(scoredItems:)"
path: /documentation/corespotlight/customstage/execute(scoreditems:)
url: https://developer.apple.com/documentation/corespotlight/customstage/execute(scoreditems:)
kind: method
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# execute(scoredItems:)

*Instance Method*

Generates output data from an array of scored searchable items.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
nonisolated(nonsending) func execute(scoredItems: [ScoredSearchableItem]) async throws -> SearchPipelineData
```

## Parameters

- `items`: A set of items that contain a [`CSSearchableItem`](../cssearchableitem.md) type and an associated score value.

## Return Value

A pipeline data structure with data your stage produced. Make sure the output you return matches the output you specified in the [`outputType`](outputtype.md) property.

## Discussion

If your stage supports scored searchable items as input, implement this method and use it to generate your stage’s supported output data. Write your code to run in parallel with other instances of your stage and instances of other stages. The best approach is to use only the contents of the `items` parameter and local intermediate values you create to deliver the output data.

## Default Implementations

### CustomStage Implementations

- [`execute(scoredItems:)`](execute(scoreditems_)-5v16i~ba904b.md) — Generates output data from an array of scored searchable items.

## See Also

### Performing the stage behavior

- [`execute(items:)`](execute(items_)~013aab.md) — Generates output data from an array of searchable items from the app’s Spotlight index.
- [`execute(text:)`](execute(text_)~f98441.md) — Generates output data from the specified input string.
- [`execute(count:)`](execute(count_)~60cb38.md) — Generates output data from the specified count value.
- [`execute(groupedItems:)`](execute(groupeditems_)~d761a2.md) — Generates output data from the specified dictionary of attributes and searchable items.
- [`execute(table:)`](execute(table_)~844dbc.md) — Generates output data from the specified tabular data.
