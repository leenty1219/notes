---
title: "init(description:default:requestValueDialog:inputConnectionBehavior:resolvers:)"
path: /documentation/appintents/intentparameter/init(description:default:requestvaluedialog:inputconnectionbehavior:resolvers:)-4sumo
url: https://developer.apple.com/documentation/appintents/intentparameter/init(description:default:requestvaluedialog:inputconnectionbehavior:resolvers:)-4sumo
kind: init
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(description:default:requestValueDialog:inputConnectionBehavior:resolvers:)

*Initializer*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
convenience init<Spec>(description: LocalizedStringResource? = nil, default defaultValue: Value.UnwrappedType? = nil, requestValueDialog: IntentDialog? = nil, inputConnectionBehavior: InputConnectionBehavior = .default, @ResolverSpecificationBuilder<Value.UnwrappedType> resolvers: @escaping () -> Spec) where Spec : ResolverSpecification
```
