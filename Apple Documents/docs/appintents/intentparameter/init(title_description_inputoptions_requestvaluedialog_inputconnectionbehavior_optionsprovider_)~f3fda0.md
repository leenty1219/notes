---
title: "init(title:description:inputOptions:requestValueDialog:inputConnectionBehavior:optionsProvider:)"
path: /documentation/appintents/intentparameter/init(title:description:inputoptions:requestvaluedialog:inputconnectionbehavior:optionsprovider:)
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:inputoptions:requestvaluedialog:inputconnectionbehavior:optionsprovider:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(title:description:inputOptions:requestValueDialog:inputConnectionBehavior:optionsProvider:)

*Initializer*

Creates an app intent parameter with a list of selectable options.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
convenience init<OptionsProvider>(title: LocalizedStringResource, description: LocalizedStringResource? = nil, inputOptions: String.IntentInputOptions? = nil, requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, optionsProvider: OptionsProvider) where OptionsProvider : DynamicOptionsProvider, OptionsProvider.DefaultValue.ValueType == String
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `inputOptions`: An object that describes how a person can input the value.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.
- `optionsProvider`: An object that determines selectable options for this parameter.

## See Also

### Creating an intent parameter for a string

- [`init(title:description:default:inputOptions:requestValueDialog:inputConnectionBehavior:)`](init(title_description_default_inputoptions_requestvaluedialog_inputconnectionbehavior_)~976d10.md) — Creates an app intent parameter.
- [`init(title:description:default:inputOptions:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_default_inputoptions_requestvaluedialog_inputconnectionbehavior_resolvers_)~012ee1.md) — Creates an app intent parameter that can convert the selected value.
- [`init(title:description:inputOptions:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)`](init(title_description_inputoptions_requestvaluedialog_inputconnectionbehavior_optionsprovider_resolvers_)~cb2571.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
