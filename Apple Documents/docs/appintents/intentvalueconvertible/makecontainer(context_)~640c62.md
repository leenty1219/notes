---
title: "makeContainer(context:)"
path: /documentation/appintents/intentvalueconvertible/makecontainer(context:)
url: https://developer.apple.com/documentation/appintents/intentvalueconvertible/makecontainer(context:)
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# makeContainer(context:)

*Instance Method*

Creates an intent value container that represents this value.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func makeContainer(context: IntentValueContainer.ConversionContext) -> IntentValueContainer
```

## Parameters

- `context`: The context to use for the conversion.

## Return Value

An intent value container representing this value.

## Discussion

This method converts the value to a type-erased container that App Intents can use. The container encapsulates the value and provides mechanisms for type-safe access and conversion.

## Default Implementations

### IntentValueConvertible Implementations

- [`makeContainer(context:)`](makecontainer(context_)-9gcps~6f70bf.md) — Creates an intent value container that represents this wrapper.
