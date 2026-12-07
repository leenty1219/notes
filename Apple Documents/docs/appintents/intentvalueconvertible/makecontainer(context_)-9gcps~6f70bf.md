---
title: "makeContainer(context:)"
path: /documentation/appintents/intentvalueconvertible/makecontainer(context:)-9gcps
url: https://developer.apple.com/documentation/appintents/intentvalueconvertible/makecontainer(context:)-9gcps
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# makeContainer(context:)

*Instance Method*

Creates an intent value container that represents this wrapper.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func makeContainer(context: IntentValueContainer.ConversionContext) -> IntentValueContainer
```

## Parameters

- `context`: The context to use for the conversion.

## Return Value

An intent value container representing this wrapper.

## Discussion

This implementation delegates to the base value’s container creation method, ensuring that the wrapper behaves consistently with its underlying type.
