---
title: "init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)"
path: /documentation/appintents/intentparameter/init(title:description:requestvaluedialog:inputconnectionbehavior:optionsprovider:resolvers:)-8g3g7
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:requestvaluedialog:inputconnectionbehavior:optionsprovider:resolvers:)-8g3g7
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)

*Initializer*

Creates an app intent parameter with a list of selectable options that can convert the selected value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
convenience init<Spec, OptionsProvider>(title: LocalizedStringResource, description: LocalizedStringResource? = nil, requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, optionsProvider: OptionsProvider, @ResolverSpecificationBuilder<Value.UnwrappedType> resolvers: @escaping () -> Spec) where Spec : ResolverSpecification, OptionsProvider : DynamicOptionsProvider, OptionsProvider.DefaultValue.ValueType == URL
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.
- `optionsProvider`: An object that determines selectable options for this parameter.
- `resolvers`: An object that converts a value of another type to this parameter’s type.

## See Also

### Creating an intent parameter

- [`init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_optionsprovider_)-17a31~b609d2.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_)-518bz~d471a4.md) — Creates an app intent parameter.
- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_)-9wlo0~553471.md) — Creates an app intent parameter.
- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_resolvers_)-6mfw6~90768c.md) — Creates an app intent parameter that can convert the selected value.
- [`init(title:description:default:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_default_requestvaluedialog_inputconnectionbehavior_resolvers_)-7lt0~310f89.md) — Creates an app intent parameter that can convert the selected value.
- [`init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_optionsprovider_)-17a31~b609d2.md) — Creates an app intent parameter with a list of selectable options.
