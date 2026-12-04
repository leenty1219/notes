---
title: "init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:supportedValues:resolvers:)"
path: /documentation/appintents/intentparameter/init(title:description:default:requestvaluedialog:requestdisambiguationdialog:inputconnectionbehavior:supportedvalues:resolvers:)-1mxkz
url: https://developer.apple.com/documentation/appintents/intentparameter/init(title:description:default:requestvaluedialog:requestdisambiguationdialog:inputconnectionbehavior:supportedvalues:resolvers:)-1mxkz
kind: init
module: App Intents
platforms: "iOS 16.0+ (deprecated 18.0), iPadOS 16.0+ (deprecated 18.0), Mac Catalyst 16.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), tvOS 16.0+ (deprecated 18.0), visionOS, watchOS 9.0+ (deprecated 11.0)"
---

# init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:supportedValues:resolvers:)

*Initializer*

Creates an app intent parameter that can convert the selected value.

**Availability:** iOS 16.0+ (deprecated 18.0), iPadOS 16.0+ (deprecated 18.0), Mac Catalyst 16.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), tvOS 16.0+ (deprecated 18.0), visionOS, watchOS 9.0+ (deprecated 11.0)

```swift
convenience init<Spec>(title: LocalizedStringResource, description: LocalizedStringResource? = nil, default defaultValue: Value.UnwrappedType? = nil, requestValueDialog: IntentDialog? = nil, requestDisambiguationDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, supportedValues: [Value.ValueType] = Array(Value.ValueType.allCases), @ResolverSpecificationBuilder<Value.UnwrappedType> resolvers: @escaping () -> Spec) where Spec : ResolverSpecification
```

## Parameters

- `title`: A word or short phrase summarizing this parameter.
- `description`: Additional details about this parameter.
- `defaultValue`: The default value for this parameter. People can specify a different value.
- `requestValueDialog`: A prompt that asks a person to provide the parameter value.
- `requestDisambiguationDialog`: A prompt that asks a person to choose among possible parameter values.
- `inputConnectionBehavior`: An enum that indicates how this parameter receives the output from a preceding app intent.
- `supportedValues`: A list of selectable options for this parameter.
- `resolvers`: An object that converts a value of another type to this parameter’s type.

## See Also

### Creating an intent parameter

- [`init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:supportedValues:)`](init(title_description_default_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_supportedvalues_)-~f92d49.md) — Creates an app intent parameter.
- [`init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:supportedValues:)`](init(title_description_default_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_supportedvalues_)-~a60dfb.md) — Creates an app intent parameter.
- [`init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:supportedValues:optionsProvider:)`](init(title_description_default_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_supportedvalues_op~615fc8.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:supportedValues:optionsProvider:)`](init(title_description_default_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_supportedvalues_op~895a98.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:default:requestValueDialog:requestDisambiguationDialog:inputConnectionBehavior:supportedValues:resolvers:)`](init(title_description_default_requestvaluedialog_requestdisambiguationdialog_inputconnectionbehavior_supportedvalues_re~d00822.md) — Creates an app intent parameter that can convert the selected value.
