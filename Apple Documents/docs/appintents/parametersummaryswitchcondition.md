---
title: "ParameterSummarySwitchCondition"
path: /documentation/appintents/parametersummaryswitchcondition
url: https://developer.apple.com/documentation/appintents/parametersummaryswitchcondition
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# ParameterSummarySwitchCondition

*Structure*

A type that represents a switch statement in a parameter summary.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct ParameterSummarySwitchCondition<Intent, Value, CaseCondition> where Intent : AppIntent, Value : _IntentValue, CaseCondition : _ParameterSummarySwitchCase
```

## Topics

### Creating a switch condition

- [`init(_:_:)`](parametersummaryswitchcondition/init(____)-4vxvs~394b86.md) — Initializes a parameter summary Switch statement over widget family.
- [`init(_:_:)`](parametersummaryswitchcondition/init(____)-6cdw3~5d78b1.md) — Creates a `Switch` statement that branches based on union value parameter cases.
- [`ParameterSummaryCaseBuilder`](parametersummarycasebuilder.md) — A result builder that allows you to declaratively describe the cases of a switch statement in a parameter summary.
- [`ParameterSummarySwitchCondition.WidgetFamily`](parametersummaryswitchcondition/widgetfamily.md) — An enum that represents a parameter summary Switch statement over widget family.

### Initializers

- [`init(_:_:)`](parametersummaryswitchcondition/init(____)-8b7di~c844a6.md) — Creates a `Switch` statement that branches based on union value parameter cases.

## Relationships

### Conforms To

- [`ParameterSummary`](parametersummary.md) — An interface for defining the visual representation of an app intent’s parameters.

## See Also

### Shortcuts support

- [`ParameterSummary`](parametersummary.md) — An interface for defining the visual representation of an app intent’s parameters.
- [`IntentParameterSummary`](intentparametersummary.md) — A type that describes the user interface configuration of an app intent’s parameters.
- [`ParameterSummaryString`](parametersummarystring.md) — A human-readable string that interpolates parameter key paths to provide user-configurable placeholders in the Shortcuts app.
- [`ParameterSummaryWhenCondition`](parametersummarywhencondition.md) — A type that represents a conditional statement in a parameter summary.
- [`ParameterSummaryCaseCondition`](parametersummarycasecondition.md) — A type that represents an individual case of a switch statement in a parameter summary.
- [`ParameterSummaryDefaultCaseCondition`](parametersummarydefaultcasecondition.md) — A type that represents the default case of a switch statement in a parameter summary.
