---
title: "init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:)"
path: /documentation/appintents/intentparameter/init(title:description:requestvaluedialog:inputconnectionbehavior:optionsprovider:)-17a31
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:requestvaluedialog:inputconnectionbehavior:optionsprovider:)-17a31
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:)

*Initializer*

Creates an app intent parameter with a list of selectable options.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
convenience init<OptionsProvider>(title: LocalizedStringResource, description: LocalizedStringResource? = nil, requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, optionsProvider: OptionsProvider) where OptionsProvider : DynamicOptionsProvider, OptionsProvider.DefaultValue.ValueType == URL
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.
- `optionsProvider`: An object that determines selectable options for this parameter.

## See Also

### Creating an intent parameter

- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_)-518bz~d471a4.md) — Creates an app intent parameter.
- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_)-9wlo0~553471.md) — Creates an app intent parameter.
- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_resolvers_)-6mfw6~90768c.md) — Creates an app intent parameter that can convert the selected value.
- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_resolvers_)-7lt0~310f89.md) — Creates an app intent parameter that can convert the selected value.
- [`init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_optionsprovider_resolvers_)-8g3g7~8f9e03.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
