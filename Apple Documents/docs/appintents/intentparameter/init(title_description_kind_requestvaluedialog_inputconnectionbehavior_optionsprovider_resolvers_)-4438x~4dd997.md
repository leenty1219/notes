---
title: "init(title:description:kind:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)"
path: /documentation/appintents/intentparameter/init(title:description:kind:requestvaluedialog:inputconnectionbehavior:optionsprovider:resolvers:)-4438x
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:kind:requestvaluedialog:inputconnectionbehavior:optionsprovider:resolvers:)-4438x
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(title:description:kind:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)

*Initializer*

Creates an app intent parameter with a list of selectable options that can convert the selected value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
convenience init<Spec, OptionsProvider>(title: LocalizedStringResource, description: LocalizedStringResource? = nil, kind: IntentParameter<Value>.DateKind = .dateTime, requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, optionsProvider: OptionsProvider, @ResolverSpecificationBuilder<Value.UnwrappedType> resolvers: @escaping () -> Spec) where Spec : ResolverSpecification, OptionsProvider : DynamicOptionsProvider, OptionsProvider.DefaultValue.ValueType == DateComponents
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `kind`: A value that indicates whether this parameter includes date or time.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.
- `optionsProvider`: An object that determines selectable options for this parameter.
- `resolvers`: An object that converts a value of another type to this parameter’s type.

## See Also

### Creating an intent parameter

- [`init(title:description:kind:requestValueDialog:inputConnectionBehavior:)`](init(title_description_kind_requestvaluedialog_inputconnectionbehavior_)-1no2a~5d2af6.md) — Creates an app intent parameter.
- [`init(title:description:kind:requestValueDialog:inputConnectionBehavior:optionsProvider:)`](init(title_description_kind_requestvaluedialog_inputconnectionbehavior_optionsprovider_)-38o37~7b6e2b.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:kind:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_kind_requestvaluedialog_inputconnectionbehavior_resolvers_)-8vfnx~763773.md) — Creates an app intent parameter that can convert the selected value.
