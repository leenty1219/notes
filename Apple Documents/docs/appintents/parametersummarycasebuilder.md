---
title: "ParameterSummaryCaseBuilder"
path: /documentation/appintents/parametersummarycasebuilder
url: https://developer.apple.com/documentation/appintents/parametersummarycasebuilder
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# ParameterSummaryCaseBuilder

*Enumeration*

A result builder that allows you to declaratively describe the cases of a switch statement in a parameter summary.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@resultBuilder enum ParameterSummaryCaseBuilder<Intent, Value> where Intent : AppIntent, Value : _IntentValue
```

## Topics

### Building switch statement cases

- [`buildBlock(_:_:)`](parametersummarycasebuilder/buildblock(____)~266e03.md)
- [`buildBlock(_:_:_:)`](parametersummarycasebuilder/buildblock(______)~4e28c0.md)
- [`buildBlock(_:_:_:_:)`](parametersummarycasebuilder/buildblock(________)~a00974.md)
- [`buildBlock(_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(__________)~e7c746.md)
- [`buildBlock(_:_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(____________)~499789.md)
- [`buildBlock(_:_:_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(______________)~c8ee34.md)
- [`buildBlock(_:_:_:_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(________________)~0f5316.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(__________________)~6038ef.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(____________________)~d8113f.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(______________________)~881fbd.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(________________________)~cd10dc.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(__________________________)~e23116.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(____________________________)~5efee7.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(______________________________)~061ec2.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](parametersummarycasebuilder/buildblock(________________________________)~91721a.md)
- [`ParameterSummaryTupleCaseCondition`](parametersummarytuplecasecondition.md) — A type that represents a collection of case conditions for a specific switch statement.

### Type Methods

- [`buildExpression(_:)`](parametersummarycasebuilder/buildexpression(__)~e4634c.md)

## See Also

### Creating a switch condition

- [`init(_:_:)`](parametersummaryswitchcondition/init(____)-4vxvs~394b86.md) — Initializes a parameter summary Switch statement over widget family.
- [`init(_:_:)`](parametersummaryswitchcondition/init(____)-6cdw3~5d78b1.md) — Creates a `Switch` statement that branches based on union value parameter cases.
- [`ParameterSummarySwitchCondition.WidgetFamily`](parametersummaryswitchcondition/widgetfamily.md) — An enum that represents a parameter summary Switch statement over widget family.
