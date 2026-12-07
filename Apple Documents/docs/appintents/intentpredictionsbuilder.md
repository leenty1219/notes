---
title: "IntentPredictionsBuilder"
path: /documentation/appintents/intentpredictionsbuilder
url: https://developer.apple.com/documentation/appintents/intentpredictionsbuilder
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentPredictionsBuilder

*Enumeration*

A result builder that allows you to declaratively describe the predictions for an app intent.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@resultBuilder enum IntentPredictionsBuilder<Intent> where Intent : AppIntent
```

## Topics

### Building predictions

- [`buildBlock(_:)`](intentpredictionsbuilder/buildblock(__)~3ad7cd.md)
- [`buildBlock(_:_:)`](intentpredictionsbuilder/buildblock(____)~266e03.md)
- [`buildBlock(_:_:_:)`](intentpredictionsbuilder/buildblock(______)~4e28c0.md)
- [`TupleIntentPrediction`](tupleintentprediction.md) — A type that represents a collection of predictions for a specific app intent.

### Type Methods

- [`buildBlock(_:_:_:_:)`](intentpredictionsbuilder/buildblock(________)~a00974.md)
- [`buildBlock(_:_:_:_:_:)`](intentpredictionsbuilder/buildblock(__________)~e7c746.md)
- [`buildBlock(_:_:_:_:_:_:)`](intentpredictionsbuilder/buildblock(____________)~499789.md)
- [`buildBlock(_:_:_:_:_:_:_:)`](intentpredictionsbuilder/buildblock(______________)~c8ee34.md)
- [`buildBlock(_:_:_:_:_:_:_:_:)`](intentpredictionsbuilder/buildblock(________________)~0f5316.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:)`](intentpredictionsbuilder/buildblock(__________________)~6038ef.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:)`](intentpredictionsbuilder/buildblock(____________________)~d8113f.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:)`](intentpredictionsbuilder/buildblock(______________________)~881fbd.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:)`](intentpredictionsbuilder/buildblock(________________________)~cd10dc.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:)`](intentpredictionsbuilder/buildblock(__________________________)~e23116.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](intentpredictionsbuilder/buildblock(____________________________)~5efee7.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](intentpredictionsbuilder/buildblock(______________________________)~061ec2.md)
- [`buildExpression(_:)`](intentpredictionsbuilder/buildexpression(__)~e4634c.md)

## See Also

### Getting the supporting types

- [`IntentPrediction`](intentprediction.md) — A prediction for an app intent that the system might display to someone when it’s relevant.
- [`Prediction`](predictableintent/prediction.md)
- [`IntentPredictionConfiguration`](intentpredictionconfiguration.md) — An interface that provides the configuration for a single prediction.
