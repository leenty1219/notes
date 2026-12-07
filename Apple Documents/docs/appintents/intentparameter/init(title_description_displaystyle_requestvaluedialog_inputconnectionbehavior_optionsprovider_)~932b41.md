---
title: "init(title:description:displayStyle:requestValueDialog:inputConnectionBehavior:optionsProvider:)"
path: /documentation/appintents/intentparameter/init(title:description:displaystyle:requestvaluedialog:inputconnectionbehavior:optionsprovider:)
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:displaystyle:requestvaluedialog:inputconnectionbehavior:optionsprovider:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(title:description:displayStyle:requestValueDialog:inputConnectionBehavior:optionsProvider:)

*Initializer*

Creates an app intent parameter with a list of selectable options.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
convenience init<OptionsProvider>(title: LocalizedStringResource, description: LocalizedStringResource? = nil, displayStyle: IntentParameter<Value>.PlacemarkDisplayStyle = .name, requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, optionsProvider: OptionsProvider) where OptionsProvider : DynamicOptionsProvider, OptionsProvider.DefaultValue.ValueType == CLPlacemark
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `displayStyle`: The component of a selected location to display, such as a city or street address.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.
- `optionsProvider`: An object that determines selectable options for this parameter.

## See Also

### Creating an intent parameter

- [`init(title:description:displayStyle:requestValueDialog:inputConnectionBehavior:)`](init(title_description_displaystyle_requestvaluedialog_inputconnectionbehavior_)~2e379b.md) — Creates an app intent parameter.
- [`init(title:description:displayStyle:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)`](init(title_description_displaystyle_requestvaluedialog_inputconnectionbehavior_optionsprovider_resolvers_)~0ba0fd.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
- [`init(title:description:displayStyle:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_displaystyle_requestvaluedialog_inputconnectionbehavior_resolvers_)~e0d116.md) — Creates an app intent parameter that can convert the selected value.
