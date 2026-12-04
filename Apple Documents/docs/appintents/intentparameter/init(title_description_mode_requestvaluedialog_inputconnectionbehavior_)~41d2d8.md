---
title: "init(title:description:mode:requestValueDialog:inputConnectionBehavior:)"
path: /documentation/appintents/intentparameter/init(title:description:mode:requestvaluedialog:inputconnectionbehavior:)
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:mode:requestvaluedialog:inputconnectionbehavior:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(title:description:mode:requestValueDialog:inputConnectionBehavior:)

*Initializer*

Creates an app intent parameter.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
convenience init(title: LocalizedStringResource, description: LocalizedStringResource? = nil, mode: IntentPerson.ParameterMode = .contact, requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default)
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `mode`: The user interface that appears when a person chooses a value for this parameter. Default value is `.contact`.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.

## See Also

### Creating an intent parameter

- [`init(title:description:mode:requestValueDialog:inputConnectionBehavior:optionsProvider:)`](init(title_description_mode_requestvaluedialog_inputconnectionbehavior_optionsprovider_)~084c37.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:mode:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)`](init(title_description_mode_requestvaluedialog_inputconnectionbehavior_optionsprovider_resolvers_)~e3dc4b.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
- [`init(title:description:mode:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_mode_requestvaluedialog_inputconnectionbehavior_resolvers_)~05ff97.md) — Creates an app intent parameter that can convert the selected value.
- [`init(title:description:mode:size:inputConnectionBehavior:)`](init(title_description_mode_size_inputconnectionbehavior_)-1i2sn~770522.md) — Creates an app intent parameter for an array with a specified size per widget family.
- [`init(title:description:mode:size:inputConnectionBehavior:)`](init(title_description_mode_size_inputconnectionbehavior_)-6efsz~706ff9.md) — Creates an app intent parameter for an array with a specified size.
