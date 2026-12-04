---
title: "SearchPipelineData.Payload.groupedItems(_:)"
path: /documentation/corespotlight/searchpipelinedata/payload-swift.enum/groupeditems(_:)
url: https://developer.apple.com/documentation/corespotlight/searchpipelinedata/payload-swift.enum/groupeditems(_:)
kind: case
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchPipelineData.Payload.groupedItems(_:)

*Case*

A dictionary that maps searchable attributes to the items that contain them.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
case groupedItems([SearchableItemAttribute : [SearchableItem]])
```

## Discussion

The keys correspond to the Spotlight attributes the model can use during queries. The value of each key is the array of searchable items that contain the key.

## See Also

### Getting the payload data

- [`SearchPipelineData.Payload.items(_:)`](items(__)~6a5ca5.md) — The array of searchable items your stage produced.
- [`SearchPipelineData.Payload.scoredItems(_:)`](scoreditems(__)~d9cffd.md) — The scored searchable items your stage produced.
- [`SearchPipelineData.Payload.text(_:)`](text(__)~c8c660.md) — An text summary or analysis your stage produced.
- [`SearchPipelineData.Payload.count(_:)`](count(__)~6f70c6.md) — A scalar count of items your stage produced.
- [`SearchPipelineData.Payload.statistic(name:value:)`](statistic(name_value_)~c64170.md) — A scalar value with a stastical calculation your stage produced.
- [`SearchPipelineData.Payload.table(_:)`](table(__)~2f35d2.md) — Tabulated data your stage produced.
