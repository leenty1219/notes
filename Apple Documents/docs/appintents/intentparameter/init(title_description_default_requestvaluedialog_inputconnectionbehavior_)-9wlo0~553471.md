---
title: "init(title:description:default:requestValueDialog:inputConnectionBehavior:)"
path: /documentation/appintents/intentparameter/init(title:description:default:requestvaluedialog:inputconnectionbehavior:)-9wlo0
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:default:requestvaluedialog:inputconnectionbehavior:)-9wlo0
kind: init
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(title:description:default:requestValueDialog:inputConnectionBehavior:)

*Initializer*

Creates an app intent parameter.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
convenience init(title: LocalizedStringResource, description: LocalizedStringResource? = nil, default defaultValue: [Value.ValueType?], requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default)
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `defaultValue`: The default value for this parameter. People can specify a different value.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.

## See Also

### Creating an intent parameter

- [`init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_optionsprovider_)-17a31~b609d2.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_)-518bz~d471a4.md) — Creates an app intent parameter.
- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_resolvers_)-6mfw6~90768c.md) — Creates an app intent parameter that can convert the selected value.
- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_resolvers_)-7lt0~310f89.md) — Creates an app intent parameter that can convert the selected value.
- [`init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_optionsprovider_)-17a31~b609d2.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_optionsprovider_resolvers_)-8g3g7~8f9e03.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
