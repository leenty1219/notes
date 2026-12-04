---
title: "buildBlock(_:_:_:)"
path: /documentation/appintents/intentpredictionsbuilder/buildblock(_:_:_:)
url: https://developer.apple.com/documentation/appintents/intentpredictionsbuilder/buildblock(_:_:_:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# buildBlock(_:_:_:)

*Type Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func buildBlock<A0, A1, A2>(_ a0: A0, _ a1: A1, _ a2: A2) -> TupleIntentPrediction<A0.Intent, (A0, A1, A2)> where Intent == A0.Intent, A0 : IntentPredictionConfiguration, A1 : IntentPredictionConfiguration, A2 : IntentPredictionConfiguration, A0.Intent == A1.Intent, A1.Intent == A2.Intent
```

## See Also

### Building predictions

- [`buildBlock(_:)`](buildblock(__)~3ad7cd.md)
- [`buildBlock(_:_:)`](buildblock(____)~266e03.md)
- [`TupleIntentPrediction`](../tupleintentprediction.md) — A type that represents a collection of predictions for a specific app intent.
