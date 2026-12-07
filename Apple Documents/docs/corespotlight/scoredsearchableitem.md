---
title: "ScoredSearchableItem"
path: /documentation/corespotlight/scoredsearchableitem
url: https://developer.apple.com/documentation/corespotlight/scoredsearchableitem
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# ScoredSearchableItem

*Structure*

A searchable item paired with a caller-assigned relevance score.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct ScoredSearchableItem
```

## Mentioned in

- [Making your indexed content available to Foundation Models](making-your-indexed-content-available-to-foundation-models.md)

## Overview

Use this type to associate a score with a searchable item from the app’s index. You create instances of this type from a [`CustomStage`](customstage.md) when the stage’s output type is [`SearchPipelineDataType.scoredItems`](searchpipelinedatatype/scoreditems.md).

## Topics

### Creating the item

- [`init(item:score:)`](scoredsearchableitem/init(item_score_)~a0f0af.md) — Initializes the type with the specified item and score values.

### Getting the item details

- [`item`](scoredsearchableitem/item.md) — The searchable item from the app’s index.
- [`score`](scoredsearchableitem/score.md) — The relevance score for the item.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Tool customization

- [`CustomStage`](customstage.md) — A custom processing stage the Spotlight search tool uses to identify search results.
- [`SearchPipelineData`](searchpipelinedata.md) — The type you use to store the output from a custom stage.
- [`SearchPipelineDataType`](searchpipelinedatatype.md) — Data types that a pipeline stage accepts or produces.
