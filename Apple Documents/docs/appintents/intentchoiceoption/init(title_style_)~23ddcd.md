---
title: "init(title:style:)"
path: /documentation/appintents/intentchoiceoption/init(title:style:)
url: https://developer.apple.com/documentation/appintents/intentchoiceoption/init(title:style:)
kind: init
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(title:style:)

*Initializer*

Creates a new option for a person to choose to continue an app intent.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(title: LocalizedStringResource, style: IntentChoiceOption.Style = .default)
```

## Parameters

- `title`: The localized text to display for this option.
- `style`: The visual style to apply; for example,  [`destructive`](style-swift.struct/destructive.md) or [`cancel`](style-swift.struct/cancel.md). By default, the `style` for an intent choice option is [`default`](style-swift.struct/default.md).
