---
title: "init(title:description:default:requestValueDialog:inputConnectionBehavior:)"
path: /documentation/appintents/intentparameter/init(title:description:default:requestvaluedialog:inputconnectionbehavior:)-5ouxs
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:default:requestvaluedialog:inputconnectionbehavior:)-5ouxs
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(title:description:default:requestValueDialog:inputConnectionBehavior:)

*Initializer*

Creates an app intent parameter.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
convenience init(title: LocalizedStringResource, description: LocalizedStringResource? = nil, default defaultValue: Value.UnwrappedType? = nil, requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default)
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `defaultValue`: The default value for this parameter. People can specify a different value.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.

## See Also

### Creating an intent parameter for an attributed string

- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_resolvers_)-7u5zw~2824ea.md) — Creates an app intent parameter that can convert the selected value.
- [`init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_optionsprovider_)-2i6xs~da3a2f.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_optionsprovider_resolvers_)-7dvis~1d7789.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
