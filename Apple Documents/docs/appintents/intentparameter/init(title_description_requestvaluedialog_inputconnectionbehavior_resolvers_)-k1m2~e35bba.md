---
title: "init(title:description:requestValueDialog:inputConnectionBehavior:resolvers:)"
path: /documentation/appintents/intentparameter/init(title:description:requestvaluedialog:inputconnectionbehavior:resolvers:)-k1m2
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:requestvaluedialog:inputconnectionbehavior:resolvers:)-k1m2
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(title:description:requestValueDialog:inputConnectionBehavior:resolvers:)

*Initializer*

Creates an app intent parameter that can convert the selected value.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
convenience init<Spec>(title: LocalizedStringResource, description: LocalizedStringResource? = nil, requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, @ResolverSpecificationBuilder<Value.UnwrappedType> resolvers: @escaping () -> Spec) where Spec : ResolverSpecification
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.
- `resolvers`: An object that converts a value of another type to this parameter’s type.

## See Also

### Creating an intent parameter

- [`init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_optionsprovider_)-7urpy~7d61bb.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_optionsprovider_resolvers_)-7y2uj~d307e7.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
- [`init(title:description:requestValueDialog:inputConnectionBehavior:resolvers:optionsProvider:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_resolvers_optionsprovider_)-1x2m9~857f41.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
- [`init(title:description:requestValueDialog:inputConnectionBehavior:resolvers:)`](init(title_description_requestvaluedialog_inputconnectionbehavior_resolvers_)-35yv4~2ea745.md) — Creates an app intent parameter that can convert the selected value.
