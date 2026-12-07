---
title: "init(title:description:supportedTypeIdentifiers:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)"
path: /documentation/appintents/intentparameter/init(title:description:supportedtypeidentifiers:requestvaluedialog:inputconnectionbehavior:optionsprovider:resolvers:)
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:supportedtypeidentifiers:requestvaluedialog:inputconnectionbehavior:optionsprovider:resolvers:)
kind: init
module: App Intents
platforms: "iOS 16.0+ (deprecated 18.0), iPadOS 16.0+ (deprecated 18.0), Mac Catalyst 16.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), tvOS 16.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 9.0+ (deprecated 11.0)"
---

# init(title:description:supportedTypeIdentifiers:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)

*Initializer*

Creates an app intent parameter with a list of selectable options that can convert the selected value.

**Availability:** iOS 16.0+ (deprecated 18.0), iPadOS 16.0+ (deprecated 18.0), Mac Catalyst 16.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), tvOS 16.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 9.0+ (deprecated 11.0)

```swift
convenience init<Spec, OptionsProvider>(title: LocalizedStringResource, description: LocalizedStringResource? = nil, supportedTypeIdentifiers: [String] = ["public.item"], requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, optionsProvider: OptionsProvider, @ResolverSpecificationBuilder<Value.UnwrappedType> resolvers: @escaping () -> Spec) where Spec : ResolverSpecification, OptionsProvider : DynamicOptionsProvider, OptionsProvider.DefaultValue.ValueType == IntentFile
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `supportedTypeIdentifiers`: A list of selectable type identifiers for this []. The default value is ‘public.item’.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.
- `optionsProvider`: An object that determines selectable options for this parameter.
- `resolvers`: An object that converts a value of another type to this parameter’s type.

## See Also

### Creating an intent parameter

- [`init(title:description:default:supportedTypeIdentifiers:requestValueDialog:inputConnectionBehavior:)`](init(title_description_default_supportedtypeidentifiers_requestvaluedialog_inputconnectionbehavior_)~9b2cd3.md) — Creates an app intent parameter. *(deprecated)*
- [`init(title:description:default:supportedTypeIdentifiers:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_default_supportedtypeidentifiers_requestvaluedialog_inputconnectionbehavior_resolvers_)~7e55f2.md) — Creates an app intent parameter that can convert the selected value. *(deprecated)*
- [`init(title:description:supportedTypeIdentifiers:requestValueDialog:inputConnectionBehavior:optionsProvider:)`](init(title_description_supportedtypeidentifiers_requestvaluedialog_inputconnectionbehavior_optionsprovider_)~81471e.md) — Creates an app intent parameter with a list of selectable options. *(deprecated)*
