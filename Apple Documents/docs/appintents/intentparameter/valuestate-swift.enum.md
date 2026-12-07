---
title: "IntentParameter.ValueState"
path: /documentation/appintents/intentparameter/valuestate-swift.enum
url: https://developer.apple.com/documentation/appintents/intentparameter/valuestate-swift.enum
kind: enum
module: App Intents
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+"
---

# IntentParameter.ValueState

*Enumeration*

Indicates whether an IntentParameter was provided an initial value or if it was unset

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+

```swift
enum ValueState
```

## Topics

### Enumeration Cases

- [`IntentParameter.ValueState.set(_:)`](valuestate-swift.enum/set(__)~a30a23.md) — The parameter was provided an initial value.
- [`IntentParameter.ValueState.unset`](valuestate-swift.enum/unset.md) — The parameter was never provided a value

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.

## See Also

### Accessing the underlying value

- [`defaultValue`](defaultvalue.md)
- [`projectedValue`](projectedvalue.md)
- [`wrappedValue`](wrappedvalue.md)
- [`valueState`](valuestate-swift.property.md) — Check if an IntentParameter was provided an initial value
