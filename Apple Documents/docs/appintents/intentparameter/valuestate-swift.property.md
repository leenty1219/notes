---
title: "valueState"
path: /documentation/appintents/intentparameter/valuestate-swift.property
url: https://developer.apple.com/documentation/appintents/intentparameter/valuestate-swift.property
kind: property
module: App Intents
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+"
---

# valueState

*Instance Property*

Check if an IntentParameter was provided an initial value

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+

```swift
final var valueState: IntentParameter<Value>.ValueState { get }
```

## See Also

### Accessing the underlying value

- [`defaultValue`](defaultvalue.md)
- [`projectedValue`](projectedvalue.md)
- [`wrappedValue`](wrappedvalue.md)
- [`IntentParameter.ValueState`](valuestate-swift.enum.md) — Indicates whether an IntentParameter was provided an initial value or if it was unset
