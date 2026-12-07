---
title: "init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:resolvers:)"
path: /documentation/appintents/intentparameter/init(title:description:default:requestvaluedialog:requestdisambiguationdialog:inputconnectionbehavior:resolvers:)-1csrx
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:default:requestvaluedialog:requestdisambiguationdialog:inputconnectionbehavior:resolvers:)-1csrx
kind: init
module: App Intents
platforms: "iOS 16.0+ (deprecated 18.0), iPadOS 16.0+ (deprecated 18.0), Mac Catalyst 16.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), tvOS 16.0+ (deprecated 18.0), visionOS, watchOS 9.0+ (deprecated 11.0)"
---

# init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:resolvers:)

*Initializer*

Creates an app intent parameter that can convert the selected value.

**Availability:** iOS 16.0+ (deprecated 18.0), iPadOS 16.0+ (deprecated 18.0), Mac Catalyst 16.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), tvOS 16.0+ (deprecated 18.0), visionOS, watchOS 9.0+ (deprecated 11.0)

```swift
convenience init<Spec>(title: LocalizedStringResource, description: LocalizedStringResource? = nil, default defaultValue: Value.UnwrappedType? = nil, requestValueDialog: IntentDialog? = nil, requestDisambiguationDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, @ResolverSpecificationBuilder<Value.UnwrappedType> resolvers: @escaping () -> Spec) where Spec : ResolverSpecification
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `defaultValue`: The default value for this parameter. People can specify a different value.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `requestDisambiguationDialog`: A prompt that asks a person to choose among possible parameter values.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.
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
- [`init(title:description:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:optionsProvider:resolvers:)`](init(title_description_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_optionsprovider_resolvers_~47464f.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
- [`init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:)`](init(title_description_default_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_)-tfj8~33fd50.md) — Creates an app intent parameter.
- [`init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:query:)`](init(title_description_default_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_query_)-49n42~3ac844.md) — Creates an app intent parameter with an entity search query.
