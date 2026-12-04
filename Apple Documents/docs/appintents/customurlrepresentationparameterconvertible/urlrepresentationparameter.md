---
title: "urlRepresentationParameter"
path: /documentation/appintents/customurlrepresentationparameterconvertible/urlrepresentationparameter
url: https://developer.apple.com/documentation/appintents/customurlrepresentationparameterconvertible/urlrepresentationparameter
kind: property
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# urlRepresentationParameter

*Instance Property*

The string representation of the type’s content.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var urlRepresentationParameter: String? { get async }
```

## Discussion

Use this property to provide a string that describes your custom type. When specifying the string, use Swift interpolated values to incorporate data from any properties of your type, and specify only characters that URLs support. The following example shows a custom type that uses data from multiple properties to generate a string for URLs.

```swift
struct MyCustomType: CustomURLRepresentationParameterConvertible {
   var name: String
   var id: UUID

   var urlRepresentationParameter: String? { "\(name)/\(id)" }
}
```

## Default Implementations

### CustomURLRepresentationParameterConvertible Implementations

- [`urlRepresentationParameter`](urlrepresentationparameter-1g4au.md) — The string representation of the type’s content.
- [`urlRepresentationParameter`](urlrepresentationparameter-6j32h.md) — The string representation of the type’s content.
