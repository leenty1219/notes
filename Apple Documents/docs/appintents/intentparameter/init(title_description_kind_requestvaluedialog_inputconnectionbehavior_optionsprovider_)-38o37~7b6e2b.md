---
title: "init(title:description:kind:requestValueDialog:inputConnectionBehavior:optionsProvider:)"
path: /documentation/appintents/intentparameter/init(title:description:kind:requestvaluedialog:inputconnectionbehavior:optionsprovider:)-38o37
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:kind:requestvaluedialog:inputconnectionbehavior:optionsprovider:)-38o37
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(title:description:kind:requestValueDialog:inputConnectionBehavior:optionsProvider:)

*Initializer*

Creates an app intent parameter with a list of selectable options.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
convenience init<OptionsProvider>(title: LocalizedStringResource, description: LocalizedStringResource? = nil, kind: IntentParameter<Value>.DateKind = .dateTime, requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, optionsProvider: OptionsProvider) where OptionsProvider : DynamicOptionsProvider, OptionsProvider.DefaultValue.ValueType == DateComponents
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `kind`: A value that indicates whether this parameter includes date or time.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.
- `optionsProvider`: An object that determines selectable options for this parameter.

## See Also

### Creating an intent parameter

- [`init(title:description:kind:requestValueDialog:inputConnectionBehavior:)`](init(title_description_kind_requestvaluedialog_inputconnectionbehavior_)-1no2a~5d2af6.md) — Creates an app intent parameter.
- [`init(title:description:kind:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)`](init(title_description_kind_requestvaluedialog_inputconnectionbehavior_optionsprovider_resolvers_)-4438x~4dd997.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
- [`init(title:description:kind:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_kind_requestvaluedialog_inputconnectionbehavior_resolvers_)-8vfnx~763773.md) — Creates an app intent parameter that can convert the selected value.
