---
title: "execute(groupedItems:)"
path: /documentation/corespotlight/customstage/execute(groupeditems:)
url: https://developer.apple.com/documentation/corespotlight/customstage/execute(groupeditems:)
kind: method
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# execute(groupedItems:)

*Instance Method*

Generates output data from the specified dictionary of attributes and searchable items.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
nonisolated(nonsending) func execute(groupedItems: [SearchableItemAttribute : [SearchableItem]]) async throws -> SearchPipelineData
```

## Parameters

- `items`: A dictionary that associates a set of [`CSSearchableItem`](../cssearchableitem.md) objects to an attribute key they all contain.

## Return Value

A pipeline data structure with data your stage produced. Make sure the output you return matches the output you specified in the [`outputType`](outputtype.md) property.

## Discussion

If your stage supports a set of searchable items grouped by the keys they support as input, implement this method and use it to generate your stage’s supported output data. Write your code to run in parallel with other instances of your stage and instances of other stages. The best approach is to use only the contents of the `items` parameter and local intermediate values you create to deliver the output data.

## Default Implementations

### CustomStage Implementations

- [`execute(groupedItems:)`](execute(groupeditems_)-7asba~5cc048.md) — Generates output data from the specified dictionary of attributes and searchable items.

## See Also

### Performing the stage behavior

- [`execute(items:)`](execute(items_)~013aab.md) — Generates output data from an array of searchable items from the app’s Spotlight index.
- [`execute(scoredItems:)`](execute(scoreditems_)~49481f.md) — Generates output data from an array of scored searchable items.
- [`execute(text:)`](execute(text_)~f98441.md) — Generates output data from the specified input string.
- [`execute(count:)`](execute(count_)~60cb38.md) — Generates output data from the specified count value.
- [`execute(table:)`](execute(table_)~844dbc.md) — Generates output data from the specified tabular data.
