---
title: "init(baseValue:)"
path: /documentation/appintents/intentvalueconvertiblewrapper/init(basevalue:)
url: https://developer.apple.com/documentation/appintents/intentvalueconvertiblewrapper/init(basevalue:)
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(baseValue:)

*Initializer*

Creates a new instance that wraps the specified base value.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(baseValue: Self.BaseValue) throws
```

## Parameters

- `baseValue`: The underlying value to wrap.

## Discussion

> **Throws**
>
> An error if the wrapper cannot be initialized with the given base value.
