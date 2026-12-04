---
title: "ParameterSummaryWhenCondition"
path: /documentation/appintents/parametersummarywhencondition
url: https://developer.apple.com/documentation/appintents/parametersummarywhencondition
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# ParameterSummaryWhenCondition

*Structure*

A type that represents a conditional statement in a parameter summary.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct ParameterSummaryWhenCondition<Intent, WhenCondition, Otherwise> where Intent : AppIntent, WhenCondition : ParameterSummary, Otherwise : ParameterSummary
```

## Topics

### Creating a conditional statement

- [`init(_:_:_:otherwise:)`](parametersummarywhencondition/init(______otherwise_)~1774c4.md)
- [`init(_:_:_:_:otherwise:)`](parametersummarywhencondition/init(________otherwise_)-2aukt~eb6425.md)
- [`init(_:_:_:_:otherwise:)`](parametersummarywhencondition/init(________otherwise_)-1u184~8d92ff.md)
- [`init(_:_:_:_:otherwise:)`](parametersummarywhencondition/init(________otherwise_)-6edqt~6578f4.md)
- [`init(_:_:_:_:otherwise:)`](parametersummarywhencondition/init(________otherwise_)-rfm5~63348e.md)
- [`init(_:_:_:_:otherwise:)`](parametersummarywhencondition/init(________otherwise_)-3qvla~ce402b.md)
- [`init(_:identifier:_:_:otherwise:)`](parametersummarywhencondition/init(__identifier_____otherwise_)-215ub~2c1102.md)
- [`init(_:identifier:_:_:otherwise:)`](parametersummarywhencondition/init(__identifier_____otherwise_)-2yug9~525f9b.md)
- [`init(_:identifier:_:_:otherwise:)`](parametersummarywhencondition/init(__identifier_____otherwise_)-3xth2~deac16.md)
- [`init(_:identifier:_:_:otherwise:)`](parametersummarywhencondition/init(__identifier_____otherwise_)-4f45j~f14723.md)
- [`init(_:identifier:_:_:otherwise:)`](parametersummarywhencondition/init(__identifier_____otherwise_)-5o5vc~fccd65.md)
- [`init(_:identifier:_:_:otherwise:)`](parametersummarywhencondition/init(__identifier_____otherwise_)-7g15l~5cd560.md)
- [`init(_:identifier:_:_:otherwise:)`](parametersummarywhencondition/init(__identifier_____otherwise_)-7tayy~b18940.md)
- [`init(_:identifier:_:_:otherwise:)`](parametersummarywhencondition/init(__identifier_____otherwise_)-9qlh~cbaf30.md)
- [`init(widgetFamily:_:_:otherwise:)`](parametersummarywhencondition/init(widgetfamily_____otherwise_)-3fujn~241dec.md)
- [`init(widgetFamily:_:_:otherwise:)`](parametersummarywhencondition/init(widgetfamily_____otherwise_)-9l1to~86450d.md)
- [`EquatableComparisonOperator`](equatablecomparisonoperator.md) — Operators that indicate the type of equality check for a conditional statement.
- [`ComparableComparisonOperator`](comparablecomparisonoperator.md) — Operators that indicate the type of comparison check for a conditional statement.
- [`HasValueComparisonOperator`](hasvaluecomparisonoperator.md) — Operators that indicate the type of value check for a conditional statement.
- [`OneOfComparisonOperator`](oneofcomparisonoperator.md) — Operators that indicate the type of containment check for a conditional statement.

### Initializers

- [`init(_:_:_:_:otherwise:)`](parametersummarywhencondition/init(________otherwise_)-2qooo~78c378.md) — Creates a `When` condition comparing an optional union value parameter to a specific case.
- [`init(_:_:_:_:otherwise:)`](parametersummarywhencondition/init(________otherwise_)-8d14d~d5857f.md) — Creates a `When` condition checking if a union value parameter matches any case in a list.
- [`init(_:_:_:_:otherwise:)`](parametersummarywhencondition/init(________otherwise_)-tyz2~493974.md) — Creates a `When` condition comparing a union value parameter to a specific case.

## Relationships

### Conforms To

- [`ParameterSummary`](parametersummary.md) — An interface for defining the visual representation of an app intent’s parameters.

## See Also

### Shortcuts support

- [`ParameterSummary`](parametersummary.md) — An interface for defining the visual representation of an app intent’s parameters.
- [`IntentParameterSummary`](intentparametersummary.md) — A type that describes the user interface configuration of an app intent’s parameters.
- [`ParameterSummaryString`](parametersummarystring.md) — A human-readable string that interpolates parameter key paths to provide user-configurable placeholders in the Shortcuts app.
- [`ParameterSummarySwitchCondition`](parametersummaryswitchcondition.md) — A type that represents a switch statement in a parameter summary.
- [`ParameterSummaryCaseCondition`](parametersummarycasecondition.md) — A type that represents an individual case of a switch statement in a parameter summary.
- [`ParameterSummaryDefaultCaseCondition`](parametersummarydefaultcasecondition.md) — A type that represents the default case of a switch statement in a parameter summary.
