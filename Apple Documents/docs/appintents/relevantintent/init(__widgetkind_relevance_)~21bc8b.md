---
title: "init(_:widgetKind:relevance:)"
path: /documentation/appintents/relevantintent/init(_:widgetkind:relevance:)
url: https://developer.apple.com/documentation/appintents/relevantintent/init(_:widgetkind:relevance:)
kind: init
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS, watchOS 10.0+"
---

# init(_:widgetKind:relevance:)

*Initializer*

Creates an instance of this type using the specified app intent and relevance information.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS, watchOS 10.0+

```swift
init<IntentType>(_ intent: IntentType, widgetKind: String, relevance: RelevantContext) where IntentType : WidgetConfigurationIntent
```

## Parameters

- `intent`: The app intent you want to suggest. Currently, the intent must be a [`WidgetConfigurationIntent`](../widgetconfigurationintent.md) type.
- `widgetKind`: A string you use to describe the intent.
- `relevance`: Contextual clues to help the system decide where to use the widget. For more information, see the documentation for this type in the [`RelevanceKit`](../../relevancekit.md) framework.
