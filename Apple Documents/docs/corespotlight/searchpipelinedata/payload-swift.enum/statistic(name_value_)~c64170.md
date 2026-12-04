---
title: "SearchPipelineData.Payload.statistic(name:value:)"
path: /documentation/corespotlight/searchpipelinedata/payload-swift.enum/statistic(name:value:)
url: https://developer.apple.com/documentation/corespotlight/searchpipelinedata/payload-swift.enum/statistic(name:value:)
kind: case
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchPipelineData.Payload.statistic(name:value:)

*Case*

A scalar value with a stastical calculation your stage produced.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
case statistic(name: String, value: Double)
```

## Discussion

Use this type to specify summation, average, minimum, maximum, median, or standard deviation values. Specify the name of the statistic you generated together with the numerical value.

## See Also

### Getting the payload data

- [`SearchPipelineData.Payload.items(_:)`](items(__)~6a5ca5.md) — The array of searchable items your stage produced.
- [`SearchPipelineData.Payload.scoredItems(_:)`](scoreditems(__)~d9cffd.md) — The scored searchable items your stage produced.
- [`SearchPipelineData.Payload.groupedItems(_:)`](groupeditems(__)~9102b6.md) — A dictionary that maps searchable attributes to the items that contain them.
- [`SearchPipelineData.Payload.text(_:)`](text(__)~c8c660.md) — An text summary or analysis your stage produced.
- [`SearchPipelineData.Payload.count(_:)`](count(__)~6f70c6.md) — A scalar count of items your stage produced.
- [`SearchPipelineData.Payload.table(_:)`](table(__)~2f35d2.md) — Tabulated data your stage produced.
