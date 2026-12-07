---
title: "checkParameterRangeContains(value:context:)"
path: /documentation/appintents/rangecheckingresolver/checkparameterrangecontains(value:context:)
url: https://developer.apple.com/documentation/appintents/rangecheckingresolver/checkparameterrangecontains(value:context:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# checkParameterRangeContains(value:context:)

*Instance Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func checkParameterRangeContains<Value>(value: Value, context: IntentParameterContext<Self.Output>) throws where Value : RangeComparableProperty, Value == Self.Output.ValueType, Self.Output : Sendable
```
