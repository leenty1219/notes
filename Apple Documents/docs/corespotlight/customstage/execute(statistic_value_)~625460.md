---
title: "execute(statistic:value:)"
path: /documentation/corespotlight/customstage/execute(statistic:value:)
url: https://developer.apple.com/documentation/corespotlight/customstage/execute(statistic:value:)
kind: method
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# execute(statistic:value:)

*Instance Method*

Generates output data from the specified statistical value.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
nonisolated(nonsending) func execute(statistic: String, value: Double) async throws -> SearchPipelineData
```

## Parameters

- `statisticName`: The name of the statistic. This parameter contains strings like “average”, “max”, “min”, “sum”, “median”, or “stddev”.
- `value`: The value for the statistic.

## Return Value

A pipeline data structure with data your stage produced. Make sure the output you return matches the output you specified in the [`outputType`](outputtype.md) property.

## Discussion

If your stage supports a statistical value as input, implement this method and use it to generate your stage’s supported output data. Write your code to run in parallel with other instances of your stage and instances of other stages. The best approach is to use only the contents of the `items` parameter and local intermediate values you create to deliver the output data.

## Default Implementations

### CustomStage Implementations

- [`execute(statistic:value:)`](execute(statistic_value_)-9tt52~ffb528.md) — Generates output data from the specified statistical value.
