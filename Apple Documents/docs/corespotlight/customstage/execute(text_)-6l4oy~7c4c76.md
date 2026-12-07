---
title: "execute(text:)"
path: /documentation/corespotlight/customstage/execute(text:)-6l4oy
url: https://developer.apple.com/documentation/corespotlight/customstage/execute(text:)-6l4oy
kind: method
module: CoreSpotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.13+, visionOS 1.0+"
---

# execute(text:)

*Instance Method*

Generates output data from the specified input string.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.13+, visionOS 1.0+

```swift
nonisolated(nonsending) func execute(text: String) async throws -> SearchPipelineData
```

## Parameters

- `items`: A string containing the text to process.

## Return Value

A pipeline data structure with data your stage produced. Make sure the output you return matches the output you specified in the `CustomStage/outputTypes` property.

## Discussion

If your stage supports text as input, implement this method and use it to generate your stage’s supported output data. Write your code to run in parallel with other instances of your stage and instances of other stages. The best approach is to use only the contents of the `items` parameter and local intermediate values you create to deliver the output data.
