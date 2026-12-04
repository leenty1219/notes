---
title: "init(title:description:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:optionsProvider:resolvers:)"
path: /documentation/appintents/intentparameter/init(title:description:requestvaluedialog:requestdisambiguationdialog:inputconnectionbehavior:optionsprovider:resolvers:)
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:requestvaluedialog:requestdisambiguationdialog:inputconnectionbehavior:optionsprovider:resolvers:)
kind: init
module: App Intents
platforms: "iOS 16.0+ (deprecated 18.0), iPadOS 16.0+ (deprecated 18.0), Mac Catalyst 16.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), tvOS 16.0+ (deprecated 18.0), visionOS, watchOS 9.0+ (deprecated 11.0)"
---

# init(title:description:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:optionsProvider:resolvers:)

*Initializer*

Creates an app intent parameter with a list of selectable options that can convert the selected value.

**Availability:** iOS 16.0+ (deprecated 18.0), iPadOS 16.0+ (deprecated 18.0), Mac Catalyst 16.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), tvOS 16.0+ (deprecated 18.0), visionOS, watchOS 9.0+ (deprecated 11.0)

```swift
convenience init<Spec, OptionsProvider>(title: LocalizedStringResource, description: LocalizedStringResource? = nil, requestValueDialog: IntentDialog? = nil, requestDisambiguationDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, optionsProvider: OptionsProvider, @ResolverSpecificationBuilder<Value.UnwrappedType> resolvers: @escaping () -> Spec) where Spec : ResolverSpecification, OptionsProvider : DynamicOptionsProvider, Value.ValueType == OptionsProvider.DefaultValue.ValueType
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `requestDisambiguationDialog`: A prompt that asks a person to choose among possible parameter values.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.
- `optionsProvider`: An object that determines selectable options for this parameter.
- `resolvers`: An object that converts a value of another type to this parameter’s type.

## See Also

### Deprecated intiializers

- [`init(title:description:default:size:inputConnectionBehavior:)`](init(title_description_default_size_inputconnectionbehavior_)-7cox5~ab33dd.md) — Creates an app intent parameter for an array with a specified size per widget family.
- [`init(title:description:default:size:inputConnectionBehavior:resolvers:)`](init(title_description_default_size_inputconnectionbehavior_resolvers_)-1f92a~0a167a.md) — Creates an app intent parameter for an array with a specified size.
- [`init(title:description:default:size:inputConnectionBehavior:query:)`](init(title_description_default_size_inputconnectionbehavior_query_)-1rwev~cf0a41.md) — Creates an app intent parameter for an array with a specified size per widget family.
- [`init(title:description:default:size:inputConnectionBehavior:query:)`](init(title_description_default_size_inputconnectionbehavior_query_)-7yfm3~7d162e.md) — Creates an app intent parameter for an array with a specified size.
- [`init(title:description:default:size:inputConnectionBehavior:resolvers:)`](init(title_description_default_size_inputconnectionbehavior_resolvers_)-1f92a~0a167a.md) — Creates an app intent parameter for an array with a specified size.
- [`init(title:description:default:size:inputConnectionBehavior:resolvers:)`](init(title_description_default_size_inputconnectionbehavior_resolvers_)-8o0lz~dddbac.md) — Creates an app intent parameter for an array with a specified size per widget family.
- [`init(title:description:default:size:inputConnectionBehavior:)`](init(title_description_default_size_inputconnectionbehavior_)-8bfkz~c45e0a.md) — Creates an app intent parameter for an array with a specified size.
- [`init(title:description:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:optionsProvider:)`](init(title_description_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_optionsprovider_)~71ecda.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:)`](init(title_description_default_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_)-tfj8~33fd50.md) — Creates an app intent parameter.
- [`init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:query:)`](init(title_description_default_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_query_)-49n42~3ac844.md) — Creates an app intent parameter with an entity search query.
- [`init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:resolvers:)`](init(title_description_default_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_resolvers_)-1csrx~a83ede.md) — Creates an app intent parameter that can convert the selected value.
