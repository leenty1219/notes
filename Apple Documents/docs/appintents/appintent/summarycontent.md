---
title: "SummaryContent"
path: /documentation/appintents/appintent/summarycontent
url: https://developer.apple.com/documentation/appintents/appintent/summarycontent
kind: associatedtype
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# SummaryContent

*Associated Type*

The type of parameter summary representing this intent.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
associatedtype SummaryContent : ParameterSummary
```

## Discussion

When you create an intent, Swift infers this type from your implementation of the [`parameterSummary`](parametersummary.md) property.

## See Also

### Summarizing the parameters

- [`parameterSummary`](parametersummary.md) — The parameter summary the Shortcuts app uses to generate shortcuts for this intent.
- [`parameterSummary`](parametersummary-4vgic.md)
- [`ParameterSummaryBuilder`](../parametersummarybuilder.md) — A result builder that allows you to declaratively describe a parameter summary.
- [`AppIntent.Parameter`](parameter.md)
- [`AppIntent.Case`](case.md)
- [`AppIntent.DefaultCase`](defaultcase.md)
- [`AppIntent.Summary`](summary.md)
- [`AppIntent.Switch`](switch.md)
- [`AppIntent.When`](when.md)
- [`AppIntent.Option`](option.md) — A convenience type alias that represents a choice option within the scope of an app intent.
