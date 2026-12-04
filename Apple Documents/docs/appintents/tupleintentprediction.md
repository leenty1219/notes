---
title: "TupleIntentPrediction"
path: /documentation/appintents/tupleintentprediction
url: https://developer.apple.com/documentation/appintents/tupleintentprediction
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# TupleIntentPrediction

*Structure*

A type that represents a collection of predictions for a specific app intent.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct TupleIntentPrediction<Intent, T> where Intent : AppIntent
```

## Relationships

### Conforms To

- [`IntentPredictionConfiguration`](intentpredictionconfiguration.md) — An interface that provides the configuration for a single prediction.

## See Also

### Building predictions

- [`buildBlock(_:)`](intentpredictionsbuilder/buildblock(__)~3ad7cd.md)
- [`buildBlock(_:_:)`](intentpredictionsbuilder/buildblock(____)~266e03.md)
- [`buildBlock(_:_:_:)`](intentpredictionsbuilder/buildblock(______)~4e28c0.md)
