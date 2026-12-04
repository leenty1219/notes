---
title: "ParameterSummaryDefaultCaseCondition"
path: /documentation/appintents/parametersummarydefaultcasecondition
url: https://developer.apple.com/documentation/appintents/parametersummarydefaultcasecondition
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# ParameterSummaryDefaultCaseCondition

*Structure*

A type that represents the default case of a switch statement in a parameter summary.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct ParameterSummaryDefaultCaseCondition<Intent, Value, Summary> where Intent : AppIntent, Value : _IntentValue, Summary : ParameterSummary
```

## Topics

### Creating the case condition

- [`init(_:)`](parametersummarydefaultcasecondition/init(__)~00a2b9.md)

## See Also

### Shortcuts support

- [`ParameterSummary`](parametersummary.md) — An interface for defining the visual representation of an app intent’s parameters.
- [`IntentParameterSummary`](intentparametersummary.md) — A type that describes the user interface configuration of an app intent’s parameters.
- [`ParameterSummaryString`](parametersummarystring.md) — A human-readable string that interpolates parameter key paths to provide user-configurable placeholders in the Shortcuts app.
- [`ParameterSummaryWhenCondition`](parametersummarywhencondition.md) — A type that represents a conditional statement in a parameter summary.
- [`ParameterSummarySwitchCondition`](parametersummaryswitchcondition.md) — A type that represents a switch statement in a parameter summary.
- [`ParameterSummaryCaseCondition`](parametersummarycasecondition.md) — A type that represents an individual case of a switch statement in a parameter summary.
