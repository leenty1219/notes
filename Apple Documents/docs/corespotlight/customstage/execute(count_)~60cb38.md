---
title: "execute(count:)"
path: /documentation/corespotlight/customstage/execute(count:)
url: https://developer.apple.com/documentation/corespotlight/customstage/execute(count:)
kind: method
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# execute(count:)

*Instance Method*

Generates output data from the specified count value.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
nonisolated(nonsending) func execute(count: Int) async throws -> SearchPipelineData
```

## Parameters

- `items`: An integer value representing a count of data items.

## Return Value

A pipeline data structure with data your stage produced. Make sure the output you return matches the output you specified in the [`outputType`](outputtype.md) property.

## Discussion

If your stage supports a counted number of items as input, implement this method and use it to generate your stage’s supported output data. Write your code to run in parallel with other instances of your stage and instances of other stages. The best approach is to use only the contents of the `items` parameter and local intermediate values you create to deliver the output data.

## Default Implementations

### CustomStage Implementations

- [`execute(count:)`](execute(count_)-7gyx8~c64353.md) — Generates output data from the specified count value.

## See Also

### Performing the stage behavior

- [`execute(items:)`](execute(items_)~013aab.md) — Generates output data from an array of searchable items from the app’s Spotlight index.
- [`execute(scoredItems:)`](execute(scoreditems_)~49481f.md) — Generates output data from an array of scored searchable items.
- [`execute(text:)`](execute(text_)~f98441.md) — Generates output data from the specified input string.
- [`execute(groupedItems:)`](execute(groupeditems_)~d761a2.md) — Generates output data from the specified dictionary of attributes and searchable items.
- [`execute(table:)`](execute(table_)~844dbc.md) — Generates output data from the specified tabular data.
