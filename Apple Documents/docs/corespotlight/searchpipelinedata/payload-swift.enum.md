---
title: "SearchPipelineData.Payload"
path: /documentation/corespotlight/searchpipelinedata/payload-swift.enum
url: https://developer.apple.com/documentation/corespotlight/searchpipelinedata/payload-swift.enum
kind: enum
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchPipelineData.Payload

*Enumeration*

The typed variants of data a pipeline stage can produce.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
enum Payload
```

## Overview

The [`SearchPipelineData`](../searchpipelinedata.md) type uses this type to wrap the data you provide and store it for handoff to the next stage. The type is `@unchecked Sendable` because [`CSSearchableItem`](../cssearchableitem.md) does not support the [`Sendable`](../../swift/sendable.md) protocol. Treat the data you store in this type as immutable.

## Topics

### Getting the payload data

- [`SearchPipelineData.Payload.items(_:)`](payload-swift.enum/items(__)~6a5ca5.md) — The array of searchable items your stage produced.
- [`SearchPipelineData.Payload.scoredItems(_:)`](payload-swift.enum/scoreditems(__)~d9cffd.md) — The scored searchable items your stage produced.
- [`SearchPipelineData.Payload.groupedItems(_:)`](payload-swift.enum/groupeditems(__)~9102b6.md) — A dictionary that maps searchable attributes to the items that contain them.
- [`SearchPipelineData.Payload.text(_:)`](payload-swift.enum/text(__)~c8c660.md) — An text summary or analysis your stage produced.
- [`SearchPipelineData.Payload.count(_:)`](payload-swift.enum/count(__)~6f70c6.md) — A scalar count of items your stage produced.
- [`SearchPipelineData.Payload.statistic(name:value:)`](payload-swift.enum/statistic(name_value_)~c64170.md) — A scalar value with a stastical calculation your stage produced.
- [`SearchPipelineData.Payload.table(_:)`](payload-swift.enum/table(__)~2f35d2.md) — Tabulated data your stage produced.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the pipeline data

- [`payload`](payload-swift.property.md) — The output data your custom stage produced.
