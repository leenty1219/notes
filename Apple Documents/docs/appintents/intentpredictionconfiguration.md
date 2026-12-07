---
title: "IntentPredictionConfiguration"
path: /documentation/appintents/intentpredictionconfiguration
url: https://developer.apple.com/documentation/appintents/intentpredictionconfiguration
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentPredictionConfiguration

*Protocol*

An interface that provides the configuration for a single prediction.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol IntentPredictionConfiguration
```

## Topics

### Associated Types

- [`Intent`](intentpredictionconfiguration/intent.md)

## Relationships

### Conforming Types

- [`IntentPrediction`](intentprediction.md) — A prediction for an app intent that the system might display to someone when it’s relevant.
- [`TupleIntentPrediction`](tupleintentprediction.md) — A type that represents a collection of predictions for a specific app intent.

## See Also

### Getting the supporting types

- [`IntentPrediction`](intentprediction.md) — A prediction for an app intent that the system might display to someone when it’s relevant.
- [`Prediction`](predictableintent/prediction.md)
- [`IntentPredictionsBuilder`](intentpredictionsbuilder.md) — A result builder that allows you to declaratively describe the predictions for an app intent.
