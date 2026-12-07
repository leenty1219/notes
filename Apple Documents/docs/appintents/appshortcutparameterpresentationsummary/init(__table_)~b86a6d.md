---
title: "init(_:table:)"
path: /documentation/appintents/appshortcutparameterpresentationsummary/init(_:table:)
url: https://developer.apple.com/documentation/appintents/appshortcutparameterpresentationsummary/init(_:table:)
kind: init
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(_:table:)

*Initializer*

Initializes a presentation summary with the specified parameters.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
init(_ summaryString: AppShortcutParameterPresentationSummaryString<Intent, Value, Parameter, ParameterKeyPath>, table: StaticString? = nil)
```

## Parameters

- `summaryString`: Represents the summary of the [`AppShortcutParameterPresentation`](../appshortcutparameterpresentation.md). Example: “Call (.$person)”.
- `table`: An optional `StaticString` representing the table to use when localizing the summary.
