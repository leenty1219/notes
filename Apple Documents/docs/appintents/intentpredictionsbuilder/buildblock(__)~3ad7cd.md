---
title: "buildBlock(_:)"
path: /documentation/appintents/intentpredictionsbuilder/buildblock(_:)
url: https://developer.apple.com/documentation/appintents/intentpredictionsbuilder/buildblock(_:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# buildBlock(_:)

*Type Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func buildBlock<A0>(_ block: A0) -> A0 where Intent == A0.Intent, A0 : IntentPredictionConfiguration
```

## See Also

### Building predictions

- [`buildBlock(_:_:)`](buildblock(____)~266e03.md)
- [`buildBlock(_:_:_:)`](buildblock(______)~4e28c0.md)
- [`TupleIntentPrediction`](../tupleintentprediction.md) — A type that represents a collection of predictions for a specific app intent.
