---
title: "buildBlock(_:_:)"
path: /documentation/appintents/intentpredictionsbuilder/buildblock(_:_:)
url: https://developer.apple.com/documentation/appintents/intentpredictionsbuilder/buildblock(_:_:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# buildBlock(_:_:)

*Type Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func buildBlock<A0, A1>(_ a0: A0, _ a1: A1) -> TupleIntentPrediction<A0.Intent, (A0, A1)> where Intent == A0.Intent, A0 : IntentPredictionConfiguration, A1 : IntentPredictionConfiguration, A0.Intent == A1.Intent
```

## See Also

### Building predictions

- [`buildBlock(_:)`](buildblock(__)~3ad7cd.md)
- [`buildBlock(_:_:_:)`](buildblock(______)~4e28c0.md)
- [`TupleIntentPrediction`](../tupleintentprediction.md) — A type that represents a collection of predictions for a specific app intent.
